# ip-insight-rs

![Language: Rust](https://img.shields.io/badge/language-Rust-orange)
![Rust edition: 2021](https://img.shields.io/badge/rust%20edition-2021-orange)
![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)
![Status: Early development](https://img.shields.io/badge/status-early%20development-yellow)
[![CI](https://github.com/kroxiksut/ip-insight-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/kroxiksut/ip-insight-rs/actions/workflows/ci.yml)

A Rust library that looks up information about an IP address using an explicitly selected online provider or a caller-supplied local database. Results share one Rust structure, with optional fields for data the source does not provide.

The crate is in early development. Its API and supported sources may change. The development version targets Rust 1.88 with all features; dependency requirements and MSRV checks are described in the [contribution guide](CONTRIBUTING.md). It does not choose providers, send requests, discover the caller's public IP or update databases automatically.

## Quick start

To use the published 0.1 release, add the dependency:

~~~toml
[dependencies]
ip-insight-rs = { version = "0.1", features = ["http"] }
~~~

For a local checkout, see the [getting started guide](docs/getting-started.md).

This performs one explicit HTTPS lookup using the built-in synchronous transport and the keyless IP2Location.io adapter:

~~~rust
use ip_insight_rs::ip2location::{lookup, UreqTransport};
use std::net::IpAddr;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ip: IpAddr = "8.8.8.8".parse()?;
    let result = lookup(&UreqTransport::default(), ip)?;
    println!("Provider: {}", result.source.provider);
    if let Some(country) = &result.location.country {
        println!("Country code: {:?}", country.code);
    }
    Ok(())
}
~~~

IP2Location.io requires visible and prominent attribution when using its keyless API; see the provider's [pricing FAQ](https://www.ip2location.io/pricing) for the required statement. Before making requests, review the provider's terms, quotas and attribution requirements. A provider receives the queried IP and the source address of the connection. IP geolocation is approximate.

Country.is and GeoJS offer country-only lookups through the optional `country-is` and `geojs` features. See the [provider guide](docs/providers.md#country-only-lookups) for the endpoints and available fields.

## Documentation

- [Getting started](docs/getting-started.md): features, a first lookup and examples.
- [Provider guide](docs/providers.md): implemented adapters, authentication, limitations and provider terms.
- [Integration guide](docs/integration.md): the common interface, credentials, errors and custom transports.
- [Local databases](docs/local-databases.md): supplying an existing MMDB snapshot.
- [Response contract](RESPONSE_CONTRACT.md): normalized fields and their semantics.
- [Provider catalogue](PROVIDERS.md): implemented sources, candidates and regional-availability observations.
- [Field mapping](PROVIDER_FIELD_MAPPING.md): detailed provider-to-contract mappings and research.
- [Contributing](CONTRIBUTING.md): development, checks and provider contributions.

Read the [API reference on docs.rs](https://docs.rs/ip-insight-rs/latest/ip_insight_rs/) or generate it locally with `cargo doc --all-features --no-deps`. Runnable examples are in [examples/](examples/); examples that contact a service do so only when run explicitly.

## License

Licensed under either the [MIT License](LICENSE-MIT) or [Apache License 2.0](LICENSE-APACHE), at your option. Provider terms and data licences are separate.
