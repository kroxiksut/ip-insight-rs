//! 2ip.ua Geo-IP lookup. The free endpoint has a small daily quota.
//!
//! Names are selected in the requested language without inventing fallbacks.
//! No request is made until [`lookup`](crate::online::twoip_ua::lookup) or [`lookup_in`](crate::online::twoip_ua::lookup_in) is called.

use std::net::IpAddr;
use std::time::SystemTime;

use serde_json::{Map, Value};

use crate::normalize::{check_ip, coordinate, decode, invalid, text, valid_country};
#[cfg(feature = "http")]
pub use crate::transport::UreqTransport;
pub use crate::transport::{Error, HttpResponse, Transport, TransportError, MAX_RESPONSE_BYTES};
use crate::{Coordinates, Country, FieldIssue, IpInsight, LocalizedText, Location, Region, Source};

/// Language used for country, region and city names in the provider response.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    /// English (`en`).
    English,
    /// Russian (`ru`).
    Russian,
    /// Ukrainian (`uk`).
    Ukrainian,
}

impl Language {
    fn tag(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Russian => "ru",
            Self::Ukrainian => "uk",
        }
    }
    fn keys(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::English => ("country", "region", "city"),
            Self::Russian => ("country_rus", "region_rus", "city_rus"),
            Self::Ukrainian => ("country_ua", "region_ua", "city_ua"),
        }
    }
}

/// Query Geo-IP once with English names. No fallback or retry occurs.
pub fn lookup(transport: &impl Transport, ip: IpAddr) -> Result<IpInsight, Error> {
    lookup_in(transport, ip, Language::English)
}

/// Query Geo-IP once using the requested name language.
pub fn lookup_in(
    transport: &impl Transport,
    ip: IpAddr,
    language: Language,
) -> Result<IpInsight, Error> {
    let url = format!("https://api.2ip.ua/geo.json?ip={ip}");
    let response = transport.get(&url).map_err(|error| match error {
        TransportError::ResponseTooLarge => Error::ResponseTooLarge,
        other => Error::Transport(other),
    })?;
    parse_response(ip, language, response)
}

fn parse_response(
    ip: IpAddr,
    language: Language,
    response: HttpResponse,
) -> Result<IpInsight, Error> {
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
    .and_then(|code| {
        if valid_country(&code) {
            Some(code)
        } else {
            invalid("location.country.code", &mut issues);
            None
        }
    });
    let (country_key, region_key, city_key) = language.keys();
    let country_name = name(
        object,
        country_key,
        "location.country.name",
        language,
        &mut issues,
    );
    let region_name = name(
        object,
        region_key,
        "location.region.name",
        language,
        &mut issues,
    );
    let city = name(object, city_key, "location.city", language, &mut issues);
    let latitude = coordinate(
        object.get("latitude"),
        "location.coordinates.latitude",
        -90.0,
        90.0,
        true,
        &mut issues,
    );
    let longitude = coordinate(
        object.get("longitude"),
        "location.coordinates.longitude",
        -180.0,
        180.0,
        true,
        &mut issues,
    );
    Ok(IpInsight {
        ip,
        source: Source {
            provider: "2ip.ua".into(),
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

fn name(
    object: &Map<String, Value>,
    key: &str,
    field: &str,
    language: Language,
    issues: &mut Vec<FieldIssue>,
) -> Option<LocalizedText> {
    text(object.get(key), field, issues).map(|value| LocalizedText {
        value,
        language: Some(language.tag().into()),
    })
}
