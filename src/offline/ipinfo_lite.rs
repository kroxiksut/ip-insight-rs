//! IPinfo Lite MMDB adapter.
use super::{read_database, read_file};
use crate::provider::{LookupError, Provider};
use crate::IpInsight;
use serde_json::Value;
use std::net::IpAddr;
use std::path::Path;
use std::time::{Duration, SystemTime};
/// A caller-supplied IPinfo Lite MMDB snapshot, loaded once into memory.
pub struct IpinfoLite {
    reader: maxminddb::Reader<Vec<u8>>,
}
impl IpinfoLite {
    /// Open an uncompressed snapshot without accessing the network.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, LookupError> {
        Self::from_bytes(read_file(path)?)
    }
    /// Open a snapshot from caller-provided bytes.
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self, LookupError> {
        let reader = read_database(bytes)?;
        // Metadata is not a stable IPinfo interface; known Lite types are accepted explicitly.
        let kind = reader.metadata().database_type.as_str();
        if ![
            "ipinfo bundle_location_lite.mmdb",
            "ipinfo bundle_location_lite_sample.mmdb",
            "ipinfo ipinfo_lite_sample.mmdb",
        ]
        .contains(&kind)
        {
            return Err(LookupError::WrongDatabaseType);
        }
        Ok(Self { reader })
    }
    /// Database build time; individual records may be older.
    pub fn database_build_time(&self) -> Option<SystemTime> {
        SystemTime::UNIX_EPOCH.checked_add(Duration::from_secs(self.reader.metadata().build_epoch))
    }
}
impl Provider for IpinfoLite {
    fn lookup(&self, ip: IpAddr) -> Result<IpInsight, LookupError> {
        let found = self
            .reader
            .lookup(ip)
            .map_err(|_| LookupError::InvalidDatabase)?;
        let value: Value = found
            .decode()
            .map_err(|_| LookupError::InvalidDatabase)?
            .ok_or(LookupError::NotFound)?;
        let object = value.as_object().ok_or(LookupError::InvalidDatabase)?;
        let mut result = crate::ipinfo_lite::normalize_response(ip, object);
        result.source.provider = "ipinfo-lite-mmdb".into();
        Ok(result)
    }
}
