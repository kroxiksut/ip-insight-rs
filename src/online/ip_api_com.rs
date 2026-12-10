//! ip-api.com Pro single-IP HTTPS lookup.
//! The key is passed in the URL query and may be recorded by intermediaries.
use crate::normalize::{
    boolean, check_ip_field, coordinate, decode, invalid, localized, text, valid_country,
};
use crate::transport::valid_query_token;
#[cfg(feature = "http")]
pub use crate::transport::UreqTransport;
pub use crate::transport::{Error, HttpResponse, Transport, TransportError, MAX_RESPONSE_BYTES};
use crate::{
    Classification, Continent, Coordinates, Country, IpInsight, Location, Network, Region, Source,
    TimeZone,
};
use serde_json::Value;
use std::net::IpAddr;
use std::time::SystemTime;

const FIELDS: &str = "status,message,continent,continentCode,country,countryCode,region,regionName,city,district,zip,lat,lon,timezone,offset,isp,org,as,asname,mobile,proxy,hosting,query";
/// Look up one IP using a caller-provided Pro key; no retries or fallback occur.
/// The provider, intermediaries and network traces may log query keys.
pub fn lookup(transport: &impl Transport, ip: IpAddr, key: &str) -> Result<IpInsight, Error> {
    if !valid_query_token(key) {
        return Err(Error::InvalidCredential);
    }
    let url = format!("https://pro.ip-api.com/json/{ip}?fields={FIELDS}");
    let response = transport
        .get_with_query_key(&url, key)
        .map_err(|error| match error {
            TransportError::ResponseTooLarge => Error::ResponseTooLarge,
            other => Error::Transport(other),
        })?;
    parse_response(ip, response)
}
/// Explicitly use the non-commercial free HTTP endpoint, with rate-limit-aware transport.
/// HTTP does not protect the requested IP or response against observation or modification.
pub fn lookup_free(transport: &impl Transport, ip: IpAddr) -> Result<IpInsight, Error> {
    let url = format!("http://ip-api.com/json/{ip}?fields={FIELDS}");
    let response = transport
        .get_ip_api_free(&url)
        .map_err(|error| match error {
            TransportError::ResponseTooLarge => Error::ResponseTooLarge,
            other => Error::Transport(other),
        })?;
    let mut result = parse_response(ip, response)?;
    result.source.provider = "ip-api.com-free".into();
    Ok(result)
}
fn parse_response(ip: IpAddr, response: HttpResponse) -> Result<IpInsight, Error> {
    let parsed = decode(&response)?;
    if parsed
        .as_ref()
        .ok()
        .and_then(|v| v.get("status"))
        .and_then(Value::as_str)
        == Some("fail")
    {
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
    if object.get("status").and_then(Value::as_str) != Some("success") {
        return Err(Error::MalformedResponse);
    }
    check_ip_field(&value, ip, "query")?;
    let mut issues = Vec::new();
    let country_code = text(
        object.get("countryCode"),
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
        object.get("continentCode"),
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
    let region_code = text(object.get("region"), "location.region.code", &mut issues);
    let region_name = localized(text(
        object.get("regionName"),
        "location.region.name",
        &mut issues,
    ));
    let city = localized(text(object.get("city"), "location.city", &mut issues));
    let district = localized(text(
        object.get("district"),
        "location.district",
        &mut issues,
    ));
    let postal_code = text(object.get("zip"), "location.postal_code", &mut issues);
    let latitude = coordinate(
        object.get("lat"),
        "location.coordinates.latitude",
        -90.0,
        90.0,
        false,
        &mut issues,
    );
    let longitude = coordinate(
        object.get("lon"),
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
    .and_then(|name| match jiff_tzdb::get(&name) {
        Some((canonical, _)) => Some(canonical.to_owned()),
        None => {
            invalid("location.time_zone.iana", &mut issues);
            None
        }
    });
    let offset = match object.get("offset") {
        None | Some(Value::Null) => None,
        Some(v) => match v.as_i64() {
            Some(n) if (-50400..=50400).contains(&n) => Some(n as i32),
            _ => {
                invalid("location.time_zone.utc_offset_seconds", &mut issues);
                None
            }
        },
    };
    let mut as_organization = None;
    let asn = text(object.get("as"), "network.asn", &mut issues).and_then(|value| {
        let (prefix, org) = value.split_once(' ').unwrap_or((&value, ""));
        let number = prefix
            .strip_prefix("AS")
            .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|s| s.parse::<u32>().ok())
            .filter(|n| *n > 0);
        if number.is_none() {
            invalid("network.asn", &mut issues);
        } else if !org.trim().is_empty() {
            as_organization = Some(org.trim().to_owned());
        }
        number
    });
    let as_name = text(object.get("asname"), "network.as_name", &mut issues);
    let isp = text(object.get("isp"), "network.isp", &mut issues);
    let organization = text(object.get("org"), "network.organization", &mut issues);
    let proxy_vpn_or_tor = boolean(
        object.get("proxy"),
        "classification.proxy_vpn_or_tor",
        &mut issues,
    );
    let hosting = boolean(object.get("hosting"), "classification.hosting", &mut issues);
    let mobile = boolean(object.get("mobile"), "classification.mobile", &mut issues);
    Ok(IpInsight {
        ip,
        source: Source {
            provider: "ip-api.com".into(),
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
            district,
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
        },
        network: Network {
            asn,
            as_name,
            as_organization,
            isp,
            organization,
            ..Default::default()
        },
        classification: Classification {
            proxy_vpn_or_tor,
            hosting,
            mobile,
            ..Default::default()
        },
        issues,
    })
}
