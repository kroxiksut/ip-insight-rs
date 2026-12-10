//! DaData city-by-IP lookup. Its response does not echo the requested IP.
use crate::normalize::{coordinate, decode, invalid, text, valid_country};
use crate::transport::valid_bearer;
#[cfg(feature = "http")]
pub use crate::transport::UreqTransport;
pub use crate::transport::{Error, HttpResponse, Transport, TransportError, MAX_RESPONSE_BYTES};
use crate::{
    Coordinates, Country, IpInsight, LocalizedText, Location, Network, Region, RegionCodeScheme,
    Source,
};
use serde_json::Value;
use std::net::IpAddr;
use std::time::SystemTime;

/// Language used for provider-supplied names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Russian,
    English,
}
impl Language {
    fn code(self) -> &'static str {
        match self {
            Self::Russian => "ru",
            Self::English => "en",
        }
    }
    fn label(self, value: Option<String>) -> Option<LocalizedText> {
        value.map(|value| LocalizedText {
            value,
            language: Some(self.code().into()),
        })
    }
}

/// Look up an IP with Russian labels and an application-owned key.
pub fn lookup(transport: &impl Transport, ip: IpAddr, key: &str) -> Result<IpInsight, Error> {
    lookup_in(transport, ip, key, Language::Russian)
}
/// Look up an IP with the requested language; no retry or fallback occurs.
pub fn lookup_in(
    transport: &impl Transport,
    ip: IpAddr,
    key: &str,
    language: Language,
) -> Result<IpInsight, Error> {
    if !valid_bearer(key) {
        return Err(Error::InvalidCredential);
    }
    let url = format!(
        "https://suggestions.dadata.ru/suggestions/api/4_1/rs/iplocate/address?ip={ip}&language={}",
        language.code()
    );
    let response = transport
        .get_with_token(&url, key)
        .map_err(|error| match error {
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
    if !(200..300).contains(&response.status) {
        return Err(Error::HttpStatus(response.status));
    }
    let value = parsed.map_err(|_| Error::MalformedResponse)?;
    let root = value.as_object().ok_or(Error::MalformedResponse)?;
    // The documented schema has no echoed IP; validate it if a future response supplies one.
    if root.contains_key("ip") {
        crate::normalize::check_ip(&value, ip)?;
    }
    let location = match root.get("location") {
        Some(Value::Null) => return Err(Error::NotFound),
        Some(Value::Object(location)) => location,
        _ => return Err(Error::MalformedResponse),
    };
    let data = location
        .get("data")
        .and_then(Value::as_object)
        .ok_or(Error::MalformedResponse)?;
    let mut issues = Vec::new();
    let country_code = text(
        data.get("country_iso_code"),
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
    let country_name = language.label(text(
        data.get("country"),
        "location.country.name",
        &mut issues,
    ));
    let region_code = text(
        data.get("region_iso_code"),
        "location.region.code",
        &mut issues,
    )
    .and_then(|code| {
        let valid = code.split_once('-').is_some_and(|(country, subdivision)| {
            valid_country(country)
                && country_code.as_deref().is_none_or(|c| c == country)
                && (1..=3).contains(&subdivision.len())
                && subdivision
                    .bytes()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        });
        if valid {
            Some(code)
        } else {
            invalid("location.region.code", &mut issues);
            None
        }
    });
    let region_name = language.label(text(
        data.get("region"),
        "location.region.name",
        &mut issues,
    ));
    let latitude = coordinate(
        data.get("geo_lat"),
        "location.coordinates.latitude",
        -90.0,
        90.0,
        true,
        &mut issues,
    );
    let longitude = coordinate(
        data.get("geo_lon"),
        "location.coordinates.longitude",
        -180.0,
        180.0,
        true,
        &mut issues,
    );
    Ok(IpInsight {
        ip,
        source: Source {
            provider: "dadata.ru".into(),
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
            region: if region_code.is_some() || region_name.is_some() {
                Some(Region {
                    code_scheme: region_code.as_ref().map(|_| RegionCodeScheme::Iso3166_2),
                    code: region_code,
                    name: region_name,
                })
            } else {
                None
            },
            city: language.label(text(data.get("city"), "location.city", &mut issues)),
            postal_code: text(data.get("postal_code"), "location.postal_code", &mut issues),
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
        network: Network::default(),
        classification: Default::default(),
        issues,
    })
}
