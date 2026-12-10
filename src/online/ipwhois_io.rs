//! ipwhois.io free, keyless single-IP lookup.
use crate::normalize::{check_ip, coordinate, decode, invalid, localized, text, valid_country};
#[cfg(feature = "http")]
pub use crate::transport::UreqTransport;
pub use crate::transport::{Error, HttpResponse, Transport, TransportError, MAX_RESPONSE_BYTES};
use crate::{
    Classification, Continent, Coordinates, Country, IpInsight, Location, Network, Region,
    RegionCodeScheme, Source, TimeZone,
};
use serde_json::{Map, Value};
use std::net::IpAddr;
use std::time::SystemTime;

/// Query the free HTTPS endpoint once; no retry or fallback is performed.
pub fn lookup(transport: &impl Transport, ip: IpAddr) -> Result<IpInsight, Error> {
    let url = format!("https://ipwho.is/{ip}");
    let response = transport.get(&url).map_err(|error| match error {
        TransportError::ResponseTooLarge => Error::ResponseTooLarge,
        other => Error::Transport(other),
    })?;
    parse_response(ip, response)
}

fn nested<'a>(
    object: &'a Map<String, Value>,
    key: &str,
    field: &str,
    issues: &mut Vec<crate::FieldIssue>,
) -> Option<&'a Map<String, Value>> {
    match object.get(key) {
        None | Some(Value::Null) => None,
        Some(Value::Object(value)) => Some(value),
        Some(_) => {
            invalid(field, issues);
            None
        }
    }
}

fn parse_response(ip: IpAddr, response: HttpResponse) -> Result<IpInsight, Error> {
    let parsed = decode(&response)?;
    if matches!(
        parsed.as_ref().ok().and_then(|v| v.get("success")),
        Some(Value::Bool(false))
    ) {
        return Err(Error::Provider {
            status: response.status,
            code: None,
        });
    }
    if !(200..300).contains(&response.status) {
        return Err(Error::HttpStatus(response.status));
    }
    let value = parsed.map_err(|_| Error::MalformedResponse)?;
    let object = value.as_object().ok_or(Error::MalformedResponse)?;
    if object.get("success") != Some(&Value::Bool(true)) {
        return Err(Error::MalformedResponse);
    }
    check_ip(&value, ip)?;
    let mut issues = Vec::new();
    let continent_code = text(
        object.get("continent_code"),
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
    let continent_name = localized(text(
        object.get("continent"),
        "location.continent.name",
        &mut issues,
    ));
    let country_code = text(
        object.get("country_code"),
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
    let country_name = localized(text(
        object.get("country"),
        "location.country.name",
        &mut issues,
    ));
    let region_code = text(
        object.get("region_code"),
        "location.region.code",
        &mut issues,
    );
    let region_name = localized(text(
        object.get("region"),
        "location.region.name",
        &mut issues,
    ));
    let city = localized(text(object.get("city"), "location.city", &mut issues));
    let postal_code = text(object.get("postal"), "location.postal_code", &mut issues);
    let latitude = coordinate(
        object.get("latitude"),
        "location.coordinates.latitude",
        -90.0,
        90.0,
        false,
        &mut issues,
    );
    let longitude = coordinate(
        object.get("longitude"),
        "location.coordinates.longitude",
        -180.0,
        180.0,
        false,
        &mut issues,
    );
    let timezone = nested(object, "timezone", "location.time_zone", &mut issues);
    let iana = text(
        timezone.and_then(|o| o.get("id")),
        "location.time_zone.iana",
        &mut issues,
    )
    .and_then(|v| match jiff_tzdb::get(&v) {
        Some((canonical, _)) => Some(canonical.to_owned()),
        None => {
            invalid("location.time_zone.iana", &mut issues);
            None
        }
    });
    let offset = match timezone.and_then(|o| o.get("offset")) {
        None | Some(Value::Null) => None,
        Some(v) => match v.as_i64() {
            Some(n) if (-50400..=50400).contains(&n) => Some(n as i32),
            _ => {
                invalid("location.time_zone.utc_offset_seconds", &mut issues);
                None
            }
        },
    };
    let connection = nested(object, "connection", "network", &mut issues);
    let asn = match connection.and_then(|o| o.get("asn")) {
        None | Some(Value::Null) => None,
        Some(v) => match v
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .filter(|n| *n > 0)
        {
            Some(n) => Some(n),
            None => {
                invalid("network.asn", &mut issues);
                None
            }
        },
    };
    let organization = text(
        connection.and_then(|o| o.get("org")),
        "network.organization",
        &mut issues,
    );
    let isp = text(
        connection.and_then(|o| o.get("isp")),
        "network.isp",
        &mut issues,
    );
    let domain = text(
        connection.and_then(|o| o.get("domain")),
        "network.domain",
        &mut issues,
    );
    Ok(IpInsight {
        ip,
        source: Source {
            provider: "ipwhois.io".into(),
            retrieved_at: SystemTime::now(),
            data_updated_at: None,
        },
        location: Location {
            continent: if continent_code.is_some() || continent_name.is_some() {
                Some(Continent {
                    code: continent_code,
                    name: continent_name,
                })
            } else {
                None
            },
            country: if country_code.is_some() || country_name.is_some() {
                Some(Country {
                    code: country_code,
                    name: country_name,
                })
            } else {
                None
            },
            region: if region_code.is_some() || region_name.is_some() {
                Some(Region {
                    code_scheme: region_code.as_ref().map(|_| RegionCodeScheme::Iso3166_2),
                    code: region_code,
                    name: region_name,
                })
            } else {
                None
            },
            city,
            postal_code,
            coordinates: if latitude.is_some() || longitude.is_some() {
                Some(Coordinates {
                    latitude,
                    longitude,
                    accuracy_radius_km: None,
                })
            } else {
                None
            },
            time_zone: if iana.is_some() || offset.is_some() {
                Some(TimeZone {
                    iana,
                    utc_offset_seconds: offset,
                    offset_observed_at: None,
                })
            } else {
                None
            },
            ..Default::default()
        },
        network: Network {
            asn,
            organization,
            isp,
            domain,
            ..Default::default()
        },
        classification: Classification::default(),
        issues,
    })
}
