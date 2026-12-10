//! 2ip.io geolocation lookup using a caller-provided token.
//!
//! The documented API places its token in the URL query. URL-bearing logs,
//! proxies and diagnostic traces may therefore expose it. No request is made
//! until [`lookup`](crate::online::twoip_io::lookup) is called.

use std::net::IpAddr;
use std::time::SystemTime;

use serde_json::Value;

use crate::normalize::{check_ip, coordinate, decode, invalid, localized, text, valid_country};
use crate::transport::valid_query_token;
#[cfg(feature = "http")]
pub use crate::transport::UreqTransport;
pub use crate::transport::{Error, HttpResponse, Transport, TransportError, MAX_RESPONSE_BYTES};
use crate::{Classification, Coordinates, Country, IpInsight, Location, Network, Source, TimeZone};

/// Query 2ip.io once with a caller-provided token. No fallback or retry occurs.
/// The provider documents a token query parameter, which may be recorded by
/// servers, proxies, or verbose network logs. Never log the full request URL.
pub fn lookup(transport: &impl Transport, ip: IpAddr, token: &str) -> Result<IpInsight, Error> {
    if !valid_query_token(token) {
        return Err(Error::InvalidCredential);
    }
    let url = format!("https://api.2ip.io/{ip}");
    let response = transport
        .get_with_query_token(&url, token)
        .map_err(|error| match error {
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
    let country_code =
        text(object.get("code"), "location.country.code", &mut issues).and_then(|code| {
            if valid_country(&code) {
                Some(code)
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
    let city = localized(text(object.get("city"), "location.city", &mut issues));
    let latitude = coordinate(
        object.get("lat"),
        "location.coordinates.latitude",
        -90.0,
        90.0,
        true,
        &mut issues,
    );
    let longitude = coordinate(
        object.get("lon"),
        "location.coordinates.longitude",
        -180.0,
        180.0,
        true,
        &mut issues,
    );
    let zone = text(
        object.get("timezone"),
        "location.time_zone.iana",
        &mut issues,
    )
    .and_then(|name| match jiff_tzdb::get(&name) {
        Some((canonical, _)) => Some(canonical.to_owned()),
        None => {
            invalid("location.time_zone.iana", &mut issues);
            None
        }
    });
    let mut asn = None;
    let mut as_name = None;
    let mut hosting = None;
    match object.get("asn") {
        None | Some(Value::Null) => {}
        Some(Value::Object(as_object)) => {
            asn = text(as_object.get("id"), "network.asn", &mut issues).and_then(|value| {
                let parsed = if value.bytes().all(|b| b.is_ascii_digit()) {
                    value.parse::<u32>().ok()
                } else {
                    None
                };
                match parsed {
                    Some(number) if number > 0 => Some(number),
                    _ => {
                        invalid("network.asn", &mut issues);
                        None
                    }
                }
            });
            as_name = text(as_object.get("name"), "network.as_name", &mut issues);
            hosting = match as_object.get("hosting") {
                None | Some(Value::Null) => None,
                Some(Value::Bool(value)) => Some(*value),
                Some(_) => {
                    invalid("classification.hosting", &mut issues);
                    None
                }
            };
        }
        Some(_) => invalid("network.asn", &mut issues),
    }
    Ok(IpInsight {
        ip,
        source: Source {
            provider: "2ip.io".into(),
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
            city,
            coordinates: if latitude.is_some() || longitude.is_some() {
                Some(Coordinates {
                    latitude,
                    longitude,
                    accuracy_radius_km: None,
                })
            } else {
                None
            },
            time_zone: zone.map(|iana| TimeZone {
                iana: Some(iana),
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
            hosting,
            ..Default::default()
        },
        issues,
    })
}
