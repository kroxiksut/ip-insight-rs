//! Offline adapters; database files are supplied by the consuming application.
use crate::provider::LookupError;
use std::io::Read;
use std::path::Path;

/// Maximum size accepted by local database loaders (256 MiB).
pub const MAX_DATABASE_BYTES: usize = 256 * 1024 * 1024;

/// DB-IP City Lite MMDB adapter.
#[cfg(feature = "dbip-city")]
pub mod dbip_city;
/// IPinfo Lite MMDB adapter.
#[cfg(feature = "ipinfo-lite-mmdb")]
pub mod ipinfo_lite;

#[cfg(feature = "dbip-city")]
pub use dbip_city::DbIpCity;
#[cfg(feature = "ipinfo-lite-mmdb")]
pub use ipinfo_lite::IpinfoLite;
fn read_file(path: impl AsRef<Path>) -> Result<Vec<u8>, LookupError> {
    let file = std::fs::File::open(path).map_err(|_| LookupError::DatabaseIo)?;
    let mut bytes = Vec::new();
    file.take((MAX_DATABASE_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| LookupError::DatabaseIo)?;
    Ok(bytes)
}
fn read_database(bytes: Vec<u8>) -> Result<maxminddb::Reader<Vec<u8>>, LookupError> {
    if bytes.len() > MAX_DATABASE_BYTES {
        return Err(LookupError::DatabaseTooLarge);
    }
    maxminddb::Reader::from_source(bytes).map_err(|_| LookupError::InvalidDatabase)
}
