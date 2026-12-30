#![cfg(feature = "country-is")]

use ip_insight_rs::online::country_is::{lookup, CountryIs};
use ip_insight_rs::provider::{LookupError, Provider};
use ip_insight_rs::transport::{
    Error, HttpResponse, Transport, TransportError, MAX_RESPONSE_BYTES,
};
use ip_insight_rs::{Classification, Country, FieldIssue, FieldIssueKind, Location, Network};
use std::cell::Cell;
use std::net::{IpAddr, Ipv4Addr};

const IPV4: IpAddr = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1));
const IPV4_URL: &str = "https://api.country.is/192.0.2.1";
const MINIMAL: &[u8] = br#"{"ip":"192.0.2.1","country":"US"}"#;

struct Fake {
    expected_url: &'static str,
    result: Result<HttpResponse, TransportError>,
    calls: Cell<usize>,
}

impl Fake {
    fn response(status: u16, body: &[u8]) -> Self {
        Self {
            expected_url: IPV4_URL,
            result: Ok(HttpResponse {
                status,
                body: body.to_vec(),
            }),
            calls: Cell::new(0),
        }
    }

    fn failure(error: TransportError) -> Self {
        Self {
            expected_url: IPV4_URL,
            result: Err(error),
            calls: Cell::new(0),
        }
    }
}

impl Transport for Fake {
    fn get(&self, url: &str) -> Result<HttpResponse, TransportError> {
        assert_eq!(url, self.expected_url);
        self.calls.set(self.calls.get() + 1);
        self.result.clone()
    }
}

#[test]
fn construction_is_lazy_and_one_ipv4_lookup_returns_only_country() {
    let fake = Fake::response(
        200,
        br#"{"ip":"192.0.2.1","country":"US","country_name":"Example","city":"Example","latitude":1,"longitude":2,"asn":64512,"vpn":false,"updated_at":"2020-01-01"}"#,
    );
    let transport: &dyn Transport = &fake;
    let provider = CountryIs::new(transport);
    let source: &dyn Provider = &provider;
    assert_eq!(fake.calls.get(), 0);

    let result = source.lookup(IPV4).unwrap();

    assert_eq!(fake.calls.get(), 1);
    assert_eq!(result.ip, IPV4);
    assert_eq!(result.source.provider, "country.is");
    assert_eq!(result.source.data_updated_at, None);
    assert_eq!(
        result.location,
        Location {
            country: Some(Country {
                code: Some("US".into()),
                name: None,
            }),
            ..Location::default()
        }
    );
    assert_eq!(result.network, Network::default());
    assert_eq!(result.classification, Classification::default());
    assert!(result.issues.is_empty());
}

#[test]
fn ipv6_uses_the_canonical_address_and_accepts_equivalent_echoes() {
    let fake = Fake {
        expected_url: "https://api.country.is/2001:db8::42",
        ..Fake::response(
            200,
            br#"{"ip":"2001:0DB8:0000:0000:0000:0000:0000:0042","country":"DE"}"#,
        )
    };
    let ip: IpAddr = "2001:db8::42".parse().unwrap();
    let transport: &dyn Transport = &fake;
    let result = lookup(transport, ip).unwrap();
    assert_eq!(fake.calls.get(), 1);
    assert_eq!(result.ip, ip);
    assert_eq!(result.location.country.unwrap().code.as_deref(), Some("DE"));
}

#[test]
fn omitted_null_and_empty_country_mean_unknown_without_an_issue() {
    for body in [
        br#"{"ip":"192.0.2.1"}"#.as_slice(),
        br#"{"ip":"192.0.2.1","country":null}"#,
        br#"{"ip":"192.0.2.1","country":""}"#,
    ] {
        let result = lookup(&Fake::response(200, body), IPV4).unwrap();
        assert_eq!(result.location.country, None);
        assert!(result.issues.is_empty());
    }
}

