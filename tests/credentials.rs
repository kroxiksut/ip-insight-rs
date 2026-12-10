use ip_insight_rs::credentials::ProviderCredentials;
use ip_insight_rs::provider::RemoteService;
#[test]
fn application_can_supply_a_separate_key_for_each_provider() {
    let keys = ProviderCredentials {
        dadata_key: Some("sixth".into()),
        ipgeolocation_io_key: Some("fifth".into()),
        ipinfo_lite_token: Some("first".into()),
        twoip_io_token: Some("second".into()),
        ipapi_co_key: Some("third".into()),
        ip_api_com_key: Some("fourth".into()),
    };
    let first = RemoteService::IpinfoLite {
        token: keys.ipinfo_lite_token.as_deref().unwrap(),
    };
    assert!(matches!(
        first,
        RemoteService::IpinfoLite { token: "first" }
    ));
    assert_eq!(keys.dadata_key.as_deref(), Some("sixth"));
    assert_eq!(keys.ipgeolocation_io_key.as_deref(), Some("fifth"));
    assert_eq!(keys.twoip_io_token.as_deref(), Some("second"));
    assert_eq!(keys.ipapi_co_key.as_deref(), Some("third"));
    assert_eq!(keys.ip_api_com_key.as_deref(), Some("fourth"));
}
#[test]
fn explicit_environment_loading_reads_provider_variables() {
    const CHILD: &str = "IP_INSIGHT_TEST_ENV_CHILD";
    if std::env::var_os(CHILD).is_some() {
        let keys = ProviderCredentials::from_env().unwrap();
        assert_eq!(keys.dadata_key.as_deref(), Some("synthetic-dadata"));
        assert_eq!(keys.ipgeolocation_io_key.as_deref(), Some("synthetic-geo"));
        assert_eq!(keys.ipinfo_lite_token.as_deref(), Some("synthetic-info"));
        assert_eq!(keys.twoip_io_token.as_deref(), None);
        assert_eq!(keys.ipapi_co_key.as_deref(), Some("synthetic-api"));
        assert_eq!(keys.ip_api_com_key.as_deref(), None);
        return;
    }
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "explicit_environment_loading_reads_provider_variables",
        ])
        .env(CHILD, "1")
        .env("IP_INSIGHT_DADATA_KEY", "synthetic-dadata")
        .env("IP_INSIGHT_IPGEOLOCATION_IO_KEY", "synthetic-geo")
        .env("IP_INSIGHT_IPINFO_LITE_TOKEN", "synthetic-info")
        .env_remove("IP_INSIGHT_TWOIP_IO_TOKEN")
        .env("IP_INSIGHT_IPAPI_CO_KEY", "synthetic-api")
        .env_remove("IP_INSIGHT_IP_API_COM_KEY")
        .status()
        .unwrap();
    assert!(status.success());
}
