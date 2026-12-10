use std::net::IpAddr;
use std::time::{Duration, UNIX_EPOCH};

use ip_insight_rs::{
    Classification, Coordinates, Country, IpInsight, LocalizedText, Location, Network, Source,
    TimeZone,
};
use serde_json::Value;

fn text(value: &Value) -> LocalizedText {
    LocalizedText {
        value: value.as_str().unwrap().to_owned(),
        language: None,
    }
}

// Illustrative mappings of documented examples, not provider implementations.
#[test]
fn two_ip_string_coordinates_and_hosting_fit_without_guessing_other_flags() {
    let input: Value = serde_json::from_str(r#"{"ip":"9.9.9.9","city":"Zürich","lat":"47.37688660","lon":"8.54169400","country":"Switzerland","code":"CH","timezone":"Europe/Zurich","asn":{"id":"19281","name":"QUAD9-AS-1","hosting":false}}"#).unwrap();
    let result = IpInsight {
        ip: input["ip"].as_str().unwrap().parse::<IpAddr>().unwrap(),
        source: Source {
            provider: "2ip.io".into(),
            retrieved_at: UNIX_EPOCH + Duration::from_secs(1),
            data_updated_at: None,
        },
        location: Location {
            country: Some(Country {
                code: Some(input["code"].as_str().unwrap().into()),
                name: Some(text(&input["country"])),
            }),
            city: Some(text(&input["city"])),
            coordinates: Some(Coordinates {
                latitude: Some(input["lat"].as_str().unwrap().parse().unwrap()),
                longitude: Some(input["lon"].as_str().unwrap().parse().unwrap()),
                accuracy_radius_km: None,
            }),
            time_zone: Some(TimeZone {
                iana: Some(input["timezone"].as_str().unwrap().into()),
                ..Default::default()
            }),
            ..Default::default()
        },
        network: Network {
            asn: Some(input["asn"]["id"].as_str().unwrap().parse().unwrap()),
            as_name: Some(input["asn"]["name"].as_str().unwrap().into()),
            ..Default::default()
        },
        classification: Classification {
            hosting: input["asn"]["hosting"].as_bool(),
            ..Default::default()
        },
        issues: vec![],
    };
    assert_eq!(result.network.asn, Some(19281));
    assert_eq!(result.classification.hosting, Some(false));
    assert_eq!(result.classification.vpn, None);
    assert_eq!(result.location.time_zone.unwrap().utc_offset_seconds, None);
    assert_eq!(
        result.location.coordinates.unwrap().accuracy_radius_km,
        None
    );
}

#[test]
fn ipinfo_lite_country_and_as_fields_do_not_invent_city_or_timezone() {
    let input: Value = serde_json::from_str(r#"{"ip":"8.8.8.8","asn":"AS15169","as_name":"Google LLC","as_domain":"google.com","country_code":"US","country":"United States","continent_code":"NA","continent":"North America"}"#).unwrap();
    let result = IpInsight {
        ip: input["ip"].as_str().unwrap().parse().unwrap(),
        source: Source {
            provider: "ipinfo-lite".into(),
            retrieved_at: UNIX_EPOCH + Duration::from_secs(1),
            data_updated_at: None,
        },
        location: Location {
            continent: Some(ip_insight_rs::Continent {
                code: Some(input["continent_code"].as_str().unwrap().into()),
                name: Some(text(&input["continent"])),
            }),
            country: Some(Country {
                code: Some(input["country_code"].as_str().unwrap().into()),
                name: Some(text(&input["country"])),
            }),
            ..Default::default()
        },
        network: Network {
            asn: Some(
                input["asn"]
                    .as_str()
                    .unwrap()
                    .strip_prefix("AS")
                    .unwrap()
                    .parse()
                    .unwrap(),
            ),
            as_name: Some(input["as_name"].as_str().unwrap().into()),
            as_domain: Some(input["as_domain"].as_str().unwrap().into()),
            ..Default::default()
        },
        classification: Classification::default(),
        issues: vec![],
    };
    assert_eq!(result.network.asn, Some(15169));
    assert_eq!(result.network.as_domain.as_deref(), Some("google.com"));
    assert_eq!(result.location.city, None);
    assert_eq!(result.location.time_zone, None);
    assert_eq!(result.classification.proxy, None);
}