#[test]
fn invalid_country_code_and_wrong_type_are_omitted_and_reported() {
    for body in [
        br#"{"ip":"192.0.2.1","country":"XX"}"#.as_slice(),
        br#"{"ip":"192.0.2.1","country":"us"}"#,
        br#"{"ip":"192.0.2.1","country":" US "}"#,
        br#"{"ip":"192.0.2.1","country":42}"#,
        br#"{"ip":"192.0.2.1","country":{"raw":"private-body-marker"}}"#,
    ] {
        let result = lookup(&Fake::response(200, body), IPV4).unwrap();
        assert_eq!(result.location.country, None);
        assert_eq!(
            result.issues,
            vec![FieldIssue {
                field: "location.country.code".into(),
                kind: FieldIssueKind::InvalidValue,
            }]
        );
    }
}

#[test]
fn another_address_or_an_unverifiable_echo_cannot_produce_an_observation() {
    let other = Fake::response(200, br#"{"ip":"192.0.2.2","country":"US"}"#);
    assert_eq!(lookup(&other, IPV4).unwrap_err(), Error::IpMismatch);

    for body in [
        br#"{"country":"US"}"#.as_slice(),
        br#"{"ip":null,"country":"US"}"#,
        br#"{"ip":42,"country":"US"}"#,
        br#"{"ip":"bad-address","country":"US"}"#,
    ] {
        assert_eq!(
            lookup(&Fake::response(200, body), IPV4).unwrap_err(),
            Error::InvalidIp
        );
    }
}

#[test]
fn malformed_non_object_and_ambiguous_responses_cannot_supply_a_country() {
    for body in [
        br#"{"ip":"192.0.2.1","country":"private-body-marker""#.as_slice(),
        br#"[{"ip":"192.0.2.1","country":"US"}]"#,
        br#"{"ip":"192.0.2.2","ip":"192.0.2.1","country":"US"}"#,
        br#"{"ip":"192.0.2.1","country":"DE","country":"US"}"#,
    ] {
        let error = lookup(&Fake::response(200, body), IPV4).unwrap_err();
        assert_eq!(error, Error::MalformedResponse);
        assert!(!format!("{error} {error:?}").contains("private-body-marker"));
    }
}

#[test]
fn http_errors_ignore_body_and_never_retry() {
    for (status, expected, provider_error) in [
        (404, Error::NotFound, LookupError::NotFound),
        (
            429,
            Error::HttpStatus(429),
            LookupError::Remote(Error::HttpStatus(429)),
        ),
        (
            503,
            Error::HttpStatus(503),
            LookupError::Remote(Error::HttpStatus(503)),
        ),
        (
            302,
            Error::HttpStatus(302),
            LookupError::Remote(Error::HttpStatus(302)),
        ),
    ] {
        let fake = Fake::response(
            status,
            br#"{"ip":"192.0.2.1","country":"US","error":"private-body-marker"}"#,
        );
        let error = lookup(&fake, IPV4).unwrap_err();
        assert_eq!(error, expected);
        assert!(!format!("{error} {error:?}").contains("private-body-marker"));
        assert_eq!(fake.calls.get(), 1);

        let error = CountryIs::new(&fake).lookup(IPV4).unwrap_err();
        assert_eq!(error, provider_error);
        assert!(!format!("{error} {error:?}").contains("private-body-marker"));
        assert_eq!(fake.calls.get(), 2);
    }
}

#[test]
fn response_limit_applies_to_custom_transport_at_success_and_error_statuses() {
    let mut body = MINIMAL.to_vec();
    body.resize(MAX_RESPONSE_BYTES, b' ');
    assert!(lookup(&Fake::response(200, &body), IPV4).is_ok());

    body.push(b' ');
    for status in [200, 404, 429] {
        assert_eq!(
            lookup(&Fake::response(status, &body), IPV4).unwrap_err(),
            Error::ResponseTooLarge
        );
    }
}

#[test]
fn timeout_and_transport_body_limit_are_returned_without_retry() {
    for (failure, expected) in [
        (
            TransportError::TimedOut,
            Error::Transport(TransportError::TimedOut),
        ),
        (TransportError::ResponseTooLarge, Error::ResponseTooLarge),
    ] {
        let fake = Fake::failure(failure);
        let source = CountryIs::new(&fake);
        assert_eq!(
            source.lookup(IPV4).unwrap_err(),
            LookupError::Remote(expected)
        );
        assert_eq!(fake.calls.get(), 1);
    }
}
