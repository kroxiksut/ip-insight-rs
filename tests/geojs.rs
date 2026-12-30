#![cfg(feature = "geojs")]

use ip_insight_rs::online::geojs::{lookup, GeoJs};
use ip_insight_rs::provider::{LookupError, Provider};
use ip_insight_rs::transport::{
    Error, HttpResponse, Transport, TransportError, MAX_RESPONSE_BYTES,
};
use ip_insight_rs::{
    Classification, Country, FieldIssue, FieldIssueKind, LocalizedText, Location, Network,
};
use std::cell::Cell;
use std::net::{IpAddr, Ipv4Addr};

const IP: IpAddr = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1));
const URL: &str = "https://get.geojs.io/v1/ip/country/192.0.2.1.json";

struct Fixture {
    url: &'static str,
    response: Result<HttpResponse, TransportError>,
    calls: Cell<usize>,
}

impl Fixture {
    fn new(url: &'static str, response: Result<HttpResponse, TransportError>) -> Self {
        Self {
            url,
            response,
            calls: Cell::new(0),
        }
    }

    fn reply(status: u16, body: &[u8]) -> Self {
        Self::new(
            URL,
            Ok(HttpResponse {
                status,
                body: body.to_vec(),
            }),
        )
    }
}

impl Transport for Fixture {
    fn get(&self, url: &str) -> Result<HttpResponse, TransportError> {
        assert_eq!(url, self.url);
        assert_eq!(self.calls.replace(1), 0);
        self.response.clone()
    }
}

#[test]
fn explicit_provider_sends_one_keyless_request_only_on_lookup() {
    let fixture = Fixture::reply(
        200,
        br#"{"ip":"192.0.2.1","country":"GB","country_3":"GBR","name":"United Kingdom","asn":64512}"#,
    );
    let transport: &dyn Transport = &fixture;
    let provider = GeoJs::new(transport);
    let source: &dyn Provider = &provider;
    assert_eq!(fixture.calls.get(), 0);

    let result = source.lookup(IP).unwrap();
    assert_eq!(fixture.calls.get(), 1);
    assert_eq!(result.ip, IP);
    assert_eq!(result.source.provider, "geojs.io");
    assert_eq!(result.source.data_updated_at, None);
    assert_eq!(
        result.location,
        Location {
            country: Some(Country {
                code: Some("GB".into()),
                name: Some(LocalizedText {
                    value: "United Kingdom".into(),
                    language: Some("en".into()),
                }),
            }),
            ..Location::default()
        }
    );
    assert_eq!(result.network, Network::default());
    assert_eq!(result.classification, Classification::default());
    assert!(result.issues.is_empty());
}

#[test]
fn ipv6_lookup_accepts_equivalent_spelling_of_the_requested_address() {
    let fixture = Fixture::new(
        "https://get.geojs.io/v1/ip/country/2001:db8::1.json",
        Ok(HttpResponse {
            status: 200,
            body: br#"{"ip":"2001:0DB8:0000:0000:0000:0000:0000:0001","country":"DE"}"#.to_vec(),
        }),
    );
    let ip = "2001:db8::1".parse().unwrap();
    let result = lookup(&fixture as &dyn Transport, ip).unwrap();
    assert_eq!(fixture.calls.get(), 1);
    assert_eq!(result.ip, ip);
    assert_eq!(
        result.location.country.and_then(|country| country.code),
        Some("DE".into())
    );
}

#[test]
fn absent_country_values_stay_unknown_without_issues() {
    for body in [
        br#"{"ip":"192.0.2.1","country_3":"GBR"}"#.as_slice(),
        br#"{"ip":"192.0.2.1","country":null,"name":null}"#,
        br#"{"ip":"192.0.2.1","country":"","name":""}"#,
    ] {
        let result = lookup(&Fixture::reply(200, body), IP).unwrap();
        assert_eq!(result.location, Location::default());
        assert!(result.issues.is_empty());
    }
}

