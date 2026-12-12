# Contributing

Thank you for helping improve ip-insight-rs. The project is in early development, so its public API and supported providers may change.

## Suggesting a provider

Before adding an adapter, check [PROVIDERS.md](PROVIDERS.md) and describe the provider with links to its official documentation and terms. Include:

- The API or web page URL, supported lookup method, available fields, and whether it accepts a specified IPv4 or IPv6 address.
- Authentication requirements, free and paid limits, applicable use restrictions, and known regional availability supported by evidence.
- Data licensing, attribution requirements, and any restrictions on storing or redistributing results.
- For HTML extraction, evidence that automated access is permitted and any relevant rate limits. Do not rely on bypassing CAPTCHA or other access controls.

Provider terms, field availability, and network accessibility can change. Mark unknown facts as unverified, and distinguish an observation from a guarantee across a whole country. Update the provider list with the adapter. Update the [provider guide](docs/providers.md), [field mapping](PROVIDER_FIELD_MAPPING.md), response contract and runnable examples when their behavior changes; keep examples synthetic unless they explicitly identify a live request.

## Implementing an adapter

Keep the library independent of any particular application. Provider selection and network requests must be initiated by the consuming application, which may supply its own transport. Do not change system routes or make background requests.

Use HTTPS when the provider supports it. Bound request time and response size, treat responses as untrusted, and report errors, missing fields, and ambiguous values without inventing data. Identify the source of a result and remember that IP geolocation is an estimate. Keep credentials and personal IP addresses out of code, fixtures, logs, and pull requests.

## Tests and checks

Use sanitized, representative response fixtures and test parsers without requiring a live external service. Cover successful responses as well as malformed, incomplete, and unexpected data, including provider errors. Respect provider terms and rate limits when making any separately initiated live checks.

With Rust, rustfmt, and Clippy installed, run the following from the project root and report any checks you could not run:

```sh
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo check --examples --all-features
cargo doc --all-features --no-deps
```

GitHub Actions runs tests with no optional features and with all features on Linux, Windows and macOS using stable Rust. It also checks examples on each OS, and formatting, Clippy and Rustdoc on Linux. Tests use synthetic responses and do not require provider credentials; the workflow does not run live provider lookups. The development version targets Rust 1.88 with all features; CI is configured to test fresh resolutions with and without optional features on Linux, Windows and macOS. New compatible dependency releases can raise their own Rust requirements, so preserve the target when updating dependencies and investigate MSRV failures rather than assuming all future resolutions will work. If a change affects platform-specific behavior, describe the platforms on which it was checked.

## Pull requests

Explain the problem and the change, link relevant provider documentation and terms, and list the checks performed. Include any outstanding limitations or unverified assumptions. Keep provider catalogue entries and user-facing documentation in step with the implementation.


When adding, removing or renaming files needed in the published crate, update the explicit package include list in Cargo.toml and check the result with `cargo package --list`.

## Licensing

Unless explicitly stated otherwise, contributions to this project are licensed under both the [MIT License](LICENSE-MIT) and the [Apache License, Version 2.0](LICENSE-APACHE), at the recipient's option. Third-party provider data and services have separate licences and terms; a code contribution does not grant rights to them.
