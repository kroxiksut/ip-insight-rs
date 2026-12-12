# Implemented online providers

This guide describes the adapters currently in the crate. Provider terms, plans and endpoints may change; check the linked primary documentation before use. The application selects the provider and initiates each request.

## Adapter overview

| Provider | Feature | Authentication | Request |
| --- | --- | --- | --- |
| IP2Location.io | none | keyless | HTTPS |
| IPinfo Lite | none | bearer token | HTTPS |
| 2ip.ua Geo-IP | none | keyless | HTTPS |
| 2ip.io | `twoip-io` | query token | HTTPS |
| ipwhois.io | `ipwhois-io` | keyless | HTTPS |
| ipapi.co | `ipapi-co` | optional query key | HTTPS |
| ip-api.com Free / Pro | `ip-api-com` | Free: keyless; Pro: query key | Free: HTTP; Pro: HTTPS |
| IPGeolocation.io | `ipgeolocation-io` | query key | HTTPS |
| DaData | `dadata` | Token authorization header | HTTPS |

Each feature listed here is in addition to `http` when using the built-in transport. The `none` entries do not need a provider-specific feature. The table describes adapter support, not guarantees about plan entitlements, data freshness or geographic reachability.

## Official documentation cross-check (2026-12-12)

The following review compares the documented interfaces and plan descriptions with the adapters. It is not a live authentication or availability test, a legal determination, or a guarantee of geographic reachability. Field availability and quotas can change; consult the provider's current terms for the actual use case.

