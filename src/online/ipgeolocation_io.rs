//! IPGeolocation.io v3 IP geolocation lookup.
//! The API key is sent as a URL query parameter and may be logged by intermediaries.
use crate::normalize::{check_ip, coordinate, decode, invalid, localized, text, valid_country};
use crate::transport::valid_query_token;
#[cfg(feature = "http")]
pub use crate::transport::UreqTransport;
pub use crate::transport::{Error, HttpResponse, Transport, TransportError, MAX_RESPONSE_BYTES};
use crate::{
    Continent, Coordinates, Country, IpInsight, Location, Network, Region, Source, TimeZone,
};
use serde_json::Value;
use std::net::IpAddr;
use std::time::SystemTime;

/// Look up one address with an application-supplied API key.
pub fn lookup(transport: &impl Transport, ip: IpAddr, key: &str) -> Result<IpInsight, Error> {
    if !valid_query_token(key) {
        return Err(Error::InvalidCredential);
    }
    let url = format!("https://api.ipgeolocation.io/v3/ipgeo?ip={ip}");
    let response = transport
        .get_with_api_key(&url, key)
        .map_err(|error| match error {
            TransportError::ResponseTooLarge => Error::ResponseTooLarge,
            other => Error::Transport(other),
        })?;
    parse_response(ip, response)
}

fn parse_response(ip: IpAddr, response: HttpResponse) -> Result<IpInsight, Error> {
    let parsed = decode(&response)?;
    if !(200..300).contains(&response.status) {
        return Err(Error::HttpStatus(response.status));
    }
    let value = parsed.map_err(|_| Error::MalformedResponse)?;
    if !value.is_object() {
        return Err(Error::MalformedResponse);
    }
    check_ip(&value, ip)?;
    let mut issues = Vec::new();
    let loc = value.get("location").unwrap_or(&Value::Null);
    let asn = value.get("asn").unwrap_or(&Value::Null);
    let company = value.get("company").unwrap_or(&Value::Null);
    let tz = value.get("time_zone").unwrap_or(&Value::Null);
    let continent_code = text(
        loc.get("continent_code"),
        "location.continent.code",
        &mut issues,
    )
    .and_then(|code| {
        if ["AF", "AN", "AS", "EU", "NA", "OC", "SA"].contains(&code.as_str()) {
            Some(code)
        } else {
            invalid("location.continent.code", &mut issues);
            None
        }
    });
    let continent_name = localized(text(
        loc.get("continent_name"),
        "location.continent.name",
        &mut issues,
    ));
    let country_code = text(
        loc.get("country_code2"),
        "location.country.code",
        &mut issues,
    )
    .and_then(|code| {
        if valid_country(&code) {
            Some(code)
        } else {
            invalid("location.country.code", &mut issues);
            None
        }
    });
    let country_name = localized(text(
        loc.get("country_name"),
        "location.country.name",
        &mut issues,
    ));
    let region_code = text(loc.get("state_code"), "location.region.code", &mut issues);
    let region_name = localized(text(
        loc.get("state_prov"),
        "location.region.name",
        &mut issues,
    ));
    let latitude = coordinate(
        loc.get("latitude"),
        "location.coordinates.latitude",
        -90.0,
        90.0,
        true,
        &mut issues,
    );
    let longitude = coordinate(
        loc.get("longitude"),
        "location.coordinates.longitude",
        -180.0,
        180.0,
        true,
        &mut issues,
    );
    let zone = text(tz.get("name"), "location.time_zone.iana", &mut issues).and_then(|name| {
        match jiff_tzdb::get(&name) {
            Some((canonical, _)) => Some(canonical.to_owned()),
            None => {
                invalid("location.time_zone.iana", &mut issues);
                None
            }
        }
    });
    let offset = match tz.get("offset_with_dst") {
        None | Some(Value::Null) => None,
        Some(v) => {
            let seconds = v
                .as_f64()
                .map(|hours| hours * 3600.0)
                .filter(|s| s.is_finite() && (-50400.0..=50400.0).contains(s) && s.fract() == 0.0);
            match seconds {
                Some(s) => Some(s as i32),
                None => {
                    invalid("location.time_zone.utc_offset_seconds", &mut issues);
                    None
                }
            }
        }
    };
    let as_number = crate::normalize::prefixed_asn(asn.get("as_number"), &mut issues);
    Ok(IpInsight {
        ip,
        source: Source {
            provider: "ipgeolocation.io".into(),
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
                    code: region_code,
                    code_scheme: None,
                    name: region_name,
                })
            } else {
                None
            },
            city: localized(text(loc.get("city"), "location.city", &mut issues)),
            district: localized(text(loc.get("district"), "location.district", &mut issues)),
            postal_code: text(loc.get("zipcode"), "location.postal_code", &mut issues),
            coordinates: if latitude.is_some() || longitude.is_some() {
                Some(Coordinates {
                    latitude,
                    longitude,
                    accuracy_radius_km: None,
                })
            } else {
                None
            },
            time_zone: if zone.is_some() || offset.is_some() {
                Some(TimeZone {
                    iana: zone,
                    utc_offset_seconds: offset,
                    offset_observed_at: None,
                })
            } else {
                None
            },
        },
        network: Network {
            asn: as_number,
            as_organization: text(
                asn.get("organization"),
                "network.as_organization",
                &mut issues,
            ),
            as_domain: text(asn.get("domain"), "network.as_domain", &mut issues),
            organization: text(company.get("name"), "network.organization", &mut issues),
            domain: text(company.get("domain"), "network.domain", &mut issues),
            ..Default::default()
        },
        classification: Default::default(),
        issues,
    })
}
