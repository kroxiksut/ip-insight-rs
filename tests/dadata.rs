#![cfg(feature = "dadata")]
use ip_insight_rs::dadata::{
    lookup, lookup_in, Error, HttpResponse, Language, Transport, TransportError, MAX_RESPONSE_BYTES,
};
use ip_insight_rs::provider::{LookupError, Provider, RemoteProvider, RemoteService};
use ip_insight_rs::RegionCodeScheme;
use std::net::IpAddr;
use std::sync::atomic::{AtomicUsize, Ordering};

struct Fake {
    status: u16,
    body: Vec<u8>,
    calls: AtomicUsize,
}
impl Transport for Fake {
    fn get(&self, _: &str) -> Result<HttpResponse, TransportError> {
        panic!("must not send anonymous request")
    }
    fn get_with_token(&self, url: &str, key: &str) -> Result<HttpResponse, TransportError> {
        assert_eq!(url, "https://suggestions.dadata.ru/suggestions/api/4_1/rs/iplocate/address?ip=203.0.113.42&language=ru");
        assert_eq!(key, "fake-key");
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
fn result_without_echoed_ip_maps_documented_address_fields() {
    let response = r#"{"location":{"value":"г Пример","data":{"postal_code":"00123","country":"Россия","country_iso_code":"RU","region_iso_code":"RU-KDA","region":"Примерский","city":"Пример","geo_lat":"45.1","geo_lon":"38.9"}}}"#;
    let transport = fake(200, response);
    let provider = RemoteProvider::new(
        &transport,
        RemoteService::DaData {
            key: "fake-key",
            language: Language::Russian,
        },
    );
    let result = (&provider as &dyn Provider).lookup(ip()).unwrap();
    assert_eq!(result.ip, ip());
    assert_eq!(result.source.provider, "dadata.ru");
    let country = result.location.country.unwrap();
    assert_eq!(country.code.as_deref(), Some("RU"));
    assert_eq!(country.name.unwrap().language.as_deref(), Some("ru"));
    let region = result.location.region.unwrap();
    assert_eq!(region.code.as_deref(), Some("RU-KDA"));
    assert_eq!(region.code_scheme, Some(RegionCodeScheme::Iso3166_2));
    assert_eq!(result.location.postal_code.as_deref(), Some("00123"));
    assert_eq!(result.location.coordinates.unwrap().latitude, Some(45.1));
    assert_eq!(result.network.asn, None);
    assert_eq!(result.classification.vpn, None);
    assert!(result.issues.is_empty());
}

#[test]
fn missing_location_is_not_empty_success_and_maps_to_common_not_found() {
    let transport = fake(200, r#"{"location":null}"#);
    assert!(matches!(
        lookup(&transport, ip(), "fake-key"),
        Err(Error::NotFound)
    ));
    let provider = RemoteProvider::new(
        &transport,
        RemoteService::DaData {
            key: "fake-key",
            language: Language::Russian,
        },
    );
    assert!(matches!(provider.lookup(ip()), Err(LookupError::NotFound)));
    assert!(matches!(
        lookup(&fake(200, "{}"), ip(), "fake-key"),
        Err(Error::MalformedResponse)
    ));
    assert!(matches!(
        lookup(
            &fake(200, r#"{"location":{"data":null}}"#),
            ip(),
            "fake-key"
        ),
        Err(Error::MalformedResponse)
    ));
}

#[test]
fn hostile_or_unexpected_responses_do_not_become_success() {
    assert!(matches!(
        lookup(&fake(403, "secret error"), ip(), "fake-key"),
        Err(Error::HttpStatus(403))
    ));
    assert!(matches!(
        lookup(&fake(200, "{"), ip(), "fake-key"),
        Err(Error::MalformedResponse)
    ));
    assert!(matches!(
        lookup(
            &fake(200, r#"{"ip":"203.0.113.43","location":{"data":{}}}"#),
            ip(),
            "fake-key"
        ),
        Err(Error::IpMismatch)
    ));
    let large = Fake {
        status: 200,
        body: vec![0; MAX_RESPONSE_BYTES + 1],
        calls: AtomicUsize::new(0),
    };
    assert!(matches!(
        lookup(&large, ip(), "fake-key"),
        Err(Error::ResponseTooLarge)
    ));
}

#[test]
fn invalid_optional_fields_are_omitted_but_good_fields_survive() {
    let body = r#"{"location":{"data":{"country":"Russia","country_iso_code":"XX","region_iso_code":"bad","city":"Example","geo_lat":"91","geo_lon":"38.9"}}}"#;
    let result = lookup(&fake(200, body), ip(), "fake-key").unwrap();
    assert_eq!(result.location.country.unwrap().code, None);
    assert_eq!(result.location.coordinates.unwrap().longitude, Some(38.9));
    assert_eq!(result.issues.len(), 3);
}

#[test]
fn invalid_keys_are_rejected_without_transport_and_no_anonymous_fallback() {
    let transport = fake(200, "{}");
    assert!(matches!(
        lookup(&transport, ip(), "bad\nkey"),
        Err(Error::InvalidCredential)
    ));
    assert_eq!(transport.calls.load(Ordering::SeqCst), 0);
    struct Anonymous;
    impl Transport for Anonymous {
        fn get(&self, _: &str) -> Result<HttpResponse, TransportError> {
            panic!("anonymous fallback")
        }
    }
    assert!(matches!(
        lookup(&Anonymous, ip(), "valid-key"),
        Err(Error::Transport(TransportError::AuthenticationUnsupported))
    ));
}

#[test]
fn ipv6_and_english_language_are_passed_explicitly() {
    struct V6;
    impl Transport for V6 {
        fn get(&self, _: &str) -> Result<HttpResponse, TransportError> {
            panic!("anonymous fallback")
        }
        fn get_with_token(&self, url: &str, _: &str) -> Result<HttpResponse, TransportError> {
            assert_eq!(url, "https://suggestions.dadata.ru/suggestions/api/4_1/rs/iplocate/address?ip=2001:db8::1&language=en");
            Ok(HttpResponse {
                status: 200,
                body: br#"{"location":{"data":{"city":"Example"}}}"#.to_vec(),
            })
        }
    }
    let result = lookup_in(
        &V6,
        "2001:db8::1".parse().unwrap(),
        "key",
        Language::English,
    )
    .unwrap();
    assert_eq!(
        result.location.city.unwrap().language.as_deref(),
        Some("en")
    );
}