| Provider | Documented interface and examples relevant to the adapter | Plan, terms and verification limits |
| --- | --- | --- |
| [IP2Location.io](https://www.ip2location.io/ip2location-documentation) | HTTPS JSON, keyless IP lookup; examples include country, city, coordinates, UTC offset, ASN and open-proxy flag. The provider also supports keys, which this adapter does not. | The provider documents 1,000 keyless queries daily and a separate keyed Free plan. Its [pricing page](https://www.ip2location.io/pricing) requires attribution for the keyed Free plan. The provider’s [API terms](https://www.ip2location.io/terms-of-service) describe a 30-day cache limit; verify their applicability to the intended keyless use. |
| [IPinfo Lite](https://ipinfo.io/developers/lite-api) | HTTPS Lite endpoint; IP, country, continent, ASN, AS name and domain. [Bearer authentication](https://ipinfo.io/developers) is supported. | Free authenticated Lite requests are advertised without a daily or monthly quota; the provider's [FAQ](https://community.ipinfo.io/t/ipinfo-lite-faq/6768) states CC BY-SA 4.0 and attribution for Lite API data. |
| [2ip.ua](https://2ip.ua/ru/api/our-api) | HTTPS Geo-IP JSON examples cover IPv4 and IPv6, translated country, region and city names, and coordinates. | The documentation offers two free requests per source IP per day for each API and describes paid API keys; this adapter supports only the keyless form. A separate API licence or terms page was not located during this review; confirm applicable conditions with the provider. |
| [2ip.io](https://2ip.io/api-docs/) | HTTPS geolocation JSON with a query token; documented fields include IP, city, country code, coordinates, time zone and ASN. | The [free offer](https://2ip.io/free/) advertises 10,000 geolocation requests monthly; the API documentation states 3 requests per second per source IP for free tokens. The [terms](https://2ip.io/terms/) prohibit automated access outside the approved API. |
| [ipwhois.io](https://ipwhois.io/documentation) | Free HTTPS endpoint without a token; examples include location, connection ASN and time zone. Security data is not part of this adapter. | The provider states 1,000 free requests daily per client IP and says commercial use is allowed. Its [terms](https://ipwhois.io/terms) also restrict redistribution and discuss registration; verify their application to the chosen use. |
| [ipapi.co](https://ipapi.co/api/) | HTTPS JSON, optionally authenticated by query key; documented values include location, UTC offset, ASN and organization. | The [pricing page](https://ipapi.co/pricing/) describes a limited-time free trial for testing rather than production, and may apply further restrictions; successful anonymous or keyed access was not reverified here. |
| [ip-api.com](https://ip-api.com/docs/api:json) | Free JSON uses keyless HTTP; Pro uses HTTPS with a query key. The adapter requests location, time zone, network data and the combined proxy/VPN/Tor flag. | Free is limited to 45 requests per minute per IP and is restricted by [terms](https://ip-api.com/docs/legal) to non-commercial use; Pro has separate terms. The application must respect rate-limit headers and shared-IP usage. |
| [IPGeolocation.io](https://ipgeolocation.io/documentation/ip-location-api.html) | HTTPS v3 JSON with `apiKey` query parameter; free examples include location, time zone and basic ASN fields. | The [pricing page](https://ipgeolocation.io/pricing.html) advertises 1,000 free credits per day; plan-specific fields and [terms](https://ipgeolocation.io/tos.html) apply. Keyed access was not tested. |
| [DaData](https://dadata.ru/api/iplocate/) | HTTPS city-by-IP lookup for addresses in Russia; `Authorization: Token` and optional Russian/English language. Documented data include city, region, country and coordinates. | Registration and a key are required. The provider documents up to 10,000 free requests daily and additional request/connection rate limits; review its [offer and documents](https://dadata.ru/docs/). Keyed access was not tested. |

## IP2Location.io

The IP2Location.io adapter performs one explicit lookup for the given IPv4 or IPv6 address. Enable the `http` feature to use the built-in synchronous HTTPS transport, or implement `ip2location::Transport` to control how the request is sent. The built-in transport has a 10-second global timeout, does not follow redirects, and limits response bodies to 64 KiB. It blocks the calling thread. No requests are made merely by adding the dependency. The initial adapter supports the keyless endpoint only; API-key authentication and provider fallbacks are not implemented.

```rust
use ip_insight_rs::ip2location::{lookup, UreqTransport};
use std::net::IpAddr;

fn example(ip: IpAddr) -> Result<(), Box<dyn std::error::Error>> {
    let result = lookup(&UreqTransport::default(), ip)?;
    println!("{result:?}");
    Ok(())
}
```

The provider receives both the connection's source IP address and the requested IP address. Review current [IP2Location.io documentation](https://www.ip2location.io/ip2location-documentation), [API terms](https://www.ip2location.io/terms-of-service), quotas and attribution requirements before use. The API terms describe a 30-day limit on cached data; verify their applicability to keyless usage. Its free proxy field detects open proxies only; it is not a negative VPN or Tor determination.

## IPinfo Lite

IPinfo Lite requires a user-provided access token. The adapter sends it in the HTTPS Authorization header, not in the URL. A custom transport must implement authenticated requests; otherwise the call returns an error. Enable the `http` feature to use the built-in synchronous transport. No lookup is made until the application explicitly calls `lookup`.

```rust
use ip_insight_rs::ipinfo_lite::{lookup, UreqTransport};
use std::net::IpAddr;

fn example(ip: IpAddr, token: &str) -> Result<(), Box<dyn std::error::Error>> {
    let result = lookup(&UreqTransport::default(), ip, token)?;
    println!("{result:?}");
    Ok(())
}
```

Keep the token out of source code and logs. Review the [IPinfo Lite API](https://ipinfo.io/developers/lite-api) and its [attribution and data licence requirements](https://community.ipinfo.io/t/ipinfo-lite-faq/6768) before use. Lite provides country and ASN data, not city-level location.

## 2ip.ua Geo-IP

The 2ip.ua Geo-IP adapter performs one explicit lookup for the given IPv4 or IPv6 address. Enable the `http` feature to use the built-in synchronous HTTPS transport, or provide a custom transport. The provider currently documents a limit of two free Geo-IP requests per source IP per day. The adapter does not automatically retry, switch providers or call the separate Provider-IP and Proxy-IP endpoints.

```rust
use ip_insight_rs::twoip_ua::{lookup_in, Language, UreqTransport};
use std::net::IpAddr;

fn example(ip: IpAddr) -> Result<(), Box<dyn std::error::Error>> {
    let result = lookup_in(&UreqTransport::default(), ip, Language::Russian)?;
    println!("{result:?}");
    Ok(())
}
```

`lookup` uses English labels; `lookup_in` also supports Russian and Ukrainian. If the selected translation is missing, that label stays absent rather than falling back to another language. The current common response stores one selected translation per field. Review the [provider documentation](https://2ip.ua/ru/api/our-api) and terms before use; each request discloses the connection's source IP and the queried IP to the provider.

## 2ip.io

The 2ip.io geolocation adapter requires a user-provided API token. The provider advertises 10,000 free geolocation requests monthly and documents a limit of three requests per second per source IP for free tokens; the adapter does not enforce this quota. The provider’s terms prohibit automated access outside the approved API. The provider documents the token as a URL query parameter; it cannot be kept out of the URL when using that documented method. The library does not include credentials or raw response bodies in its errors. Custom transports must explicitly support query-token authentication, enforce response and time limits, and avoid logging credentials. The built-in HTTPS transport does not follow redirects or retry.

**Credential handling:** The provider, intermediaries and network diagnostics may record the full request URL. In particular, `ureq` TRACE logging is not redacted. Avoid logging request URLs or enabling wire-level TRACE with real tokens, and use only trusted transports and proxies. Review [2ip.io API documentation](https://2ip.io/ru/api-docs/) and terms before use.

```rust
use ip_insight_rs::twoip_io::{lookup, UreqTransport};
use std::net::IpAddr;

fn example(ip: IpAddr, token: &str) -> Result<(), Box<dyn std::error::Error>> {
    let result = lookup(&UreqTransport::default(), ip, token)?;
    println!("{result:?}");
    Ok(())
}
```

Enable `twoip-io` for this provider and also `http` to use `UreqTransport`. The provider feature enables `jiff-tzdb`, which embeds an IANA snapshot for time-zone validation; ipwhois.io and ipapi.co also use this dependency for time-zone validation. A name absent from the bundled snapshot is omitted with a field issue. The snapshot can lag newer time-zone data and increases the dependency footprint when enabled.

## ipwhois.io

The ipwhois.io adapter uses the free HTTPS API for one explicit IPv4 or IPv6 lookup without a token. Enable `ipwhois-io` and, for the built-in synchronous transport, `http`. The `ipwhois-io` feature enables the bundled `jiff-tzdb` snapshot to validate IANA time-zone names; names absent from the snapshot are reported as field issues. Provider and HTTP errors are reported separately, including provider errors returned with HTTP 200.

```rust
use ip_insight_rs::ipwhois_io::{lookup, UreqTransport};
use std::net::IpAddr;

fn example(ip: IpAddr) -> Result<(), Box<dyn std::error::Error>> {
    let result = lookup(&UreqTransport::default(), ip)?;
    println!("{result:?}");
    Ok(())
}
```

The free API does not provide VPN, proxy or other security classifications, so they remain unknown. The provider describes commercial use as allowed, while its terms also restrict redistribution and discuss registration; check the terms for the intended use. The provider receives the queried address and the source address of the connection. Review the [API documentation](https://ipwhois.io/documentation) and terms before use; the provider states a limit of 1,000 free requests per day per source IP.

## ipapi.co

The ipapi.co adapter performs one HTTPS lookup for a specific IPv4 or IPv6 address. Enable `ipapi-co` and, for the built-in synchronous HTTPS transport, `http`. The `ipapi-co` feature includes the `jiff-tzdb` snapshot used to validate IANA time-zone names; names absent from the snapshot are reported as field issues. Provider errors returned with HTTP 200 are not treated as successful lookups.

```rust
use ip_insight_rs::ipapi_co::{lookup_with_key, UreqTransport};
use std::net::IpAddr;

fn example(ip: IpAddr, key: &str) -> Result<(), Box<dyn std::error::Error>> {
    let result = lookup_with_key(&UreqTransport::default(), ip, key)?;
    println!("{result:?}");
    Ok(())
}
```

`lookup` uses the limited anonymous endpoint; according to the provider, free access is a time-limited trial for testing rather than production. `lookup_with_key` uses a user-provided key for a paid plan. The provider documents transmitting the key in the URL query; the provider, intermediaries and network diagnostics may record it, and ureq TRACE logging is not redacted. Avoid logging URLs or enabling wire-level TRACE with real keys. A custom transport must explicitly implement query-key authentication. Review the [API documentation](https://ipapi.co/api/), [pricing](https://ipapi.co/pricing/) and terms before use. The provider receives the queried IP and the source IP of the connection.

## ip-api.com

Enable `ip-api-com` and the built-in transport's `http` feature to use this provider. The application explicitly chooses between Pro HTTPS with `lookup` and a user-provided key, and the free HTTP endpoint with `lookup_free`. Free use is restricted to non-commercial applications. HTTP does not protect the requested IP or the response from observation or modification. The Pro key is sent in the URL query and may be recorded by the provider, intermediaries or ureq TRACE logs. Review the [API documentation](https://ip-api.com/docs/api:json) and [provider terms](https://ip-api.com/docs/legal) before use.

```rust
use ip_insight_rs::online::ip_api_com::{lookup_free, UreqTransport};
use std::net::IpAddr;

fn example(ip: IpAddr) -> Result<(), Box<dyn std::error::Error>> {
    let result = lookup_free(&UreqTransport::default(), ip)?;
    println!("{result:?}");
    Ok(())
}
```

The built-in free transport allows one request to reach response headers at a time per process; concurrent attempts return `RateLimited` immediately. It honors the provider's `X-Rl` and `X-Ttl` headers; if limits are exhausted or headers cannot be read, it refuses further calls until the reset or a conservative cooldown. It does not retry automatically. Other processes sharing the same public IP are outside this process-local coordination; the application must coordinate them to respect the provider's limit. A custom transport must explicitly implement `get_ip_api_free` and enforce the same requirements. The provider's `proxy` field represents a combined proxy, VPN or Tor indication; individual flags remain unknown.

## IPGeolocation.io

Enable `ipgeolocation-io` and, for the built-in synchronous HTTPS transport, `http`. Supply an API key explicitly to `ipgeolocation_io::lookup` or select `RemoteService::IpGeolocationIo`. The documented v3 endpoint sends the key in the `apiKey` URL query parameter; the provider, intermediaries and network logs may record it. A custom transport must implement `get_with_api_key`. Do not log request URLs or enable ureq TRACE with real credentials.

```rust
use ip_insight_rs::ipgeolocation_io::{lookup, UreqTransport};
use std::net::IpAddr;

fn example(ip: IpAddr, key: &str) -> Result<(), Box<dyn std::error::Error>> {
    let result = lookup(&UreqTransport::default(), ip, key)?;
    println!("{result:?}");
    Ok(())
}
```

The provider's free tier supplies location, time zone and basic ASN data; additional fields depend on the plan. Consult [API documentation](https://ipgeolocation.io/documentation/ip-location-api.html), [pricing](https://ipgeolocation.io/pricing.html) and terms. The adapter does not automatically request paid security modules, retry or choose another provider.

## DaData

Enable `dadata` and optionally `http` for the built-in synchronous HTTPS transport. `dadata::lookup` takes a caller-owned API key and returns Russian labels; `lookup_in` also supports English. Alternatively, select `RemoteService::DaData` with an explicit language. The key is sent in an `Authorization: Token` header; custom transports must implement `get_with_token` and must not log secrets.

```rust
use ip_insight_rs::dadata::{lookup, UreqTransport};
use std::net::IpAddr;

fn example(ip: IpAddr, key: &str) -> Result<(), Box<dyn std::error::Error>> {
    let result = lookup(&UreqTransport::default(), ip, key)?;
    println!("{result:?}");
    Ok(())
}
```

The provider documents city lookup for IP addresses in Russia. A `location: null` response becomes `Error::NotFound` (or `LookupError::NotFound` through `Provider`), not an empty success. The response does not echo the requested IP, so its address cannot ordinarily be verified against the request. The API does not provide ASN or security classifications through this adapter. Review [the API, quotas and terms](https://dadata.ru/api/iplocate/) before use.


See [credentials and integration](integration.md), the [research catalogue](../PROVIDERS.md) and [field mapping](../PROVIDER_FIELD_MAPPING.md).
