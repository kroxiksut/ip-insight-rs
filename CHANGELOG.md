# Changelog

## 0.1.2 (Unreleased)

- Add optional `country-is` and `geojs` adapters for explicit country lookups over HTTPS. Both implement `Provider` and offer a direct `lookup` function. Existing `RemoteService` variants remain compatible, and `http` remains a separate opt-in for the built-in transport.

## 0.1.1

- Return `RateLimited` immediately when another ip-api.com Free request holds the rate-limit gate.
- Reject successful JSON responses containing duplicate object keys, including nested duplicates, as malformed.
- Report timeouts while reading response bodies as timeouts, including when the HTTP client wraps the underlying timeout.
- Omit response bodies from `HttpResponse` debug output; the status and body length remain visible.
- Declare Rust 1.88 as the minimum version targeted with all features and add an MSRV CI matrix.
- Update the provider catalogue and document usage, retention and rate-limit considerations. Applications remain responsible for reviewing current provider terms.
