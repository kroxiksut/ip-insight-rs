//! A uniform lookup interface for explicitly selected local and remote sources.
use crate::{
    transport::{Error, Transport},
    IpInsight,
};
use std::net::IpAddr;

/// Lookup through a configured source. Implementations never switch sources implicitly.
pub trait Provider {
    /// Resolve one address using this source.
    fn lookup(&self, ip: IpAddr) -> Result<IpInsight, LookupError>;
}
/// Errors distinguish remote requests, local databases and missing records.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LookupError {
    /// A remote request failed.
    Remote(Error),
    /// A local database could not be opened or read.
    DatabaseIo,
    /// The local file exceeded the configured size limit.
    DatabaseTooLarge,
    /// The local file is corrupt or has an unsupported format.
    InvalidDatabase,
    /// The database type does not match the selected adapter.
    WrongDatabaseType,
    /// The selected source does not contain a matching IP.
    NotFound,
}
impl std::fmt::Display for LookupError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "IP lookup failed: {self:?}")
    }
}
impl std::error::Error for LookupError {}
impl From<Error> for LookupError {
    fn from(value: Error) -> Self {
        match value {
            Error::NotFound => Self::NotFound,
            other => Self::Remote(other),
        }
    }
}

/// Select exactly one online provider; credentials remain owned by the caller.
pub enum RemoteService<'a> {
    /// DaData city-by-IP endpoint with an API key and selected language.
    #[cfg(feature = "dadata")]
    DaData {
        key: &'a str,
        language: crate::dadata::Language,
    },
    /// IPGeolocation.io v3 endpoint with an API key.
    #[cfg(feature = "ipgeolocation-io")]
    IpGeolocationIo { key: &'a str },
    /// IP2Location.io keyless endpoint.
    Ip2Location,
    /// IPinfo Lite with an API token.
    IpinfoLite { token: &'a str },
    /// 2ip.ua with the chosen language.
    TwoIpUa { language: crate::twoip_ua::Language },
    /// 2ip.io with an API token.
    #[cfg(feature = "twoip-io")]
    TwoIpIo { token: &'a str },
    /// ipwhois.io free endpoint.
    #[cfg(feature = "ipwhois-io")]
    IpWhoisIo,
    /// ip-api.com free non-commercial HTTP endpoint.
    #[cfg(feature = "ip-api-com")]
    IpApiComFree,
    /// ip-api.com Pro HTTPS endpoint with an API key.
    #[cfg(feature = "ip-api-com")]
    IpApiCom { key: &'a str },
    /// ipapi.co with an optional API key.
    #[cfg(feature = "ipapi-co")]
    IpApiCo { key: Option<&'a str> },
}
/// Binds an online provider to a caller-selected transport.
pub struct RemoteProvider<'a, T: Transport> {
    transport: &'a T,
    service: RemoteService<'a>,
}
impl<'a, T: Transport> RemoteProvider<'a, T> {
    /// Create a source; this does not contact the network.
    pub fn new(transport: &'a T, service: RemoteService<'a>) -> Self {
        Self { transport, service }
    }
}
impl<T: Transport> Provider for RemoteProvider<'_, T> {
    fn lookup(&self, ip: IpAddr) -> Result<IpInsight, LookupError> {
        let result = match &self.service {
            #[cfg(feature = "dadata")]
            RemoteService::DaData { key, language } => {
                crate::dadata::lookup_in(self.transport, ip, key, *language)
            }
            #[cfg(feature = "ipgeolocation-io")]
            RemoteService::IpGeolocationIo { key } => {
                crate::ipgeolocation_io::lookup(self.transport, ip, key)
            }
            RemoteService::Ip2Location => crate::ip2location::lookup(self.transport, ip),
            RemoteService::IpinfoLite { token } => {
                crate::ipinfo_lite::lookup(self.transport, ip, token)
            }
            RemoteService::TwoIpUa { language } => {
                crate::twoip_ua::lookup_in(self.transport, ip, *language)
            }
            #[cfg(feature = "twoip-io")]
            RemoteService::TwoIpIo { token } => crate::twoip_io::lookup(self.transport, ip, token),
            #[cfg(feature = "ipwhois-io")]
            RemoteService::IpWhoisIo => crate::ipwhois_io::lookup(self.transport, ip),
            #[cfg(feature = "ip-api-com")]
            RemoteService::IpApiComFree => {
                crate::online::ip_api_com::lookup_free(self.transport, ip)
            }
            #[cfg(feature = "ip-api-com")]
            RemoteService::IpApiCom { key } => {
                crate::online::ip_api_com::lookup(self.transport, ip, key)
            }
            #[cfg(feature = "ipapi-co")]
            RemoteService::IpApiCo { key } => match key {
                Some(key) => crate::ipapi_co::lookup_with_key(self.transport, ip, key),
                None => crate::ipapi_co::lookup(self.transport, ip),
            },
        };
        result.map_err(LookupError::from)
    }
}
