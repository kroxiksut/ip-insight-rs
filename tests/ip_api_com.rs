#![cfg(feature = "ip-api-com")]
use ip_insight_rs::online::ip_api_com::{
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
        panic!("must not send keyless request")
    }
    fn get_with_query_key(&self, url: &str, key: &str) -> Result<HttpResponse, TransportError> {
        assert_eq!(url, "https://pro.ip-api.com/json/203.0.113.42?fields=status,message,continent,continentCode,country,countryCode,region,regionName,city,district,zip,lat,lon,timezone,offset,isp,org,as,asname,mobile,proxy,hosting,query");
        assert_eq!(key, "fake+key&x=1");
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
fn pro_response_maps_composite_flags_and_shared_contract() {
    let body = r#"{"status":"success","query":"203.0.113.42","continent":"North America","continentCode":"NA","country":"United States","countryCode":"US","region":"CA","regionName":"California","city":"Mountain View","district":"Example","zip":"09403","lat":37.4,"lon":-122.1,"timezone":"America/Los_Angeles","offset":-28800,"isp":"Example ISP","org":"Example network","as":"AS15169 Example AS Organization","asname":"EXAMPLE","mobile":false,"proxy":true,"hosting":true}"#;
    let transport = fake(200, body);
    let source = RemoteProvider::new(
        &transport,
        RemoteService::IpApiCom {
            key: "fake+key&x=1",
        },
    );
    let result = (&source as &dyn Provider).lookup(ip()).unwrap();
    assert_eq!(result.source.provider, "ip-api.com");
    assert_eq!(result.location.country.unwrap().code.as_deref(), Some("US"));
    let region = result.location.region.unwrap();
    assert_eq!(region.code.as_deref(), Some("CA"));
    assert_eq!(region.code_scheme, None);
    assert_eq!(result.location.postal_code.as_deref(), Some("09403"));
    assert_eq!(
        result.location.time_zone.unwrap().utc_offset_seconds,
        Some(-28800)
    );
    assert_eq!(result.network.asn, Some(15169));
    assert_eq!(result.network.as_name.as_deref(), Some("EXAMPLE"));
    assert_eq!(
        result.network.as_organization.as_deref(),
        Some("Example AS Organization")
    );
    assert_eq!(result.classification.proxy_vpn_or_tor, Some(true));
    assert_eq!(result.classification.proxy, None);
    assert_eq!(result.classification.vpn, None);
    assert_eq!(result.classification.tor, None);
    assert_eq!(result.classification.hosting, Some(true));
    assert_eq!(result.classification.mobile, Some(false));
    assert!(result.issues.is_empty());
}
#[test]
fn errors_and_unexpected_ip_do_not_become_success() {
    assert!(matches!(
        lookup(
            &fake(200, r#"{"status":"fail","message":"private range"}"#),
            ip(),
            "fake+key&x=1"
        ),
        Err(Error::Provider { status: 200, .. })
    ));
    assert!(matches!(
        lookup(
            &fake(200, r#"{"query":"203.0.113.42"}"#),
            ip(),
            "fake+key&x=1"
        ),
        Err(Error::MalformedResponse)
    ));
    assert!(matches!(
        lookup(
            &fake(200, r#"{"status":"success","query":"203.0.113.43"}"#),
            ip(),
            "fake+key&x=1"
        ),
        Err(Error::IpMismatch)
    ));
    assert!(matches!(
        lookup(&fake(200, "{"), ip(), "fake+key&x=1"),
        Err(Error::MalformedResponse)
    ));
    assert!(matches!(
        lookup(&fake(503, "down"), ip(), "fake+key&x=1"),
        Err(Error::HttpStatus(503))
    ));
    let too_large = Fake {
        status: 200,
        body: vec![0; MAX_RESPONSE_BYTES + 1],
        calls: AtomicUsize::new(0),
    };
    assert!(matches!(
        lookup(&too_large, ip(), "fake+key&x=1"),
        Err(Error::ResponseTooLarge)
    ));
}
#[test]
fn invalid_fields_are_reported_while_valid_data_survives() {
    let body = r#"{"status":"success","query":"203.0.113.42","country":"United States","countryCode":"XX","lat":91,"lon":-122.1,"timezone":"Fake/Zone","offset":999999,"as":"AS-1 bad","mobile":"yes","proxy":3,"hosting":null}"#;
    let result = lookup(&fake(200, body), ip(), "fake+key&x=1").unwrap();
    assert_eq!(result.location.country.unwrap().code, None);
    assert_eq!(result.location.coordinates.unwrap().longitude, Some(-122.1));
    assert_eq!(result.location.time_zone, None);
    assert_eq!(result.network.asn, None);
    assert_eq!(result.classification.proxy_vpn_or_tor, None);
    assert_eq!(result.issues.len(), 7);
}
#[test]
fn key_is_validated_and_anonymous_transport_never_receives_it() {
    let transport = fake(200, r#"{"status":"success","query":"203.0.113.42"}"#);
    assert!(matches!(
        lookup(&transport, ip(), "bad\nkey"),
        Err(Error::InvalidCredential)
    ));
    assert_eq!(transport.calls.load(Ordering::SeqCst), 0);
    struct Anonymous;
    impl Transport for Anonymous {
        fn get(&self, _: &str) -> Result<HttpResponse, TransportError> {
            panic!("must not fallback")
        }
    }
    assert!(matches!(
        lookup(&Anonymous, ip(), "key"),
        Err(Error::Transport(TransportError::AuthenticationUnsupported))
    ));
}
#[test]
fn free_mode_is_explicit_and_never_uses_pro_or_default_transport() {
    struct Free;
    impl Transport for Free {
        fn get(&self, _: &str) -> Result<HttpResponse, TransportError> {
            panic!("free mode needs explicit rate-limited support")
        }
        fn get_ip_api_free(&self, url: &str) -> Result<HttpResponse, TransportError> {
            assert_eq!(url, "http://ip-api.com/json/203.0.113.42?fields=status,message,continent,continentCode,country,countryCode,region,regionName,city,district,zip,lat,lon,timezone,offset,isp,org,as,asname,mobile,proxy,hosting,query");
            Ok(HttpResponse {
                status: 200,
                body: br#"{"status":"success","query":"203.0.113.42","countryCode":"US"}"#.to_vec(),
            })
        }
    }
    let source = RemoteProvider::new(&Free, RemoteService::IpApiComFree);
    let result = (&source as &dyn Provider).lookup(ip()).unwrap();
    assert_eq!(result.location.country.unwrap().code.as_deref(), Some("US"));
    assert_eq!(result.source.provider, "ip-api.com-free");
}
#[test]
fn free_mode_refuses_transport_without_rate_limit_support() {
    struct Anonymous;
    impl Transport for Anonymous {
        fn get(&self, _: &str) -> Result<HttpResponse, TransportError> {
            panic!("must not fallback to unregulated HTTP")
        }
    }
    assert!(matches!(
        ip_insight_rs::online::ip_api_com::lookup_free(&Anonymous, ip()),
        Err(Error::Transport(TransportError::FreeModeUnsupported))
    ));
}
