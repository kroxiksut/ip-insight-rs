//! DB-IP City Lite MMDB adapter.
use super::{read_database, read_file};
use crate::normalize::{coordinate, invalid, text, valid_country};
use crate::provider::{LookupError, Provider};
use crate::{Continent, Coordinates, Country, IpInsight, LocalizedText, Location, Region, Source};
use serde_json::Value;
use std::net::IpAddr;
use std::path::Path;
use std::time::{Duration, SystemTime};
/// Explicitly opened DB-IP City Lite MMDB snapshot, loaded once into memory.
pub struct DbIpCity {
    reader: maxminddb::Reader<Vec<u8>>,
}
impl DbIpCity {
    /// Open a caller-supplied uncompressed MMDB file. No network request is made.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, LookupError> {
        Self::from_bytes(read_file(path)?)
    }
    /// Open a caller-provided snapshot of the database.
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self, LookupError> {
        let reader = read_database(bytes)?;
        if !reader
            .metadata()
            .database_type
            .to_ascii_lowercase()
            .contains("dbip-city-lite")
        {
            return Err(LookupError::WrongDatabaseType);
        }
        Ok(Self { reader })
    }
    /// Build time in the file metadata, which does not establish record freshness.
    pub fn database_build_time(&self) -> Option<SystemTime> {
        SystemTime::UNIX_EPOCH.checked_add(Duration::from_secs(self.reader.metadata().build_epoch))
    }
}
fn english(
    value: Option<&Value>,
    field: &str,
    issues: &mut Vec<crate::FieldIssue>,
) -> Option<LocalizedText> {
    text(
        value.and_then(|v| v.get("names")).and_then(|v| v.get("en")),
        field,
        issues,
    )
    .map(|value| LocalizedText {
        value,
        language: Some("en".into()),
    })
}
impl Provider for DbIpCity {
    fn lookup(&self, ip: IpAddr) -> Result<IpInsight, LookupError> {
        let found = self
            .reader
            .lookup(ip)
            .map_err(|_| LookupError::InvalidDatabase)?;
        let value: Value = found
            .decode()
            .map_err(|_| LookupError::InvalidDatabase)?
            .ok_or(LookupError::NotFound)?;
        let object = value.as_object().ok_or(LookupError::InvalidDatabase)?;
        let mut issues = Vec::new();
        let country = object.get("country");
        let code = text(
            country.and_then(|v| v.get("iso_code")),
            "location.country.code",
            &mut issues,
        )
        .and_then(|v| {
            if valid_country(&v) {
                Some(v)
            } else {
                invalid("location.country.code", &mut issues);
                None
            }
        });
        let country_name = english(country, "location.country.name", &mut issues);
        let continent = object.get("continent");
        let continent_code = text(
            continent.and_then(|v| v.get("code")),
            "location.continent.code",
            &mut issues,
        )
        .and_then(|v| {
            if ["AF", "AN", "AS", "EU", "NA", "OC", "SA"].contains(&v.as_str()) {
                Some(v)
            } else {
                invalid("location.continent.code", &mut issues);
                None
            }
        });
        let continent_name = english(continent, "location.continent.name", &mut issues);
        let city = english(object.get("city"), "location.city", &mut issues);
        let region = object
            .get("subdivisions")
            .and_then(Value::as_array)
            .and_then(|v| v.first());
        let region_name = english(region, "location.region.name", &mut issues);
        let location = object.get("location");
        let latitude = coordinate(
            location.and_then(|v| v.get("latitude")),
            "location.coordinates.latitude",
            -90.0,
            90.0,
            false,
            &mut issues,
        );
        let longitude = coordinate(
            location.and_then(|v| v.get("longitude")),
            "location.coordinates.longitude",
            -180.0,
            180.0,
            false,
            &mut issues,
        );
        Ok(IpInsight {
            ip,
            source: Source {
                provider: "db-ip-city-lite".into(),
                retrieved_at: SystemTime::now(),
                data_updated_at: None,
            },
            location: Location {
                country: if code.is_some() || country_name.is_some() {
                    Some(Country {
                        code,
                        name: country_name,
                    })
                } else {
                    None
                },
                continent: if continent_code.is_some() || continent_name.is_some() {
                    Some(Continent {
                        code: continent_code,
                        name: continent_name,
                    })
                } else {
                    None
                },
                city,
                region: region_name.map(|name| Region {
                    name: Some(name),
                    ..Default::default()
                }),
                coordinates: if latitude.is_some() || longitude.is_some() {
                    Some(Coordinates {
                        latitude,
                        longitude,
                        accuracy_radius_km: None,
                    })
                } else {
                    None
                },
                ..Default::default()
            },
            network: Default::default(),
            classification: Default::default(),
            issues,
        })
    }
}
