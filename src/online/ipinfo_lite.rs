//! IPinfo Lite single-IP lookup. A caller-supplied access token is required.
//!
//! The token is sent in an Authorization header, never in the request URL.
//! No request is made until [`lookup`](crate::online::ipinfo_lite::lookup) is called.

use std::net::IpAddr;
use std::time::SystemTime;

use serde_json::Value;

use crate::normalize::{check_ip, decode, invalid, localized, text, valid_country};
use crate::transport::valid_bearer;
#[cfg(feature = "http")]
pub use crate::transport::UreqTransport;
pub use crate::transport::{Error, HttpResponse, Transport, TransportError, MAX_RESPONSE_BYTES};
use crate::{Continent, Country, IpInsight, Location, Network, Source};

/// Query IPinfo Lite once with a caller-provided token. No fallback or retry occurs.
/// The provider's attribution and data licence requirements apply to the result.
pub fn lookup(transport: &impl Transport, ip: IpAddr, token: &str) -> Result<IpInsight, Error> {
    if !valid_bearer(token) {
        return Err(Error::InvalidCredential);
    }
    let url = format!("https://api.ipinfo.io/lite/{ip}");
    let response = transport
        .get_with_bearer(&url, token)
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
    Ok(normalize_response(ip, object))
}

pub(crate) fn normalize_response(ip: IpAddr, object: &serde_json::Map<String, Value>) -> IpInsight {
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
    let country_name = localized(text(
        object.get("country"),
        "location.country.name",
        &mut issues,
    ));
    let continent_code = text(
        object.get("continent_code"),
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
        object.get("continent"),
        "location.continent.name",
        &mut issues,
    ));
    let asn = crate::normalize::prefixed_asn(object.get("asn"), &mut issues);
    let as_name = text(object.get("as_name"), "network.as_name", &mut issues);
    let as_domain = text(object.get("as_domain"), "network.as_domain", &mut issues);
    IpInsight {
        ip,
        source: Source {
            provider: "ipinfo-lite".into(),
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
            continent: if continent_code.is_some() || continent_name.is_some() {
                Some(Continent {
                    code: continent_code,
                    name: continent_name,
                })
            } else {
                None
            },
            ..Default::default()
        },
        network: Network {
            asn,
            as_name,
            as_domain,
            ..Default::default()
        },
        classification: Default::default(),
        issues,
    }
}
