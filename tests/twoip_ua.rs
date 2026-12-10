use std::net::IpAddr;

use ip_insight_rs::twoip_ua::{
    lookup, lookup_in, Error, HttpResponse, Language, Transport, TransportError, MAX_RESPONSE_BYTES,
};

struct Fake {
    status: u16,
    body: Vec<u8>,
}
impl Transport for Fake {
    fn get(&self, url: &str) -> Result<HttpResponse, TransportError> {
        assert_eq!(url, "https://api.2ip.ua/geo.json?ip=203.0.113.42");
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
    }
}

const SAMPLE: &str = r#"{"ip":"203.0.113.42","country_code":"FR","country":"France","country_rus":"\u0424\u0440\u0430\u043d\u0446\u0438\u044f","country_ua":"\u0424\u0440\u0430\u043d\u0446\u0456\u044f","region":"Example Region","region_rus":"\u0420\u0435\u0433\u0438\u043e\u043d","region_ua":"\u0420\u0435\u0433\u0456\u043e\u043d","city":"Example City","city_rus":"\u0413\u043e\u0440\u043e\u0434","city_ua":"\u041c\u0456\u0441\u0442\u043e","latitude":"48.859078","longitude":"2.293486"}"#;

#[test]
fn documented_decimal_strings_and_english_names_are_normalized() {
    let r = lookup(&response(200, SAMPLE), ip()).unwrap();
    let country = r.location.country.unwrap();
    assert_eq!(country.code.as_deref(), Some("FR"));
    assert_eq!(country.name.unwrap().language.as_deref(), Some("en"));
    assert_eq!(
        r.location.region.unwrap().name.unwrap().value,
        "Example Region"
    );
    assert_eq!(r.location.city.unwrap().value, "Example City");
    let coordinates = r.location.coordinates.unwrap();
    assert_eq!(coordinates.latitude, Some(48.859078));
    assert_eq!(coordinates.longitude, Some(2.293486));
    assert_eq!(coordinates.accuracy_radius_km, None);
    assert_eq!(r.location.time_zone, None);
    assert_eq!(r.network.asn, None);
    assert!(r.issues.is_empty());
}

#[test]
fn requested_language_uses_only_its_own_values_and_correct_tags() {
    let russian = lookup_in(&response(200, SAMPLE), ip(), Language::Russian).unwrap();
    let country = russian.location.country.unwrap().name.unwrap();
    assert_eq!(country.language.as_deref(), Some("ru"));
    assert_eq!(
        country.value,
        "\u{424}\u{440}\u{430}\u{43d}\u{446}\u{438}\u{44f}"
    );
    let ukrainian = lookup_in(&response(200, SAMPLE), ip(), Language::Ukrainian).unwrap();
    assert_eq!(
        ukrainian.location.city.unwrap().language.as_deref(),
        Some("uk")
    );
    let missing = lookup_in(
        &response(200, r#"{"ip":"203.0.113.42","city":"English city"}"#),
        ip(),
        Language::Russian,
    )
    .unwrap();
    assert_eq!(missing.location.city, None);
}

#[test]
fn malformed_optional_values_are_not_silently_trusted() {
    let r = lookup(&response(200, r#"{"ip":"203.0.113.42","country_code":"XX","latitude":"NaN","longitude":"181","city":42}"#), ip()).unwrap();
    assert_eq!(r.location.country, None);
    assert_eq!(r.location.coordinates, None);
    assert_eq!(r.location.city, None);
    assert_eq!(r.issues.len(), 4);
}

#[test]
fn rejected_http_or_provider_response_is_not_an_empty_success() {
    assert!(matches!(
        lookup(&response(429, "quota"), ip()),
        Err(Error::HttpStatus(429))
    ));
    assert!(matches!(
        lookup(&response(200, r#"{"error":"quota"}"#), ip()),
        Err(Error::Provider {
            status: 200,
            code: None
        })
    ));
    assert!(matches!(
        lookup(&response(200, "{"), ip()),
        Err(Error::MalformedResponse)
    ));
}

#[test]
fn wrong_ip_missing_ip_and_oversized_response_fail() {
    assert!(matches!(
        lookup(&response(200, r#"{"ip":"203.0.113.43"}"#), ip()),
        Err(Error::IpMismatch)
    ));
    assert!(matches!(
        lookup(&response(200, r#"{}"#), ip()),
        Err(Error::InvalidIp)
    ));
    let huge = Fake {
        status: 200,
        body: vec![b' '; MAX_RESPONSE_BYTES + 1],
    };
    assert!(matches!(lookup(&huge, ip()), Err(Error::ResponseTooLarge)));
}

#[test]
fn numeric_coordinates_are_accepted_if_valid() {
    let r = lookup(
        &response(
            200,
            r#"{"ip":"203.0.113.42","latitude":48.5,"longitude":2.5}"#,
        ),
        ip(),
    )
    .unwrap();
    assert_eq!(r.location.coordinates.unwrap().latitude, Some(48.5));
}
