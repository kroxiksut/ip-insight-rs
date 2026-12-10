#![cfg(feature = "ipapi-co")]
use ip_insight_rs::ipapi_co::{
    lookup, lookup_with_key, Error, HttpResponse, Transport, TransportError, MAX_RESPONSE_BYTES,
};
use std::net::IpAddr;
use std::sync::atomic::{AtomicUsize, Ordering};

struct Fake {
    status: u16,
    body: Vec<u8>,
    anonymous: AtomicUsize,
    authenticated: AtomicUsize,
}
impl Transport for Fake {
    fn get(&self, url: &str) -> Result<HttpResponse, TransportError> {
        assert_eq!(url, "https://ipapi.co/203.0.113.42/json/");
        self.anonymous.fetch_add(1, Ordering::SeqCst);
        Ok(HttpResponse {
            status: self.status,
            body: self.body.clone(),
        })
    }
    fn get_with_query_key(&self, url: &str, key: &str) -> Result<HttpResponse, TransportError> {
        assert_eq!(url, "https://ipapi.co/203.0.113.42/json/");
        assert_eq!(key, "fake+key&x=1");
        self.authenticated.fetch_add(1, Ordering::SeqCst);
        Ok(HttpResponse {
            status: self.status,
            body: self.body.clone(),
        })
    }
}
fn ip() -> IpAddr {
    "203.0.113.42".parse().unwrap()
}
fn fake(status: u16, body: &str) -> Fake {
    Fake {
        status,
        body: body.as_bytes().to_vec(),
        anonymous: AtomicUsize::new(0),
        authenticated: AtomicUsize::new(0),
    }
}

#[test]
fn documented_response_maps_fields_and_preserves_unknown_flags() {
    let body = r#"{"ip":"203.0.113.42","country":"US","country_code":"US","country_name":"United States","continent_code":"NA","region":"California","region_code":"CA","city":"Mountain View","postal":"09403","latitude":37.386,"longitude":-122.0838,"timezone":"America/Los_Angeles","utc_offset":"-0800","asn":"AS15169","org":"Example"}"#;
    let f = fake(200, body);
    let r = lookup(&f, ip()).unwrap();
    assert_eq!(f.anonymous.load(Ordering::SeqCst), 1);
    assert_eq!(r.location.country.unwrap().code.as_deref(), Some("US"));
    let region = r.location.region.unwrap();
    assert_eq!(region.code.as_deref(), Some("CA"));
    assert_eq!(region.code_scheme, None);
    assert_eq!(r.location.postal_code.as_deref(), Some("09403"));
    assert_eq!(r.location.coordinates.unwrap().longitude, Some(-122.0838));
    let zone = r.location.time_zone.unwrap();
    assert_eq!(zone.iana.as_deref(), Some("America/Los_Angeles"));
    assert_eq!(zone.utc_offset_seconds, Some(-28800));
    assert_eq!(r.network.asn, Some(15169));
    assert_eq!(r.network.organization.as_deref(), Some("Example"));
    assert_eq!(r.classification.vpn, None);
    assert!(r.issues.is_empty());
}
#[test]
fn conflicting_country_codes_are_not_silently_trusted() {
    let r = lookup(
        &fake(
            200,
            r#"{"ip":"203.0.113.42","country":"US","country_code":"CA"}"#,
        ),
        ip(),
    )
    .unwrap();
    assert_eq!(r.location.country, None);
    assert_eq!(
        r.issues[0].kind,
        ip_insight_rs::FieldIssueKind::ConflictingValues
    );
}
#[test]
fn provider_errors_http_errors_and_wrong_ip_do_not_become_success() {
    assert!(matches!(
        lookup(
            &fake(200, r#"{"error":true,"reason":"Reserved IP Address"}"#),
            ip()
        ),
        Err(Error::Provider { status: 200, .. })
    ));
    assert!(matches!(
        lookup(&fake(429, r#"{"error":true,"reason":"RateLimited"}"#), ip()),
        Err(Error::Provider { status: 429, .. })
    ));
    assert!(matches!(
        lookup(&fake(503, "down"), ip()),
        Err(Error::HttpStatus(503))
    ));
    assert!(matches!(
        lookup(&fake(200, r#"{"ip":"203.0.113.43"}"#), ip()),
        Err(Error::IpMismatch)
    ));
    assert!(matches!(
        lookup(&fake(200, "{"), ip()),
        Err(Error::MalformedResponse)
    ));
    let f = Fake {
        status: 200,
        body: vec![b' '; MAX_RESPONSE_BYTES + 1],
        anonymous: AtomicUsize::new(0),
        authenticated: AtomicUsize::new(0),
    };
    assert!(matches!(lookup(&f, ip()), Err(Error::ResponseTooLarge)));
}
#[test]
fn invalid_fields_are_reported_without_rejecting_valid_fields() {
    let body = r#"{"ip":"203.0.113.42","country_code":"XX","latitude":91,"longitude":8.54,"timezone":"Not/AZone","utc_offset":"+1460","asn":"AS-1"}"#;
    let r = lookup(&fake(200, body), ip()).unwrap();
    assert_eq!(r.location.country, None);
    assert_eq!(r.location.coordinates.unwrap().longitude, Some(8.54));
    assert_eq!(r.location.time_zone, None);
    assert_eq!(r.network.asn, None);
    assert_eq!(r.issues.len(), 5);
}
#[test]
fn credentials_require_explicit_transport_support_and_reject_invalid_values() {
    let f = fake(200, r#"{"ip":"203.0.113.42"}"#);
    lookup_with_key(&f, ip(), "fake+key&x=1").unwrap();
    assert_eq!(f.authenticated.load(Ordering::SeqCst), 1);
    assert!(matches!(
        lookup_with_key(&f, ip(), "bad\nkey"),
        Err(Error::InvalidCredential)
    ));
    struct Anonymous;
    impl Transport for Anonymous {
        fn get(&self, _: &str) -> Result<HttpResponse, TransportError> {
            panic!("must not send anonymous request")
        }
    }
    assert!(matches!(
        lookup_with_key(&Anonymous, ip(), "key"),
        Err(Error::Transport(TransportError::AuthenticationUnsupported))
    ));
}
