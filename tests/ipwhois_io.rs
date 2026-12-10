#![cfg(feature = "ipwhois-io")]
use ip_insight_rs::ipwhois_io::{
    lookup, Error, HttpResponse, Transport, TransportError, MAX_RESPONSE_BYTES,
};
use std::net::IpAddr;

struct Fake(u16, Vec<u8>);
impl Transport for Fake {
    fn get(&self, url: &str) -> Result<HttpResponse, TransportError> {
        assert_eq!(url, "https://ipwho.is/203.0.113.42");
        Ok(HttpResponse {
            status: self.0,
            body: self.1.clone(),
        })
    }
}
fn ip() -> IpAddr {
    "203.0.113.42".parse().unwrap()
}
fn fake(status: u16, body: &str) -> Fake {
    Fake(status, body.as_bytes().to_vec())
}

#[test]
fn free_response_maps_geography_network_and_zone_without_inventing_security() {
    let body = r#"{"success":true,"ip":"203.0.113.42","continent":"Europe","continent_code":"EU","country":"Switzerland","country_code":"CH","region":"Zurich","region_code":"ZH","city":"Zurich","postal":"8001","latitude":47.37,"longitude":8.54,"connection":{"asn":64501,"org":"Example network","isp":"Example ISP","domain":"example.net"},"timezone":{"id":"Europe/Zurich","offset":3600}}"#;
    let result = lookup(&fake(200, body), ip()).unwrap();
    assert_eq!(result.source.provider, "ipwhois.io");
    assert_eq!(result.location.country.unwrap().code.as_deref(), Some("CH"));
    assert_eq!(result.location.region.unwrap().code.as_deref(), Some("ZH"));
    assert_eq!(result.location.postal_code.as_deref(), Some("8001"));
    assert_eq!(result.location.coordinates.unwrap().latitude, Some(47.37));
    let zone = result.location.time_zone.unwrap();
    assert_eq!(zone.iana.as_deref(), Some("Europe/Zurich"));
    assert_eq!(zone.utc_offset_seconds, Some(3600));
    assert_eq!(result.network.asn, Some(64501));
    assert_eq!(
        result.network.organization.as_deref(),
        Some("Example network")
    );
    assert_eq!(result.network.isp.as_deref(), Some("Example ISP"));
    assert_eq!(result.classification.vpn, None);
    assert!(result.issues.is_empty());
}

#[test]
fn provider_failure_even_with_http_200_and_missing_success_are_not_successes() {
    assert!(matches!(
        lookup(
            &fake(200, r#"{"success":false,"message":"reserved"}"#),
            ip()
        ),
        Err(Error::Provider { status: 200, .. })
    ));
    assert!(matches!(
        lookup(&fake(200, r#"{"ip":"203.0.113.42"}"#), ip()),
        Err(Error::MalformedResponse)
    ));
    assert!(matches!(
        lookup(&fake(429, "too many"), ip()),
        Err(Error::HttpStatus(429))
    ));
}

#[test]
fn wrong_ip_malformed_json_and_oversized_response_fail() {
    assert!(matches!(
        lookup(&fake(200, r#"{"success":true,"ip":"203.0.113.43"}"#), ip()),
        Err(Error::IpMismatch)
    ));
    assert!(matches!(
        lookup(&fake(200, "{"), ip()),
        Err(Error::MalformedResponse)
    ));
    assert!(matches!(
        lookup(&Fake(200, vec![b' '; MAX_RESPONSE_BYTES + 1]), ip()),
        Err(Error::ResponseTooLarge)
    ));
}

#[test]
fn invalid_optional_values_are_reported_and_do_not_discard_valid_data() {
    let body = r#"{"success":true,"ip":"203.0.113.42","country":"Switzerland","country_code":"XX","latitude":91,"longitude":8.54,"connection":{"asn":-1},"timezone":{"id":"Not/AZone","offset":999999}}"#;
    let r = lookup(&fake(200, body), ip()).unwrap();
    assert_eq!(r.location.country.unwrap().code, None);
    assert_eq!(r.location.coordinates.unwrap().longitude, Some(8.54));
    assert_eq!(r.location.time_zone, None);
    assert_eq!(r.network.asn, None);
    assert_eq!(r.issues.len(), 5);
}
