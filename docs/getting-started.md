# Getting started

To use the published 0.1 release, add the dependency:

~~~toml
[dependencies]
ip-insight-rs = { version = "0.1", features = ["http"] }
~~~

For a local checkout, use its actual path instead:

~~~toml
[dependencies]
ip-insight-rs = { path = "../ip-insight-rs", features = ["http"] }
~~~

To add both country-only adapters with the built-in HTTPS transport in a local checkout, enable all three features in the dependency:

~~~toml
[dependencies]
ip-insight-rs = { path = "../ip-insight-rs", features = ["http", "country-is", "geojs"] }
~~~

The development version targets Rust 1.88 with all features. Version 0.1.0 was published without a declared minimum Rust version. CI is configured to check fresh dependency resolutions on Linux, Windows and macOS; dependency releases may change their Rust requirements, so a newer resolution can require changes to preserve this target.

Cargo imports the package as `ip_insight_rs`. Default features are empty; `http` enables the built-in blocking HTTPS transport. The crate and `UreqTransport::default()` do not make a lookup until the application calls a provider.

## First lookup

~~~rust
use ip_insight_rs::ip2location::{lookup, UreqTransport};
use std::net::IpAddr;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let address: IpAddr = "8.8.8.8".parse()?;
    let observation = lookup(&UreqTransport::default(), address)?;
    println!("Address: {}", observation.ip);
    println!("Provider: {}", observation.source.provider);
    if let Some(country) = observation.location.country {
        println!("Country code: {:?}", country.code);
    }
    for issue in observation.issues {
        eprintln!("{}: {:?}", issue.field, issue.kind);
    }
    Ok(())
}
~~~

The example submits a public address to a third party. Run it only when you intend to contact the provider and have reviewed its terms. A missing country or other optional field is not an error and does not mean a negative classification.

## Feature flags

| Feature | Purpose |
| --- | --- |
| `http` | Built-in synchronous `UreqTransport`; most online adapters use HTTPS. The explicitly selected ip-api.com Free mode uses HTTP. |
| `twoip-io`, `ipwhois-io`, `ipapi-co`, `ip-api-com`, `ipgeolocation-io` | Enable the named online adapter and the `jiff-tzdb` snapshot used for time-zone validation. |
| `dadata` | Enable the DaData city-by-IP adapter. |
| `country-is`, `geojs` | Enable the respective country-only adapter. |
| `dbip-city`, `ipinfo-lite-mmdb` | Enable the respective caller-supplied MMDB adapter. |
| `offline-mmdb` | Enable both local MMDB adapters. |
| `html` | Enable the optional HTML parsing dependency; it does not itself select or implement an HTML provider. |

IP2Location.io, IPinfo Lite and 2ip.ua are available without a provider-specific feature. Add `http` to use the built-in transport, or implement `Transport` yourself. Enabling an adapter does not enable `http` automatically.

## Examples

From this checkout, these examples compile without running live queries during `cargo test --all-features`:

~~~sh
cargo run --example custom_transport
cargo run --example keyless --features http
cargo run --example keyed --features http,dadata
cargo run --example offline --features dbip-city -- /path/to/dbip-city-lite.mmdb
~~~

The first uses a synthetic in-memory response. The keyless and keyed examples make real network requests when run. The keyed example reads `IP_INSIGHT_DADATA_KEY` via `ProviderCredentials::from_env()`. The offline example reads the file supplied by the caller and makes no network request. Examples that require disabled features print the corresponding instruction instead.

See the [integration guide](integration.md) for the common provider interface and [provider guide](providers.md) for plan and authentication details.
