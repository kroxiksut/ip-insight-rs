//! Look up IP information from an explicitly selected online or local source.
//!
//! Results use [`IpInsight`]; unavailable values stay optional. The crate does
//! not select a provider, retry, merge results or make requests automatically.
//! Enable `http` for the synchronous built-in transport; other provider and
//! local-database features are listed in the project documentation.
//!
//! # Network-free example
//!
//! A custom transport can provide a bounded response without using the network:
//!
//! ```
//! use ip_insight_rs::provider::{Provider, RemoteProvider, RemoteService};
//! use ip_insight_rs::transport::{HttpResponse, Transport, TransportError};
//!
//! struct Fixture;
//! impl Transport for Fixture {
//!     fn get(&self, _: &str) -> Result<HttpResponse, TransportError> {
//!         Ok(HttpResponse {
//!             status: 200,
//!             body: br#"{"ip":"203.0.113.1","country_code":"US"}"#.to_vec(),
//!         })
//!     }
//! }
//! let transport = Fixture;
//! let source = RemoteProvider::new(&transport, RemoteService::Ip2Location);
//! let result = source.lookup("203.0.113.1".parse()?)?;
//! assert_eq!(result.location.country.and_then(|c| c.code).as_deref(), Some("US"));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! This fixture is illustrative; real transports must bound time and response
//! size and follow the selected provider's terms. Geolocation is approximate.

#[cfg(feature = "country-is")]
pub use online::country_is;
#[cfg(feature = "dadata")]
pub use online::dadata;
#[cfg(feature = "geojs")]
pub use online::geojs;
#[cfg(feature = "ipgeolocation-io")]
pub use online::ipgeolocation_io;

/// Optional application-owned credentials for online providers.
pub mod credentials;
mod normalize;
/// Local DB-IP and IPinfo database support, enabled independently by features.
#[cfg(any(feature = "dbip-city", feature = "ipinfo-lite-mmdb"))]
pub mod offline;
/// Online provider adapters.
pub mod online;
/// Unified lookup interface for local and remote providers.
pub mod provider;
/// Shared HTTP transport and lookup errors.
pub mod transport;

// Keep existing public import paths available.
#[cfg(feature = "ipapi-co")]
pub use online::ipapi_co;
#[cfg(feature = "ipwhois-io")]
pub use online::ipwhois_io;
#[cfg(feature = "twoip-io")]
pub use online::twoip_io;
pub use online::{ip2location, ipinfo_lite, twoip_ua};

use std::net::IpAddr;
use std::time::SystemTime;

/// One normalized observation from one provider.
#[derive(Debug, Clone, PartialEq)]
pub struct IpInsight {
    /// Address that was queried.
    pub ip: IpAddr,
    /// Provenance and retrieval time.
    pub source: Source,
    /// Approximate location associated with the address.
    pub location: Location,
    /// Information about the network and autonomous system.
    pub network: Network,
    /// Provider-reported classifications; absent does not mean false.
    pub classification: Classification,
    /// Invalid or conflicting optional fields omitted from the result.
    pub issues: Vec<FieldIssue>,
}

/// Identifies the provider and distinguishes retrieval from data freshness.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    /// Provider identifier.
    pub provider: String,
    /// When the library received this observation.
    pub retrieved_at: SystemTime,
    /// Provider-reported data update time, if explicitly available.
    pub data_updated_at: Option<SystemTime>,
}

/// A provider-supplied label and its language, when known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalizedText {
    /// Text exactly as normalized by the adapter.
    pub value: String,
    /// Language tag if known; absence does not imply English.
    pub language: Option<String>,
}

/// Geographic information inferred by the provider.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Location {
    /// Continent, if supplied.
    pub continent: Option<Continent>,
    /// Country, if supplied.
    pub country: Option<Country>,
    /// Administrative subdivision, if supplied.
    pub region: Option<Region>,
    /// City or locality.
    pub city: Option<LocalizedText>,
    /// District within a city.
    pub district: Option<LocalizedText>,
    /// Postal code, preserved as text including leading zeroes.
    pub postal_code: Option<String>,
    /// Approximate coordinates, not a device location.
    pub coordinates: Option<Coordinates>,
    /// Time zone identifier and/or time-dependent offset.
    pub time_zone: Option<TimeZone>,
}

/// A continent identifier and display name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Continent {
    /// Provider-supplied continent code.
    pub code: Option<String>,
    /// Localized name, if supplied.
    pub name: Option<LocalizedText>,
}

/// A country identifier and display name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Country {
    /// ISO 3166-1 alpha-2 code, when verified.
    pub code: Option<String>,
    /// Localized name, if supplied.
    pub name: Option<LocalizedText>,
}

/// An administrative subdivision and its code scheme when known.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Region {
    /// Provider-supplied subdivision code.
    pub code: Option<String>,
    /// Identifies the code scheme; absent means unknown.
    pub code_scheme: Option<RegionCodeScheme>,
    /// Localized subdivision name.
    pub name: Option<LocalizedText>,
}

/// Scheme used for an administrative subdivision code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegionCodeScheme {
    /// ISO 3166-2 code or its documented subdivision component.
    Iso3166_2,
    /// US Federal Information Processing Standards code.
    Fips,
    /// Another explicitly identified scheme.
    Other(String),
}

/// Geographic coordinates and, if supplied, an accuracy radius in kilometres.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Coordinates {
    /// Latitude in degrees, between -90 and 90.
    pub latitude: Option<f64>,
    /// Longitude in degrees, between -180 and 180.
    pub longitude: Option<f64>,
    /// Radius of the estimate in kilometres, not an assurance of precision.
    pub accuracy_radius_km: Option<f64>,
}

/// An IANA zone and/or an offset observed at a particular time.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TimeZone {
    /// IANA zone identifier, never inferred from offset alone.
    pub iana: Option<String>,
    /// Seconds east of UTC, as reported for the observation.
    pub utc_offset_seconds: Option<i32>,
    /// Time to which the offset applies, if known.
    pub offset_observed_at: Option<SystemTime>,
}

/// Distinct autonomous-system and network identities.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Network {
    /// 32-bit autonomous system number.
    pub asn: Option<u32>,
    /// Autonomous system name.
    pub as_name: Option<String>,
    /// Organization operating or owning the autonomous system.
    pub as_organization: Option<String>,
    /// Domain explicitly associated with the autonomous system.
    pub as_domain: Option<String>,
    /// Internet service provider name.
    pub isp: Option<String>,
    /// Organization associated with the IP, when distinct from AS identity.
    pub organization: Option<String>,
    /// Domain associated with the IP or network.
    pub domain: Option<String>,
    /// Reverse DNS hostname.
    pub reverse_dns: Option<String>,
}

/// Provider-reported classifications, subject to that provider's definitions.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Classification {
    /// Hosting classification.
    pub hosting: Option<bool>,
    /// Proxy classification, with provider-specific coverage.
    pub proxy: Option<bool>,
    /// VPN classification.
    pub vpn: Option<bool>,
    /// Tor classification.
    pub tor: Option<bool>,
    /// Composite proxy, VPN, or Tor classification; never split into separate flags.
    pub proxy_vpn_or_tor: Option<bool>,
    /// Mobile-network classification.
    pub mobile: Option<bool>,
}

/// A problem with an optional provider field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldIssue {
    /// Common contract field path, without raw response contents.
    pub field: String,
    /// Broad category of the problem.
    pub kind: FieldIssueKind,
}

/// Categories for omitted optional fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldIssueKind {
    /// The provider supplied a malformed or out-of-range value.
    InvalidValue,
    /// Multiple provider values for the same field disagreed.
    ConflictingValues,
}
