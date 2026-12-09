# ip-insight-rs

![Language: Rust](https://img.shields.io/badge/language-Rust-orange)
![Rust edition: 2021](https://img.shields.io/badge/rust%20edition-2021-orange)
![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)
![Status: Early development](https://img.shields.io/badge/status-early%20development-yellow)

A Rust library for looking up information associated with an IP address using a catalogue of API and HTML providers.

## Status

This project is in early development. The provider catalogue and lookup API are not implemented yet; no release or compatibility guarantees are available.

## Planned scope

- Support providers with structured APIs and providers whose HTML pages expose relevant information.
- Return available fields, such as country, region and time zone, alongside provider information and an explicit indication when a field is unavailable.
- Make provider choice and network requests explicit. Treat provider responses as untrusted and limit request time and response size.
- Accept community contributions for additional providers with documentation and tests.

IP geolocation is an estimate, not proof of a person's location. A provider may observe the address used to contact it and any IP address submitted in a query. Provider data, availability, licences and terms of use must be evaluated separately.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for development checks and provider contribution guidelines. The [provider candidates list](PROVIDERS.md) records research and links to external terms.

## License

Licensed under either of the following, at your option:

- [MIT License](LICENSE-MIT)
- [Apache License, Version 2.0](LICENSE-APACHE)
