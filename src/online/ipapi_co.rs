//! ipapi.co single-IP JSON lookup, with optional paid API key.
//! Query keys may be recorded by the provider, proxies, or verbose network logs.
use crate::normalize::{check_ip, coordinate, decode, invalid, localized, text, valid_country};
use crate::transport::valid_query_token;
#[cfg(feature = "http")]
pub use crate::transport::UreqTransport;
pub use crate::transport::{Error, HttpResponse, Transport, TransportError, MAX_RESPONSE_BYTES};
use crate::{
    Continent, Coordinates, Country, FieldIssue, FieldIssueKind, IpInsight, Location, Network,
    Region, Source, TimeZone,
};
use serde_json::Value;
use std::net::IpAddr;
use std::time::SystemTime;

/// Query the limited anonymous endpoint once, without retry or fallback.
pub fn lookup(transport: &impl Transport, ip: IpAddr) -> Result<IpInsight, Error> {
    lookup_inner(transport, ip, None)
}
/// Query using a caller-provided key. The key is sent in the URL query parameter.
pub fn lookup_with_key(
    transport: &impl Transport,
    ip: IpAddr,
    key: &str,
) -> Result<IpInsight, Error> {
    if !valid_query_token(key) {
        return Err(Error::InvalidCredential);
    }
    lookup_inner(transport, ip, Some(key))
}
fn lookup_inner(
    transport: &impl Transport,
    ip: IpAddr,
    key: Option<&str>,
) -> Result<IpInsight, Error> {
    let url = format!("https://ipapi.co/{ip}/json/");
    let response = match key {
        Some(key) => transport.get_with_query_key(&url, key),
        None => transport.get(&url),
    }
    .map_err(|error| match error {
        TransportError::ResponseTooLarge => Error::ResponseTooLarge,
        other => Error::Transport(other),
    })?;
    parse_response(ip, response)
}
fn parse_response(ip: IpAddr, response: HttpResponse) -> Result<IpInsight, Error> {
    let parsed = decode(&response)?;
    if matches!(
        parsed.as_ref().ok().and_then(|v| v.get("error")),
        Some(Value::Bool(true))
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
    if !matches!(object.get("error"), None | Some(Value::Bool(false))) {
        return Err(Error::MalformedResponse);
    }
    check_ip(&value, ip)?;
    let mut issues = Vec::new();
    let read_country = |v, issues: &mut Vec<FieldIssue>| {
        text(v, "location.country.code", issues).and_then(|code| {
            if valid_country(&code) {
                Some(code)
            } else {
                invalid("location.country.code", issues);
                None
            }
        })
    };
    let a = read_country(object.get("country"), &mut issues);
    let b = read_country(object.get("country_code"), &mut issues);
    let country_code = match (a, b) {
        (Some(a), Some(b)) if a != b => {
            issues.push(FieldIssue {
                field: "location.country.code".into(),
                kind: FieldIssueKind::ConflictingValues,
            });
            None
        }
        (Some(a), _) | (_, Some(a)) => Some(a),
        _ => None,
    };
    let country_name = localized(text(
        object.get("country_name"),
        "location.country.name",
        &mut issues,
    ));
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
    let iana = text(
        object.get("timezone"),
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
    let offset = text(
        object.get("utc_offset"),
        "location.time_zone.utc_offset_seconds",
        &mut issues,
    )
    .and_then(|v| match offset_seconds(&v) {
        Some(seconds) => Some(seconds),
        None => {
            invalid("location.time_zone.utc_offset_seconds", &mut issues);
            None
        }
    });
    let asn = crate::normalize::prefixed_asn(object.get("asn"), &mut issues);
    let organization = text(object.get("org"), "network.organization", &mut issues);
    Ok(IpInsight {
        ip,
        source: Source {
            provider: "ipapi.co".into(),
            retrieved_at: SystemTime::now(),
            data_updated_at: None,
        },
        location: Location {
            continent: continent_code.map(|code| Continent {
                code: Some(code),
                name: None,
            }),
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
            ..Default::default()
        },
        classification: Default::default(),
        issues,
    })
}
fn offset_seconds(value: &str) -> Option<i32> {
    let b = value.as_bytes();
    if b.len() != 5 || !matches!(b[0], b'+' | b'-') || !b[1..].iter().all(u8::is_ascii_digit) {
        return None;
    }
    let hours = i32::from(b[1] - b'0') * 10 + i32::from(b[2] - b'0');
    let minutes = i32::from(b[3] - b'0') * 10 + i32::from(b[4] - b'0');
    if hours > 14 || minutes > 59 || (hours == 14 && minutes != 0) {
        return None;
    }
    let seconds = (hours * 60 + minutes) * 60;
    Some(if b[0] == b'-' { -seconds } else { seconds })
}