#[test]
fn invalid_country_code_and_name_are_reported_independently() {
    let code_issue = FieldIssue {
        field: "location.country.code".into(),
        kind: FieldIssueKind::InvalidValue,
    };
    for body in [
        br#"{"ip":"192.0.2.1","country":"XX","country_3":"GBR"}"#.as_slice(),
        br#"{"ip":"192.0.2.1","country":7}"#,
    ] {
        let result = lookup(&Fixture::reply(200, body), IP).unwrap();
        assert_eq!(result.location.country, None);
        assert_eq!(result.issues.as_slice(), std::slice::from_ref(&code_issue));
    }

    for body in [
        br#"{"ip":"192.0.2.1","country":"GB","name":{"secret":"raw-response-marker"}}"#.as_slice(),
        br#"{"ip":"192.0.2.1","country":"GB","name":" "}"#,
        br#"{"ip":"192.0.2.1","country":"GB","name":"United\nKingdom"}"#,
    ] {
        let result = lookup(&Fixture::reply(200, body), IP).unwrap();
        assert_eq!(
            result.location.country,
            Some(Country {
                code: Some("GB".into()),
                name: None,
            })
        );
        assert_eq!(
            result.issues,
            [FieldIssue {
                field: "location.country.name".into(),
                kind: FieldIssueKind::InvalidValue,
            }]
        );
        assert!(!format!("{:?}", result.issues).contains("raw-response-marker"));
    }

    let body = br#"{"ip":"192.0.2.1","country":"GBR","name":"United Kingdom"}"#;
    let result = lookup(&Fixture::reply(200, body), IP).unwrap();
    assert_eq!(
        result.location.country,
        Some(Country {
            code: None,
            name: Some(LocalizedText {
                value: "United Kingdom".into(),
                language: Some("en".into()),
            }),
        })
    );
    assert_eq!(result.issues, [code_issue]);
}

#[test]
fn successful_lookup_requires_a_matching_ip_in_a_unique_key_json_object() {
    let cases: &[(&[u8], Error)] = &[
        (br#"{"ip":"192.0.2.2","country":"GB"}"#, Error::IpMismatch),
        (br#"{"country":"GB"}"#, Error::InvalidIp),
        (br#"{"ip":"not-an-ip"}"#, Error::InvalidIp),
        (br#"{"ip":192}"#, Error::InvalidIp),
        (br#"[{"ip":"192.0.2.1"}]"#, Error::MalformedResponse),
        (br#"{"ip":"192.0.2.1""#, Error::MalformedResponse),
        (
            br#"{"ip":"192.0.2.1","country":"GB","country":"DE"}"#,
            Error::MalformedResponse,
        ),
        (
            br#"{"ip":"192.0.2.1","extra":{"id":1,"id":2}}"#,
            Error::MalformedResponse,
        ),
    ];
    for (body, error) in cases {
        assert_eq!(lookup(&Fixture::reply(200, body), IP).as_ref(), Err(error));
    }
}

#[test]
fn errors_are_redacted_and_no_second_request_follows_a_failure() {
    let body = b"raw-response-marker";
    for status in [302, 404, 429, 503] {
        let fixture = Fixture::reply(status, body);
        let source = GeoJs::new(&fixture);
        let error = source.lookup(IP).unwrap_err();
        assert_eq!(error, LookupError::Remote(Error::HttpStatus(status)));
        assert!(!format!("{error} {error:?}").contains("raw-response-marker"));
        assert_eq!(fixture.calls.get(), 1);
    }
    let fixture = Fixture::reply(200, body);
    let error = lookup(&fixture, IP).unwrap_err();
    assert_eq!(error, Error::MalformedResponse);
    assert!(!format!("{error} {error:?}").contains("raw-response-marker"));

    let fixture = Fixture::new(URL, Err(TransportError::TimedOut));
    assert_eq!(
        lookup(&fixture, IP),
        Err(Error::Transport(TransportError::TimedOut))
    );
    assert_eq!(fixture.calls.get(), 1);
}

#[test]
fn response_limit_is_enforced_for_transport_and_custom_bodies() {
    let mut body = br#"{"ip":"192.0.2.1","country":"GB"}"#.to_vec();
    body.resize(MAX_RESPONSE_BYTES, b' ');
    assert!(lookup(&Fixture::reply(200, &body), IP).is_ok());

    body.push(b' ');
    for status in [200, 429] {
        assert_eq!(
            lookup(&Fixture::reply(status, &body), IP),
            Err(Error::ResponseTooLarge)
        );
    }
    assert_eq!(
        lookup(
            &Fixture::new(URL, Err(TransportError::ResponseTooLarge)),
            IP
        ),
        Err(Error::ResponseTooLarge)
    );
}
