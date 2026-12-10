#![cfg(feature = "twoip-io")]

use std::net::IpAddr;
use std::sync::atomic::{AtomicUsize, Ordering};

use ip_insight_rs::twoip_io::{
    lookup, Error, HttpResponse, Transport, TransportError, MAX_RESPONSE_BYTES,
};

struct Fake {
    status: u16,
    body: Vec<u8>,
    calls: AtomicUsize,
}
impl Transport for Fake {
    fn get(&self, _: &str) -> Result<HttpResponse, TransportError> {
        panic!("credentials require explicit transport support")
    }
    fn get_with_query_token(&self, url: &str, token: &str) -> Result<HttpResponse, TransportError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        assert_eq!(url, "https://api.2ip.io/203.0.113.42");
        assert!(!url.contains("fake+token"));
        assert_eq!(token, "fake+token");
        Ok(HttpResponse {
            status: self.status,
            body: self.body.clone(),
        })
    }
}
fn ip() -> IpAddr {
    "203.0.113.42".parse().unwrap()
}
fn response(status: u16, body: &str) -> Fake {
    Fake {
        status,
        body: body.as_bytes().to_vec(),
        calls: AtomicUsize::new(0),
    }
}

#[test]
fn response_maps_string_coordinates_asn_and_validated_time_zone() {
    let body = r#"{"ip":"203.0.113.42","city":"Example","lat":"47.37688660","lon":"8.54169400","country":"Switzerland","code":"CH","timezone":"Europe/Zurich","asn":{"id":"19281","name":"Example AS","hosting":false}}"#;
    let transport = response(200, body);
    let r = lookup(&transport, ip(), "fake+token").unwrap();
    assert_eq!(transport.calls.load(Ordering::SeqCst), 1);
    assert_eq!(r.location.country.unwrap().code.as_deref(), Some("CH"));
    assert_eq!(r.location.coordinates.unwrap().latitude, Some(47.37688660));
    assert_eq!(
        r.location.time_zone.unwrap().iana.as_deref(),
        Some("Europe/Zurich")
    );
    assert_eq!(r.network.asn, Some(19281));
    assert_eq!(r.network.as_name.as_deref(), Some("Example AS"));
    assert_eq!(r.classification.hosting, Some(false));
    assert_eq!(r.classification.vpn, None);
    assert!(r.issues.is_empty());
}

#[test]
fn malformed_optional_fields_are_omitted_and_reported() {
    let body = r#"{"ip":"203.0.113.42","code":"XX","lat":"NaN","lon":"181","timezone":"Europe/Not_A_Zone","asn":{"id":"-1","hosting":"maybe"}}"#;
    let r = lookup(&response(200, body), ip(), "fake+token").unwrap();
    assert_eq!(r.location.country, None);
    assert_eq!(r.location.coordinates, None);
    assert_eq!(r.location.time_zone, None);
    assert_eq!(r.network.asn, None);
    assert_eq!(r.classification.hosting, None);
    assert_eq!(r.issues.len(), 6);
}

#[test]
fn missing_malformed_wrong_ip_and_oversized_bodies_fail() {
    assert!(matches!(
        lookup(&response(200, "{}"), ip(), "fake+token"),
        Err(Error::InvalidIp)
    ));
    assert!(matches!(
        lookup(
            &response(200, r#"{"ip":"203.0.113.43"}"#),
            ip(),
            "fake+token"
        ),
        Err(Error::IpMismatch)
    ));
    assert!(matches!(
        lookup(&response(200, "{"), ip(), "fake+token"),
        Err(Error::MalformedResponse)
    ));
    let huge = Fake {
        status: 200,
        body: vec![b' '; MAX_RESPONSE_BYTES + 1],
        calls: AtomicUsize::new(0),
    };
    assert!(matches!(
        lookup(&huge, ip(), "fake+token"),
        Err(Error::ResponseTooLarge)
    ));
}

#[test]
fn provider_and_http_failures_do_not_expose_token_or_response() {
    let fake = response(429, r#"{"error":{"message":"secret response"}}"#);
    let err = lookup(&fake, ip(), "fake+token").unwrap_err();
    assert!(matches!(err, Error::Provider { status: 429, .. }));
    let rendered = format!("{err:?} {err}");
    assert!(!rendered.contains("fake+token"));
    assert!(!rendered.contains("secret response"));
    assert!(matches!(
        lookup(&response(503, "down"), ip(), "fake+token"),
        Err(Error::HttpStatus(503))
    ));
}

#[test]
fn invalid_token_never_reaches_transport() {
    let fake = response(200, "{}");
    for token in ["", "line\r\nbreak"] {
        assert!(matches!(
            lookup(&fake, ip(), token),
            Err(Error::InvalidCredential)
        ));
    }
    assert_eq!(fake.calls.load(Ordering::SeqCst), 0);
}

#[test]
fn transport_without_query_token_support_does_not_send_request() {
    struct Anonymous;
    impl Transport for Anonymous {
        fn get(&self, _: &str) -> Result<HttpResponse, TransportError> {
            panic!("must not fall back to anonymous GET")
        }
    }
    assert!(matches!(
        lookup(&Anonymous, ip(), "fake+token"),
        Err(Error::Transport(TransportError::AuthenticationUnsupported))
    ));
}
