use ip_insight_rs::provider::{LookupError, Provider, RemoteProvider, RemoteService};
use ip_insight_rs::transport::{HttpResponse, Transport, TransportError};
use std::net::IpAddr;

struct Fake;
impl Transport for Fake {
    fn get(&self, url: &str) -> Result<HttpResponse, TransportError> {
        assert_eq!(url, "https://api.ip2location.io/?ip=203.0.113.1");
        Ok(HttpResponse {
            status: 200,
            body: br#"{"ip":"203.0.113.1","country_code":"US"}"#.to_vec(),
        })
    }
}
#[test]
fn online_adapter_can_be_used_behind_one_provider_interface() {
    let source = RemoteProvider::new(&Fake, RemoteService::Ip2Location);
    let provider: &dyn Provider = &source;
    let ip: IpAddr = "203.0.113.1".parse().unwrap();
    let value = provider.lookup(ip).unwrap();
    assert_eq!(value.location.country.unwrap().code.as_deref(), Some("US"));
}
#[test]
fn online_errors_are_not_confused_with_local_file_errors() {
    struct Fails;
    impl Transport for Fails {
        fn get(&self, _: &str) -> Result<HttpResponse, TransportError> {
            Err(TransportError::TimedOut)
        }
    }
    let source = RemoteProvider::new(&Fails, RemoteService::Ip2Location);
    assert!(matches!(
        source.lookup("203.0.113.1".parse().unwrap()),
        Err(LookupError::Remote(_))
    ));
}
#[cfg(feature = "dbip-city")]
#[test]
fn invalid_local_database_is_an_error_not_an_empty_success() {
    use ip_insight_rs::offline::DbIpCity;
    assert!(matches!(
        DbIpCity::from_bytes(vec![1, 2, 3]),
        Err(LookupError::InvalidDatabase)
    ));
}
#[cfg(feature = "dbip-city")]
#[test]
fn local_fixture_and_remote_provider_share_contract_and_absent_ip_is_explicit() {
    use ip_insight_rs::offline::DbIpCity;
    let source =
        DbIpCity::from_bytes(include_bytes!("fixtures/dbip_synthetic.mmdb").to_vec()).unwrap();
    let provider: &dyn Provider = &source;
    let result = provider.lookup("8.8.8.8".parse().unwrap()).unwrap();
    assert_eq!(result.source.provider, "db-ip-city-lite");
    assert_eq!(result.location.country.unwrap().code.as_deref(), Some("US"));
    let city = result.location.city.unwrap();
    assert_eq!(city.value, "Synthetic City");
    assert_eq!(city.language.as_deref(), Some("en"));
    assert_eq!(result.location.coordinates.unwrap().latitude, Some(1.25));
    assert_eq!(result.network.asn, None);
    assert_eq!(result.classification.vpn, None);
    assert!(matches!(
        provider.lookup("1.1.1.1".parse().unwrap()),
        Err(LookupError::NotFound)
    ));
}
#[cfg(feature = "ipinfo-lite-mmdb")]
#[test]
fn ipinfo_snapshot_uses_its_own_schema_through_the_common_interface() {
    use ip_insight_rs::offline::IpinfoLite;
    let source =
        IpinfoLite::from_bytes(include_bytes!("fixtures/ipinfo_synthetic.mmdb").to_vec()).unwrap();
    let provider: &dyn Provider = &source;
    let result = provider.lookup("8.8.8.8".parse().unwrap()).unwrap();
    assert_eq!(result.source.provider, "ipinfo-lite-mmdb");
    assert_eq!(result.location.country.unwrap().code.as_deref(), Some("US"));
    assert_eq!(result.network.asn, Some(64501));
    assert_eq!(result.network.as_name.as_deref(), Some("Synthetic AS"));
    assert!(matches!(
        provider.lookup("1.1.1.1".parse().unwrap()),
        Err(LookupError::NotFound)
    ));
}
#[cfg(all(feature = "dbip-city", feature = "ipinfo-lite-mmdb"))]
#[test]
fn adapters_reject_each_others_database_schema() {
    use ip_insight_rs::offline::{DbIpCity, IpinfoLite};
    assert!(matches!(
        DbIpCity::from_bytes(include_bytes!("fixtures/ipinfo_synthetic.mmdb").to_vec()),
        Err(LookupError::WrongDatabaseType)
    ));
    assert!(matches!(
        IpinfoLite::from_bytes(include_bytes!("fixtures/dbip_synthetic.mmdb").to_vec()),
        Err(LookupError::WrongDatabaseType)
    ));
}

#[test]
fn existing_remote_service_exhaustive_match_still_compiles() {
    fn classify(service: RemoteService<'_>) -> &'static str {
        match service {
            RemoteService::Ip2Location => "ip2location",
            RemoteService::IpinfoLite { .. } => "ipinfo",
            RemoteService::TwoIpUa { .. } => "twoip-ua",
            #[cfg(feature = "dadata")]
            RemoteService::DaData { .. } => "dadata",
            #[cfg(feature = "ipgeolocation-io")]
            RemoteService::IpGeolocationIo { .. } => "ipgeolocation",
            #[cfg(feature = "twoip-io")]
            RemoteService::TwoIpIo { .. } => "twoip-io",
            #[cfg(feature = "ipwhois-io")]
            RemoteService::IpWhoisIo => "ipwhois",
            #[cfg(feature = "ip-api-com")]
            RemoteService::IpApiComFree => "ip-api-free",
            #[cfg(feature = "ip-api-com")]
            RemoteService::IpApiCom { .. } => "ip-api",
            #[cfg(feature = "ipapi-co")]
            RemoteService::IpApiCo { .. } => "ipapi",
        }
    }

    assert_eq!(classify(RemoteService::Ip2Location), "ip2location");
}
