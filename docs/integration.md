# Integration guide

## Select a source explicitly

`Provider` exposes `lookup(IpAddr) -> Result<IpInsight, LookupError>` for both online and local sources. The application selects one source and decides whether to retry, use a different source or access the network. The crate does not merge results or perform implicit fallback.

Existing `RemoteService` variants are used with `RemoteProvider`, which borrows the transport and any key supplied by the application.

~~~rust
use ip_insight_rs::provider::{Provider, RemoteProvider, RemoteService};
use ip_insight_rs::transport::UreqTransport;
use std::net::IpAddr;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let transport = UreqTransport::default();
    let source = RemoteProvider::new(&transport, RemoteService::Ip2Location);
    let ip: IpAddr = "8.8.8.8".parse()?;
    let result = source.lookup(ip)?;
    println!("{}: {}", result.source.provider, result.ip);
    Ok(())
}
~~~

This example requires `http` and makes an external request when run. For a network-free version using a synthetic response, see [custom_transport.rs](../examples/custom_transport.rs). Local sources use the same trait. See [local databases](local-databases.md).

Enable `country-is` for `ip_insight_rs::online::CountryIs::new(&transport)` and `geojs` for `ip_insight_rs::online::GeoJs::new(&transport)`. These types borrow the transport and implement `Provider` directly. This preserves exhaustiveness for existing `RemoteService` matches. Application code using `Provider`, including `&dyn Provider`, can use either type alongside `RemoteProvider` and local sources. The same adapters also expose the direct `ip_insight_rs::country_is::lookup` and `ip_insight_rs::geojs::lookup` functions. Add `http` if you use `UreqTransport`.

## Credentials

The application can assign keys directly or call `ProviderCredentials::from_env()` explicitly. Constructing a provider does not read the environment. `from_env()` reads all documented variables once, returns `None` for missing values, and returns an error naming a variable if its value is not valid Unicode. The selected adapter validates its key when called.

| Provider | Environment variable | Documented transport method |
| --- | --- | --- |
| DaData | `IP_INSIGHT_DADATA_KEY` | Authorization header with the `Token` scheme |
| IPGeolocation.io | `IP_INSIGHT_IPGEOLOCATION_IO_KEY` | `apiKey` query parameter |
| IPinfo Lite | `IP_INSIGHT_IPINFO_LITE_TOKEN` | Bearer authorization header |
| 2ip.io | `IP_INSIGHT_TWOIP_IO_TOKEN` | `token` query parameter |
| ipapi.co | `IP_INSIGHT_IPAPI_CO_KEY` | Optional `key` query parameter |
| ip-api.com Pro | `IP_INSIGHT_IP_API_COM_KEY` | `key` query parameter |

Query credentials may be recorded by the provider, intermediaries and network logs; `ureq` TRACE logging is not redacted. Keep keys out of logs and source control. Environment variables are process-wide; direct configuration gives the application more control over storage and lifetime.

## Interpreting results and errors

A result describes a single source and requested IP. Formatting a successful result can expose the queried IP and provider-supplied fields, so applications should treat those values as potentially sensitive when logging. `Option::None` means the source did not supply a usable value; it is not the same as `Some(false)`. A nonempty `issues` list identifies invalid or conflicting optional fields without including raw provider data. Country and city are approximate. See the [response contract](../RESPONSE_CONTRACT.md).

Direct online lookups return `transport::Error`. Through `Provider`, the online adapters wrap remote failures in `LookupError::Remote` and map a provider's `Error::NotFound` to `LookupError::NotFound`. Local adapters also use `LookupError` for file, format, database-type and missing-record failures. Treat rate limits, credentials and transient failures separately according to application policy.

The built-in transport blocks the calling thread, uses a 10-second global network-operation timeout, disables redirects and limits response bodies to 64 KiB after decompression. The timeout covers the HTTP operation, including reading the body, but does not interrupt arbitrary application code. ip-api.com Free is an explicit exception to HTTPS-only transport: it uses HTTP and holds a process-local rate-limit gate until response headers arrive. A concurrent Free lookup returns `TransportError::RateLimited` immediately instead of waiting for that gate; the same error also reports an active provider cooldown. The application remains responsible for provider quotas and for coordinating other processes.

## Custom transports

Implement `Transport::get` for ordinary GET requests. Authenticated methods have separate defaults that return `AuthenticationUnsupported`; a custom transport must explicitly implement the method needed by the selected provider. ip-api.com Free likewise requires explicit `get_ip_api_free` support and its documented rate-limit behavior. Implementations must bound time and response size, avoid redirects and retries, and protect secrets. The crate checks the body size again during decoding, but a custom transport must stop reading at the limit rather than allocate an unbounded response first.

The returned structure has public, mutable fields. Its source, IP and timestamp describe the observation as reported by the adapter; they do not prove the provenance of a response or the network path used. Keep trusted transport selection and response handling under application control. The application is also responsible for associating results with its own request and connection state, deciding whether a late result is still usable, consent and caching. The synchronous provider interface does not expose a cancellation operation.

The built-in transport does not expose a documented choice of network interface. If the application needs a request to use a particular network path, provide a transport that does so and verify that path independently; the geolocation result alone does not establish routing behavior.
