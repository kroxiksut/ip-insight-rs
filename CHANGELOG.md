# Changelog

## 0.1.1

- Return `RateLimited` immediately when another ip-api.com Free request holds the rate-limit gate.
- Reject successful JSON responses containing duplicate object keys, including nested duplicates, as malformed.
- Report timeouts while reading response bodies as timeouts, including when the HTTP client wraps the underlying timeout.
- Omit response bodies from `HttpResponse` debug output; the status and body length remain visible.
- Declare Rust 1.88 as the minimum version targeted with all features and add an MSRV CI matrix.
- Update the provider catalogue and document usage, retention and rate-limit considerations. Applications remain responsible for reviewing current provider terms.
