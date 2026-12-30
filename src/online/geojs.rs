//! GeoJS country lookup for one explicitly selected IP address.

use crate::normalize::{check_ip, decode, invalid, text, valid_country};
use crate::provider::{LookupError, Provider};
use crate::transport::{Error, Transport, TransportError, MAX_RESPONSE_BYTES};
use crate::{Country, IpInsight, LocalizedText, Location, Source};
use std::net::IpAddr;
use std::time::SystemTime;

/// GeoJS's country-only HTTPS endpoint, bound to a caller-selected transport.
pub struct GeoJs<'a, T: Transport + ?Sized> {
    transport: &'a T,
}

impl<'a, T: Transport + ?Sized> GeoJs<'a, T> {
    /// Bind the transport without contacting GeoJS.
    pub fn new(transport: &'a T) -> Self {
        Self { transport }
    }
}

impl<T: Transport + ?Sized> Provider for GeoJs<'_, T> {
    fn lookup(&self, ip: IpAddr) -> Result<IpInsight, LookupError> {
        lookup(self.transport, ip).map_err(LookupError::from)
    }
}

/// Look up the country for one IP with a single keyless HTTPS request.
pub fn lookup<T: Transport + ?Sized>(transport: &T, ip: IpAddr) -> Result<IpInsight, Error> {
    let url = format!("https://get.geojs.io/v1/ip/country/{ip}.json");
    let response = transport.get(&url).map_err(|error| match error {
        TransportError::ResponseTooLarge => Error::ResponseTooLarge,
        other => Error::Transport(other),
    })?;
    if response.body.len() > MAX_RESPONSE_BYTES {
        return Err(Error::ResponseTooLarge);
    }
    if !(200..300).contains(&response.status) {
        return Err(Error::HttpStatus(response.status));
    }

    let value = decode(&response)?.map_err(|_| Error::MalformedResponse)?;
    let object = value.as_object().ok_or(Error::MalformedResponse)?;
    check_ip(&value, ip)?;

    let mut issues = Vec::new();
    let code = text(object.get("country"), "location.country.code", &mut issues).filter(|code| {
        if valid_country(code) {
            true
        } else {
            invalid("location.country.code", &mut issues);
            false
        }
    });
    let name = text(object.get("name"), "location.country.name", &mut issues).and_then(|value| {
        if value.trim().is_empty() || value.chars().any(char::is_control) {
            invalid("location.country.name", &mut issues);
            None
        } else {
            Some(LocalizedText {
                value,
                language: Some("en".into()),
            })
        }
    });
    let country = if code.is_some() || name.is_some() {
        Some(Country { code, name })
    } else {
        None
    };

    Ok(IpInsight {
        ip,
        source: Source {
            provider: "geojs.io".into(),
            retrieved_at: SystemTime::now(),
            data_updated_at: None,
        },
        location: Location {
            country,
            ..Default::default()
        },
        network: Default::default(),
        classification: Default::default(),
        issues,
    })
}
