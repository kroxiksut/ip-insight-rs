use std::net::IpAddr;
use std::sync::atomic::{AtomicUsize, Ordering};

use ip_insight_rs::ip2location::{HttpResponse, Transport, TransportError, MAX_RESPONSE_BYTES};
use ip_insight_rs::ipinfo_lite::{lookup, Error};

struct Fake {
    status: u16,
    body: Vec<u8>,
    calls: AtomicUsize,
}
impl Transport for Fake {
    fn get(&self, _: &str) -> Result<HttpResponse, TransportError> {
        panic!("credentials must not use anonymous GET")
    }
    fn get_with_bearer(&self, url: &str, token: &str) -> Result<HttpResponse, TransportError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        assert_eq!(url, "https://api.ipinfo.io/lite/203.0.113.42");
        assert!(!url.contains("fake-token"));
        assert_eq!(token, "fake-token");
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
fn lite_fields_normalize_asn_and_keep_unknown_values_unknown() {
    let body = r#"{"ip":"203.0.113.42","asn":"AS15169","as_name":"Example AS","as_domain":"example.test","country_code":"US","country":"United States","continent_code":"NA","continent":"North America"}"#;
    let transport = response(200, body);
    let r = lookup(&transport, ip(), "fake-token").unwrap();
    assert_eq!(transport.calls.load(Ordering::SeqCst), 1);
    assert_eq!(r.ip, ip());
    assert_eq!(r.network.asn, Some(15169));
    assert_eq!(r.network.as_name.as_deref(), Some("Example AS"));
    assert_eq!(r.location.country.unwrap().code.as_deref(), Some("US"));
    assert_eq!(r.location.continent.unwrap().code.as_deref(), Some("NA"));
    assert_eq!(r.location.city, None);
    assert_eq!(r.location.time_zone, None);
    assert_eq!(r.classification.proxy, None);
    assert!(r.issues.is_empty());
}

#[test]
fn invalid_fields_are_reported_without_discarding_valid_fields() {
    let r = lookup(
        &response(
            200,
            r#"{"ip":"203.0.113.42","asn":"AS-1","country_code":"XX","as_name":"Example AS"}"#,
        ),
        ip(),
        "fake-token",
    )
    .unwrap();
    assert_eq!(r.network.asn, None);
    assert_eq!(r.network.as_name.as_deref(), Some("Example AS"));
    assert_eq!(r.location.country, None);
    assert_eq!(r.issues.len(), 2);
}

#[test]
fn missing_malformed_or_wrong_ip_never_becomes_a_success() {
    assert!(matches!(
        lookup(&response(200, r#"{}"#), ip(), "fake-token"),
        Err(Error::InvalidIp)
    ));
    assert!(matches!(
        lookup(
            &response(200, r#"{"ip":"203.0.113.43"}"#),
            ip(),
            "fake-token"
        ),
        Err(Error::IpMismatch)
    ));
    assert!(matches!(
        lookup(&response(200, "{"), ip(), "fake-token"),
        Err(Error::MalformedResponse)
    ));
}

#[test]
fn http_errors_and_oversized_bodies_are_reported() {
    assert!(matches!(
        lookup(&response(401, "{}"), ip(), "fake-token"),
        Err(Error::HttpStatus(401))
    ));
    let fake = Fake {
        status: 200,
        body: vec![b' '; MAX_RESPONSE_BYTES + 1],
        calls: AtomicUsize::new(0),
    };
    assert!(matches!(
        lookup(&fake, ip(), "fake-token"),
        Err(Error::ResponseTooLarge)
    ));
}

#[test]
fn invalid_token_never_reaches_transport() {
    let fake = response(200, "{}");
    for token in ["", "contains space", "line\r\nbreak"] {
        assert!(matches!(
            lookup(&fake, ip(), token),
            Err(Error::InvalidCredential)
        ));
    }
    assert_eq!(fake.calls.load(Ordering::SeqCst), 0);
}

#[test]
fn legacy_transport_without_bearer_support_fails_closed() {
    struct Anonymous;
    impl Transport for Anonymous {
        fn get(&self, _: &str) -> Result<HttpResponse, TransportError> {
            panic!("token must not fall back into URL")
        }
    }
    assert!(matches!(
        lookup(&Anonymous, ip(), "fake-token"),
        Err(Error::Transport(TransportError::AuthenticationUnsupported))
    ));
}
