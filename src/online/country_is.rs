//! Country.is lookup for a caller-selected IPv4 or IPv6 address.
//!
//! The request sends the address to Country.is. Country geolocation is
//! approximate. The caller decides whether the provider's terms are suitable.

use crate::normalize::{check_ip, decode, invalid, text, valid_country};
use crate::provider::{LookupError, Provider};
use crate::transport::{Error, Transport, TransportError, MAX_RESPONSE_BYTES};
use crate::{Country, IpInsight, Location, Source};
use std::net::IpAddr;
use std::time::SystemTime;

const COUNTRY_CODE_FIELD: &str = "location.country.code";

/// A Country.is provider bound to a caller-selected transport.
pub struct CountryIs<'a, T: Transport + ?Sized> {
    transport: &'a T,
}

impl<'a, T: Transport + ?Sized> CountryIs<'a, T> {
    /// Bind the transport without contacting the service.
    pub fn new(transport: &'a T) -> Self {
        Self { transport }
    }
}

impl<T: Transport + ?Sized> Provider for CountryIs<'_, T> {
    fn lookup(&self, ip: IpAddr) -> Result<IpInsight, LookupError> {
        lookup(self.transport, ip).map_err(LookupError::from)
    }
}

/// Look up the approximate country for one IP over HTTPS, without retries or fallback.
pub fn lookup<T: Transport + ?Sized>(transport: &T, ip: IpAddr) -> Result<IpInsight, Error> {
    let url = format!("https://api.country.is/{ip}");
    let response = transport.get(&url).map_err(|error| match error {
        TransportError::ResponseTooLarge => Error::ResponseTooLarge,
        other => Error::Transport(other),
    })?;
    if response.body.len() > MAX_RESPONSE_BYTES {
        return Err(Error::ResponseTooLarge);
    }
    match response.status {
        200..=299 => {}
        404 => return Err(Error::NotFound),
        status => return Err(Error::HttpStatus(status)),
    }

    let value = decode(&response)?.map_err(|_| Error::MalformedResponse)?;
    let object = value.as_object().ok_or(Error::MalformedResponse)?;
    check_ip(&value, ip)?;

    let mut issues = Vec::new();
    let country = text(object.get("country"), COUNTRY_CODE_FIELD, &mut issues).and_then(|code| {
        if valid_country(&code) {
            Some(Country {
                code: Some(code),
                name: None,
            })
        } else {
            invalid(COUNTRY_CODE_FIELD, &mut issues);
            None
        }
    });
    Ok(IpInsight {
        ip,
        source: Source {
            provider: "country.is".into(),
            retrieved_at: SystemTime::now(),
            data_updated_at: None,
        },
        location: Location {
            country,
            ..Location::default()
        },
        network: Default::default(),
        classification: Default::default(),
        issues,
    })
}
