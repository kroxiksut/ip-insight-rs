//! Online providers using caller-selected HTTP transports.

/// Country.is country-by-IP provider (requires `country-is`).
#[cfg(feature = "country-is")]
pub mod country_is;
#[cfg(feature = "country-is")]
pub use country_is::CountryIs;

/// GeoJS country-by-IP provider (requires `geojs`).
#[cfg(feature = "geojs")]
pub mod geojs;
#[cfg(feature = "geojs")]
pub use geojs::GeoJs;

/// DaData city-by-IP provider (requires `dadata`).
#[cfg(feature = "dadata")]
pub mod dadata;

/// IPGeolocation.io v3 provider (requires `ipgeolocation-io`).
#[cfg(feature = "ipgeolocation-io")]
pub mod ipgeolocation_io;

/// IP2Location.io provider and pluggable transport.
pub mod ip2location;
/// ipapi.co provider (requires the `ipapi-co` feature).
#[cfg(feature = "ipapi-co")]
pub mod ipapi_co;
/// IPinfo Lite provider.
pub mod ipinfo_lite;
/// ipwhois.io free API provider (requires the `ipwhois-io` feature).
#[cfg(feature = "ipwhois-io")]
pub mod ipwhois_io;
/// 2ip.io provider (requires the `twoip-io` feature).
#[cfg(feature = "twoip-io")]
pub mod twoip_io;
/// 2ip.ua Geo-IP provider.
pub mod twoip_ua;

/// ip-api.com Pro HTTPS provider (requires the "ip-api-com" feature).
#[cfg(feature = "ip-api-com")]
pub mod ip_api_com;
