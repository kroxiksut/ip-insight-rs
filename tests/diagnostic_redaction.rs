use ip_insight_rs::provider::{Provider, RemoteProvider, RemoteService};
use ip_insight_rs::transport::{HttpResponse, Transport, TransportError};
use std::net::IpAddr;

const SECRET: &str = "synthetic-token-789";
const BODY_MARKER: &str = "synthetic-payload-marker-456";

struct FailureResponse(u16);

impl FailureResponse {
    fn response(&self) -> Result<HttpResponse, TransportError> {
        Ok(HttpResponse {
            status: self.0,
            body: format!(
                r#"{{"error":{{"error_code":991,"message":"{BODY_MARKER} {SECRET}"}},"status":"fail","success":false,"ip":"203.0.113.43","query":"203.0.113.43"}}"#
            )
            .into_bytes(),
        })
    }
}

impl Transport for FailureResponse {
    fn get(&self, _: &str) -> Result<HttpResponse, TransportError> {
        self.response()
    }
    fn get_ip_api_free(&self, _: &str) -> Result<HttpResponse, TransportError> {
        self.response()
    }
    fn get_with_token(&self, _: &str, _: &str) -> Result<HttpResponse, TransportError> {
        self.response()
    }
    fn get_with_bearer(&self, _: &str, _: &str) -> Result<HttpResponse, TransportError> {
        self.response()
    }
    fn get_with_query_token(&self, _: &str, _: &str) -> Result<HttpResponse, TransportError> {
        self.response()
    }
    fn get_with_api_key(&self, _: &str, _: &str) -> Result<HttpResponse, TransportError> {
        self.response()
    }
    fn get_with_query_key(&self, _: &str, _: &str) -> Result<HttpResponse, TransportError> {
        self.response()
    }
}

#[test]
fn provider_errors_never_format_credentials_or_response_text() {
    let ip: IpAddr = "203.0.113.42".parse().unwrap();
    for status in [200, 401] {
        let transport = FailureResponse(status);
        #[allow(unused_mut)] // Additional providers are enabled by optional features.
        let mut services = vec![
            RemoteService::Ip2Location,
            RemoteService::IpinfoLite { token: SECRET },
            RemoteService::TwoIpUa {
                language: ip_insight_rs::twoip_ua::Language::English,
            },
        ];
        #[cfg(feature = "twoip-io")]
        services.push(RemoteService::TwoIpIo { token: SECRET });
        #[cfg(feature = "ipwhois-io")]
        services.push(RemoteService::IpWhoisIo);
        #[cfg(feature = "ipapi-co")]
        services.push(RemoteService::IpApiCo { key: Some(SECRET) });
        #[cfg(feature = "ip-api-com")]
        {
            services.push(RemoteService::IpApiComFree);
            services.push(RemoteService::IpApiCom { key: SECRET });
        }
        #[cfg(feature = "ipgeolocation-io")]
        services.push(RemoteService::IpGeolocationIo { key: SECRET });
        #[cfg(feature = "dadata")]
        services.push(RemoteService::DaData {
            key: SECRET,
            language: ip_insight_rs::dadata::Language::English,
        });

        for service in services {
            let error = RemoteProvider::new(&transport, service)
                .lookup(ip)
                .expect_err("synthetic failing response must be rejected");
            for formatted in [format!("{error}"), format!("{error:?}")] {
                assert!(
                    !formatted.contains(SECRET),
                    "credential appeared in error output"
                );
                assert!(
                    !formatted.contains(BODY_MARKER),
                    "provider body appeared in error output"
                );
            }
        }
    }
}
