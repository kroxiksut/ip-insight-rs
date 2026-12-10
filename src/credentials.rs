//! Optional application-owned credentials for online providers.
//! No environment variables are read until [`ProviderCredentials::from_env`](crate::credentials::ProviderCredentials::from_env) is called.

/// Separate credentials for providers whose adapters currently support keys.
/// Values can be assigned by the application or loaded explicitly from the environment.
#[derive(Default)]
pub struct ProviderCredentials {
    /// DaData API key.
    pub dadata_key: Option<String>,
    /// IPGeolocation.io API key.
    pub ipgeolocation_io_key: Option<String>,
    /// IPinfo Lite API token.
    pub ipinfo_lite_token: Option<String>,
    /// 2ip.io API token.
    pub twoip_io_token: Option<String>,
    /// ipapi.co API key.
    pub ipapi_co_key: Option<String>,
    /// ip-api.com Pro API key; not needed by its free mode.
    pub ip_api_com_key: Option<String>,
}
/// An environment variable exists but does not contain valid Unicode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CredentialEnvError {
    /// Variable name only; the secret value is never included.
    pub variable: &'static str,
}
impl std::fmt::Display for CredentialEnvError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "credential environment variable {} is not valid Unicode",
            self.variable
        )
    }
}
impl std::error::Error for CredentialEnvError {}
impl ProviderCredentials {
    /// Read documented `IP_INSIGHT_*` environment variables once, on explicit request.
    /// Missing variables are `None`. Values are validated when the selected adapter is called.
    pub fn from_env() -> Result<Self, CredentialEnvError> {
        Self::from_reader(|name| match std::env::var(name) {
            Ok(value) => Ok(Some(value)),
            Err(std::env::VarError::NotPresent) => Ok(None),
            Err(std::env::VarError::NotUnicode(_)) => Err(CredentialEnvError { variable: name }),
        })
    }
    fn from_reader(
        mut read: impl FnMut(&'static str) -> Result<Option<String>, CredentialEnvError>,
    ) -> Result<Self, CredentialEnvError> {
        Ok(Self {
            dadata_key: read("IP_INSIGHT_DADATA_KEY")?,
            ipgeolocation_io_key: read("IP_INSIGHT_IPGEOLOCATION_IO_KEY")?,
            ipinfo_lite_token: read("IP_INSIGHT_IPINFO_LITE_TOKEN")?,
            twoip_io_token: read("IP_INSIGHT_TWOIP_IO_TOKEN")?,
            ipapi_co_key: read("IP_INSIGHT_IPAPI_CO_KEY")?,
            ip_api_com_key: read("IP_INSIGHT_IP_API_COM_KEY")?,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn environment_names_keep_provider_secrets_distinct() {
        let keys = ProviderCredentials::from_reader(|name| {
            Ok(match name {
                "IP_INSIGHT_DADATA_KEY" => Some("six".into()),
                "IP_INSIGHT_IPGEOLOCATION_IO_KEY" => Some("five".into()),
                "IP_INSIGHT_IPINFO_LITE_TOKEN" => Some("one".into()),
                "IP_INSIGHT_TWOIP_IO_TOKEN" => Some("two".into()),
                "IP_INSIGHT_IPAPI_CO_KEY" => Some("three".into()),
                "IP_INSIGHT_IP_API_COM_KEY" => Some("four".into()),
                _ => panic!("unexpected environment variable"),
            })
        })
        .unwrap();
        assert_eq!(keys.dadata_key.as_deref(), Some("six"));
        assert_eq!(keys.ipgeolocation_io_key.as_deref(), Some("five"));
        assert_eq!(keys.ipinfo_lite_token.as_deref(), Some("one"));
        assert_eq!(keys.twoip_io_token.as_deref(), Some("two"));
        assert_eq!(keys.ipapi_co_key.as_deref(), Some("three"));
        assert_eq!(keys.ip_api_com_key.as_deref(), Some("four"));
    }
    #[test]
    fn missing_environment_values_remain_absent() {
        let keys = ProviderCredentials::from_reader(|_| Ok(None)).unwrap();
        assert!(keys.dadata_key.is_none());
        assert!(keys.ipgeolocation_io_key.is_none());
        assert!(keys.ipinfo_lite_token.is_none());
        assert!(keys.twoip_io_token.is_none());
        assert!(keys.ipapi_co_key.is_none());
        assert!(keys.ip_api_com_key.is_none());
    }
}
