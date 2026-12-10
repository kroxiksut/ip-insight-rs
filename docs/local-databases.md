# Local database providers

The application obtains and selects a database file; the crate does not bundle, download, update or select one. The database edition and data licence matter independently of the crate's code licence. Verify the provider's redistribution and attribution terms before shipping a database.

| Adapter | Feature | Input and coverage |
| --- | --- | --- |
| `offline::DbIpCity` | `dbip-city` | DB-IP City Lite MMDB; location and coordinates, but no ASN or security classifications. |
| `offline::IpinfoLite` | `ipinfo-lite-mmdb` | IPinfo Lite MMDB; country, continent and ASN, but no city or security classifications. |

`offline-mmdb` enables both. The adapters use provider-specific schemas; an MMDB file for a different product is not interchangeable merely because it has the same extension. The IPinfo adapter accepts specific known Lite database-type identifiers; its metadata is not a stable provider interface and can change.

~~~rust
use ip_insight_rs::offline::DbIpCity;
use ip_insight_rs::provider::Provider;
use std::net::IpAddr;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let database = DbIpCity::open("dbip-city-lite.mmdb")?;
    let ip: IpAddr = "8.8.8.8".parse()?;
    let result = database.lookup(ip)?;
    println!("{result:?}");
    Ok(())
}
~~~

Enable `dbip-city` for this example and supply a compatible file. `open` reads an uncompressed file into memory with a 256 MiB limit; `from_bytes` accepts caller-provided bytes subject to the same limit. Lookups make no network request. Replace a snapshot explicitly and reopen the adapter to use its replacement.

`database_build_time()` reports the file metadata build time when representable. It does not establish when an individual record was updated. Missing records return `LookupError::NotFound`; unsupported metadata, invalid files and I/O failures remain distinct errors.

See the [provider catalogue](../PROVIDERS.md#offline-ip-data-providers) for licensing starting points and the [field mapping](../PROVIDER_FIELD_MAPPING.md#local-mmdb-adapters) for normalized fields.
