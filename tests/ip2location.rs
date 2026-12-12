use std::net::IpAddr;

use ip_insight_rs::ip2location::{
    lookup, Error, HttpResponse, Transport, TransportError, MAX_RESPONSE_BYTES,
};

struct Fake {
    status: u16,
    body: Vec<u8>,
}
impl Transport for Fake {
    fn get(&self, url: &str) -> Result<HttpResponse, TransportError> {
        assert_eq!(url, "https://api.ip2location.io/?ip=203.0.113.42");
        Ok(HttpResponse {
            status: self.status,
            body: self.body.clone(),
        })
    }
}
fn ip() -> IpAddr {
    "203.0.113.42".parse().unwrap()
}
fn reply(body: &str) -> Fake {
    Fake {
        status: 200,
        body: body.as_bytes().to_vec(),
    }
}

#[test]
fn free_response_maps_offset_and_does_not_invent_vpn() {
    let body = r#"{"ip":"203.0.113.42","country_code":"US","country_name":"United States","region_name":"Example","city_name":"Example City","latitude":37.5,"longitude":-122.2,"zip_code":"00123","time_zone":"-07:30","asn":"15169","as":"Example AS","is_proxy":false}"#;
    let r = lookup(&reply(body), ip()).unwrap();
    assert_eq!(r.ip, ip());
    assert_eq!(r.location.country.unwrap().code.as_deref(), Some("US"));
    assert_eq!(r.location.postal_code.as_deref(), Some("00123"));
    let tz = r.location.time_zone.unwrap();
    assert_eq!(tz.utc_offset_seconds, Some(-27000));
    assert_eq!(tz.iana, None);
    assert_eq!(r.network.asn, Some(15169));
    assert_eq!(r.classification.proxy, Some(false));
    assert_eq!(r.classification.vpn, None);
    assert!(r.issues.is_empty());
}

#[test]
fn invalid_optional_fields_are_omitted_and_reported() {
    let r = lookup(&reply(r#"{"ip":"203.0.113.42","latitude":91,"longitude":"nope","time_zone":"+25:99","asn":"-1","is_proxy":"maybe","country_code":"XX"}"#), ip()).unwrap();
    assert_eq!(r.location.coordinates, None);
    assert_eq!(r.location.time_zone, None);
    assert_eq!(r.network.asn, None);
    assert_eq!(r.classification.proxy, None);
    assert_eq!(r.location.country, None);
    assert_eq!(r.issues.len(), 6);
}

#[test]
fn other_addresses_and_missing_ip_are_not_accepted() {
    assert!(matches!(
        lookup(&reply(r#"{"ip":"203.0.113.43"}"#), ip()),
        Err(Error::IpMismatch)
    ));
    assert!(matches!(
        lookup(&reply(r#"{"country_code":"US"}"#), ip()),
        Err(Error::InvalidIp)
    ));
}

#[test]
fn oversized_and_malformed_responses_are_rejected() {
    let huge = Fake {
        status: 200,
        body: vec![b' '; MAX_RESPONSE_BYTES + 1],
    };
    assert!(matches!(lookup(&huge, ip()), Err(Error::ResponseTooLarge)));
    assert!(matches!(
        lookup(&reply("{"), ip()),
        Err(Error::MalformedResponse)
    ));
}

#[test]
fn provider_errors_and_http_errors_are_not_successful_results() {
    let provider_error = Fake {
        status: 429,
        body: br#"{"error":{"error_code":10007,"error_message":"quota exceeded"}}"#.to_vec(),
    };
    assert!(matches!(
        lookup(&provider_error, ip()),
        Err(Error::Provider {
            status: 429,
            code: Some(10007)
        })
    ));
    assert!(matches!(
        lookup(
            &Fake {
                status: 503,
                body: vec![]
            },
            ip()
        ),
        Err(Error::HttpStatus(503))
    ));
    assert!(matches!(
        lookup(&reply(r#"{"error":{"error_code":10001}}"#), ip()),
        Err(Error::Provider {
            status: 200,
            code: Some(10001)
        })
    ));
}

#[test]
fn timeout_is_distinct_from_other_transport_failures() {
    struct Timeout;
    impl Transport for Timeout {
        fn get(&self, _: &str) -> Result<HttpResponse, TransportError> {
            Err(TransportError::TimedOut)
        }
    }
    assert!(matches!(
        lookup(&Timeout, ip()),
        Err(Error::Transport(TransportError::TimedOut))
    ));
}

#[test]
fn duplicate_provider_fields_are_not_treated_as_unambiguous() {
    // Repeated fields are ambiguous, even if the last value looks valid.
    let duplicate_country =
        reply(r#"{"ip":"203.0.113.42","country_code":"US","country_code":"RU"}"#);
    assert!(matches!(
        lookup(&duplicate_country, ip()),
        Err(Error::MalformedResponse)
    ));

    let duplicate_ip = reply(r#"{"ip":"203.0.113.43","ip":"203.0.113.42"}"#);
    assert!(matches!(
        lookup(&duplicate_ip, ip()),
        Err(Error::MalformedResponse)
    ));

    let duplicate_nested = reply(r#"{"ip":"203.0.113.42","unused":{"x":1,"x":2}}"#);
    assert!(matches!(
        lookup(&duplicate_nested, ip()),
        Err(Error::MalformedResponse)
    ));
}

#[test]
fn json_depth_remains_bounded_and_keys_are_scoped_per_object() {
    // The same key in different objects is not a duplicate.
    let siblings = reply(r#"{"ip":"203.0.113.42","unused":[{"x":1},{"x":2}]}"#);
    assert!(lookup(&siblings, ip()).is_ok());

    // serde_json's recursion limit must still reject deeply nested input.
    let deep = format!(
        "{{\"ip\":\"203.0.113.42\",\"unused\":{}0{}}}",
        "[".repeat(150),
        "]".repeat(150)
    );
    assert!(matches!(
        lookup(&reply(&deep), ip()),
        Err(Error::MalformedResponse)
    ));
}

#[test]
fn non_success_status_survives_ambiguous_or_malformed_json() {
    for body in [r#"{"x":1,"x":2}"#, "{"] {
        let response = Fake {
            status: 503,
            body: body.as_bytes().to_vec(),
        };
        assert!(matches!(
            lookup(&response, ip()),
            Err(Error::HttpStatus(503))
        ));
    }
}

#[test]
fn http_response_debug_does_not_expose_provider_body() {
    let response = HttpResponse {
        status: 200,
        body: br#"{"api_key":"synthetic-secret","ip":"203.0.113.42"}"#.to_vec(),
    };
    let output = format!("{response:?}");
    assert!(!output.contains("synthetic-secret"));
    assert!(!output.contains("203.0.113.42"));
    assert!(!output.contains("115, 121, 110, 116"));
    assert!(output.contains("200"));
}
