//! IP2Location.io free/keyless single-IP lookup.
//!
//! No request is made until [`lookup`](crate::online::ip2location::lookup) is called. The caller chooses the transport.
//! The provider-defined proxy indicator has plan-dependent coverage. A true value does not identify the matched category; keyless coverage is unconfirmed.

use std::net::IpAddr;
use std::time::SystemTime;

use serde_json::Value;

use crate::{
    Classification, Coordinates, Country, IpInsight, Location, Network, Region, Source, TimeZone,
};

use crate::normalize::{
    boolean, check_ip, coordinate, decode, invalid, localized, text_dash_missing as text,
    valid_country,
};
#[cfg(feature = "http")]
pub use crate::transport::UreqTransport;
pub use crate::transport::{Error, HttpResponse, Transport, TransportError, MAX_RESPONSE_BYTES};

/// Look up a specific IP once. This free/keyless method does not retry or redirect.
pub fn lookup(transport: &impl Transport, ip: IpAddr) -> Result<IpInsight, Error> {
    let url = format!("https://api.ip2location.io/?ip={ip}");
    let response = transport.get(&url).map_err(|error| match error {
        TransportError::ResponseTooLarge => Error::ResponseTooLarge,
        other => Error::Transport(other),
    })?;
    parse_response(ip, response)
}

fn parse_response(ip: IpAddr, response: HttpResponse) -> Result<IpInsight, Error> {
    let parsed = decode(&response)?;
    if let Ok(value) = &parsed {
        if let Some(error) = value.get("error") {
            if !error.is_null() {
                return Err(Error::Provider {
                    status: response.status,
                    code: error.get("error_code").and_then(Value::as_i64),
                });
            }
        }
    }
    if !(200..300).contains(&response.status) {
        return Err(Error::HttpStatus(response.status));
    }
    let value = parsed.map_err(|_| Error::MalformedResponse)?;
    let object = value.as_object().ok_or(Error::MalformedResponse)?;
    check_ip(&value, ip)?;

    let mut issues = Vec::new();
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
        object.get("country_name"),
        "location.country.name",
        &mut issues,
    ));
    let region_name = localized(text(
        object.get("region_name"),
        "location.region.name",
        &mut issues,
    ));
    let city = localized(text(object.get("city_name"), "location.city", &mut issues));
    let postal_code = text(object.get("zip_code"), "location.postal_code", &mut issues);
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
    let offset = text(
        object.get("time_zone"),
        "location.time_zone.utc_offset_seconds",
        &mut issues,
    )
    .and_then(|v| match parse_offset(&v) {
        Some(offset) => Some(offset),
        None => {
            invalid("location.time_zone.utc_offset_seconds", &mut issues);
            None
        }
    });
    let asn =
        text(object.get("asn"), "network.asn", &mut issues).and_then(|v| match v.parse::<u32>() {
            Ok(number) if number > 0 => Some(number),
            _ => {
                invalid("network.asn", &mut issues);
                None
            }
        });
    let as_name = text(object.get("as"), "network.as_name", &mut issues);
    let proxy = boolean(object.get("is_proxy"), "classification.proxy", &mut issues);
    Ok(IpInsight {
        ip,
        source: Source {
            provider: "ip2location.io".into(),
            retrieved_at: SystemTime::now(),
            data_updated_at: None,
        },
        location: Location {
            country: if country_code.is_some() || country_name.is_some() {
                Some(Country {
                    code: country_code,
                    name: country_name,
                })
            } else {
                None
            },
            region: region_name.map(|name| Region {
                name: Some(name),
                ..Default::default()
            }),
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
            time_zone: offset.map(|seconds| TimeZone {
                utc_offset_seconds: Some(seconds),
                ..Default::default()
            }),
            ..Default::default()
        },
        network: Network {
            asn,
            as_name,
            ..Default::default()
        },
        classification: Classification {
            proxy,
            ..Default::default()
        },
        issues,
    })
}

fn parse_offset(s: &str) -> Option<i32> {
    let b = s.as_bytes();
    if b.len() != 6
        || (b[0] != b'+' && b[0] != b'-')
        || b[3] != b':'
        || ![b[1], b[2], b[4], b[5]].iter().all(u8::is_ascii_digit)
    {
        return None;
    }
    let hours = i32::from(b[1] - b'0') * 10 + i32::from(b[2] - b'0');
    let minutes = i32::from(b[4] - b'0') * 10 + i32::from(b[5] - b'0');
    if hours > 14 || minutes > 59 || (hours == 14 && minutes != 0) {
        return None;
    }
    let seconds = (hours * 60 + minutes) * 60;
    Some(if b[0] == b'-' { -seconds } else { seconds })
}
