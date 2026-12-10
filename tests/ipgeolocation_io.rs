#![cfg(feature = "ipgeolocation-io")]
use ip_insight_rs::online::ipgeolocation_io::{
    lookup, Error, HttpResponse, Transport, TransportError, MAX_RESPONSE_BYTES,
};
use ip_insight_rs::provider::{Provider, RemoteProvider, RemoteService};
use std::net::IpAddr;
use std::sync::atomic::{AtomicUsize, Ordering};

struct Fake {
    status: u16,
    body: Vec<u8>,
    calls: AtomicUsize,
}
impl Transport for Fake {
    fn get(&self, _: &str) -> Result<HttpResponse, TransportError> {
        panic!("must not fall back to anonymous")
    }
    fn get_with_api_key(&self, url: &str, key: &str) -> Result<HttpResponse, TransportError> {
        assert_eq!(url, "https://api.ipgeolocation.io/v3/ipgeo?ip=203.0.113.42");
        assert_eq!(key, "fake+key&admin=1");
        self.calls.fetch_add(1, Ordering::SeqCst);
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
        calls: AtomicUsize::new(0),
    }
}

#[test]
fn documented_v3_response_maps_to_shared_contract() {
    let response = r#"{"ip":"203.0.113.42","location":{"continent_code":"EU","continent_name":"Europe","country_code2":"SE","country_name":"Sweden","state_prov":"Stockholm County","state_code":"SE-AB","district":"Stockholm","city":"Stockholm","zipcode":"00123","latitude":"59.40510","longitude":"17.95510"},"asn":{"as_number":"AS1257","organization":"Example AS","domain":"as.example"},"company":{"name":"Example company","domain":"example.com"},"time_zone":{"name":"Europe/Stockholm","offset":1,"offset_with_dst":2}}"#;
    let transport = fake(200, response);
    let provider = RemoteProvider::new(
        &transport,
        RemoteService::IpGeolocationIo {
            key: "fake+key&admin=1",
        },
    );
    let result = (&provider as &dyn Provider).lookup(ip()).unwrap();
    assert_eq!(result.source.provider, "ipgeolocation.io");
    assert_eq!(result.location.country.unwrap().code.as_deref(), Some("SE"));
    assert_eq!(result.location.postal_code.as_deref(), Some("00123"));
    assert_eq!(result.location.coordinates.unwrap().latitude, Some(59.4051));
    assert_eq!(
        result.location.time_zone.unwrap().utc_offset_seconds,
        Some(7200)
    );
    assert_eq!(result.network.asn, Some(1257));
    assert_eq!(
        result.network.as_organization.as_deref(),
        Some("Example AS")
    );
    assert_eq!(
        result.network.organization.as_deref(),
        Some("Example company")
    );
    assert!(result.issues.is_empty());
}

#[test]
fn malformed_payloads_and_wrong_ips_are_not_successful() {
    let key = "fake+key&admin=1";
    assert!(matches!(
        lookup(&fake(401, "{}"), ip(), key),
        Err(Error::HttpStatus(401))
    ));
    assert!(matches!(
        lookup(&fake(200, "{"), ip(), key),
        Err(Error::MalformedResponse)
    ));
    assert!(matches!(
        lookup(&fake(200, r#"{"ip":"203.0.113.43"}"#), ip(), key),
        Err(Error::IpMismatch)
    ));
    let large = Fake {
        status: 200,
        body: vec![0; MAX_RESPONSE_BYTES + 1],
        calls: AtomicUsize::new(0),
    };
    assert!(matches!(
        lookup(&large, ip(), key),
        Err(Error::ResponseTooLarge)
    ));
}

#[test]
fn malformed_optional_values_are_reported_without_discarding_valid_fields() {
    let body = r#"{"ip":"203.0.113.42","location":{"country_code2":"XX","country_name":"Sweden","latitude":"91","longitude":"17.5"},"asn":{"as_number":"AS-1"},"time_zone":{"name":"Bad/Zone","offset_with_dst":30}}"#;
    let result = lookup(&fake(200, body), ip(), "fake+key&admin=1").unwrap();
    assert_eq!(result.location.country.unwrap().code, None);
    assert_eq!(result.location.coordinates.unwrap().longitude, Some(17.5));
    assert_eq!(result.network.asn, None);
    assert_eq!(result.location.time_zone, None);
    assert_eq!(result.issues.len(), 5);
}

#[test]
fn invalid_key_is_rejected_without_calling_transport() {
    let transport = fake(200, "{}");
    assert!(matches!(
        lookup(&transport, ip(), "bad\nkey"),
        Err(Error::InvalidCredential)
    ));
    assert_eq!(transport.calls.load(Ordering::SeqCst), 0);
    struct Anonymous;
    impl Transport for Anonymous {
        fn get(&self, _: &str) -> Result<HttpResponse, TransportError> {
            panic!("no anonymous fallback")
        }
    }
    assert!(matches!(
        lookup(&Anonymous, ip(), "key"),
        Err(Error::Transport(TransportError::AuthenticationUnsupported))
    ));
}

#[test]
fn ipv6_and_fractional_hour_offset_are_preserved() {
    struct V6;
    impl Transport for V6 {
        fn get(&self, _: &str) -> Result<HttpResponse, TransportError> {
            panic!("no anonymous fallback")
        }
        fn get_with_api_key(&self, url: &str, _: &str) -> Result<HttpResponse, TransportError> {
            assert_eq!(url, "https://api.ipgeolocation.io/v3/ipgeo?ip=2001:db8::1");
            Ok(HttpResponse { status: 200, body: br#"{"ip":"2001:db8::1","time_zone":{"name":"Asia/Kathmandu","offset_with_dst":5.75}}"#.to_vec() })
        }
    }
    let result = lookup(&V6, "2001:db8::1".parse().unwrap(), "synthetic").unwrap();
    assert_eq!(
        result.location.time_zone.unwrap().utc_offset_seconds,
        Some(20700)
    );
    assert!(result.issues.is_empty());
}
