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
| Country.is | `country-is` | keyless | HTTPS |
| GeoJS | `geojs` | keyless request as documented in the examples | HTTPS |

Each feature listed here is in addition to `http` when using the built-in transport. The `none` entries do not need a provider-specific feature. The table describes adapter support, not guarantees about plan entitlements, data freshness or geographic reachability.

## Normalized capabilities

This matrix describes fields the current adapter attempts to map, not all fields offered by the service or guaranteed for a particular address, plan, or database snapshot. Country, continent and region may have a code and/or a name. All lookups take an explicit `IpAddr`; IPv4/IPv6 below means the provider documentation explicitly describes both for that product. GeoJS documents IPv4 and IPv6 support at the service level; an individual endpoint result is not guaranteed. For DB-IP City Lite, coverage of both address types depends on the supplied snapshot. An accepted input is not proof that the provider has a matching record.

A dash means the adapter does not populate that category. Each listed field can nevertheless be absent or invalid; missing does not mean false. Coordinates are approximate, possibly provider fallbacks, and offsets are time-dependent. AS name, AS organization, ISP and connection organization are not interchangeable. `source.retrieved_at` is the library observation time, not the underlying dataset's update time. The mapping detail and known semantic differences are in the [field mapping](../PROVIDER_FIELD_MAPPING.md).

| Adapter and source | Documented query families | Location fields mapped | Network and classification fields mapped | Authentication, limits and provenance |
| --- | --- | --- | --- | --- |
| [IP2Location.io](https://www.ip2location.io/ip2location-documentation) | IPv4, IPv6 | country, region name, city, postal code, coordinates, UTC offset | ASN, AS name, provider-defined proxy indicator | Keyless; 1,000/day documented. Provider documents a Free/Starter composite proxy indicator but the exact keyless detection scope is unconfirmed. Verify terms and data rights. |
| [IPinfo Lite API](https://ipinfo.io/developers/lite-api) | IPv4, IPv6 | country, continent | ASN, AS name and AS domain | Bearer token; Lite data [licence and attribution](https://community.ipinfo.io/t/ipinfo-lite-faq/6768) apply. The provider describes [Lite as its own dataset](https://ipinfo.io/lite). |
| [2ip.ua Geo-IP](https://2ip.ua/ru/api/our-api) | IPv4, IPv6 | country, region name, city, coordinates; selected English, Russian or Ukrainian labels | — | Keyless adapter; provider documents two free Geo-IP calls per day per source IPv4 address or IPv6 /64 network. Geo-IP uses 2IP's own data; Provider-IP and Proxy-IP are separate calls and are not used. |
| [2ip.io](https://2ip.io/ip-geolocation-api/) | IPv4, IPv6 | country, city, coordinates, IANA time zone | ASN, AS name, hosting indicator | Query token; [free limit](https://2ip.io/free/) and [terms](https://2ip.io/terms/) apply. Dataset provenance not established here. |
| [ipwhois.io](https://ipwhois.io/documentation) | IPv4, IPv6 | continent, country, region, city, postal code, coordinates, IANA time zone and UTC offset | ASN, connection organization, ISP and connection domain | Keyless free endpoint, 1,000/day per client IP; security data is not mapped. Provider describes aggregation from multiple sources without identifying all upstream datasets. |
| [ipapi.co](https://ipapi.co/api/) | IPv4, IPv6 | continent code, country, region, city, postal code, coordinates, IANA time zone and UTC offset | ASN and organization | Query key optional in adapter; provider describes a [limited free trial](https://ipapi.co/pricing/). Account entitlement, access and dataset provenance remain to be confirmed. |
| [ip-api.com Free / Pro](https://ip-api.com/docs/api:json) | IPv4, IPv6 | continent, country, region, city, district, postal code, coordinates, IANA time zone and UTC offset | ASN, AS name and organization, ISP, organization, mobile, hosting and composite proxy/VPN/Tor | Free: keyless HTTP, 45/minute per IP, non-commercial terms; Pro: keyed HTTPS. [Terms](https://ip-api.com/docs/legal) and plan limits apply. Dataset provenance not established here. |
| [IPGeolocation.io v3](https://ipgeolocation.io/documentation/ip-location-api.html) | IPv4, IPv6 | continent, country, region, city, district, postal code, coordinates, IANA time zone and current UTC offset | ASN, AS organization and domain, company organization and domain | Query API key; response fields and [limits](https://ipgeolocation.io/pricing.html) depend on plan. Security fields are not requested. Dataset provenance not established here. |
| [DaData city-by-IP](https://dadata.ru/api/iplocate/) | IPv4, IPv6 | country, region, city, postal code, coordinates | — | Token header; documented service targets IP addresses in Russia. Up to 10,000 free requests/day plus connection and rate limits. Dataset provenance not established here. |
| [Country.is](https://country.is/) | IPv4, IPv6 | country code | — | Keyless; 10 requests/second per source IP documented. Explicit-IP lookups use MaxMind country data according to the project's source; see [research and data rights](../PROVIDERS.md#country-only-apis-research-snapshot-2026-12-29). |
| [GeoJS Country](https://www.geojs.io/docs/v1/endpoints/country/) | IPv4, IPv6 (documented at service level) | country code and English name | — | Keyless examples; provider says no current rate limit, while [terms](https://www.geojs.io/tos/) permit throttling. [GeoJS](https://www.geojs.io/) attributes its GeoIP data to MaxMind GeoLite. Commercial and data rights remain to be confirmed. |
| [DB-IP City Lite MMDB](https://db-ip.com/db/format/ip-to-city-lite/mmdb.html) | Snapshot coverage not independently confirmed | continent, country, region name, city, coordinates | — | Application-provided local file; no request or key. DB-IP describes its Lite data as a reduced-coverage subset, [updated monthly and subject to CC BY 4.0](https://db-ip.com/db/lite.php). |
| [IPinfo Lite MMDB](https://ipinfo.io/developers/ipinfo-lite-database) | IPv4, IPv6, subject to supplied snapshot | continent, country | ASN, AS name and AS domain | Application-provided local file; no request or key. [Lite licence and attribution](https://ipinfo.io/lite) apply. |

Country, city and network information are provider observations rather than proof of a user's physical location or the path used by a connection. Known plans and quotas are snapshots; applications must check current terms, intended use and data rights. This matrix is based on documentation and source review; it does not establish geographic reachability, actual account entitlements or current live response behavior. See the [local databases guide](local-databases.md) for file handling and update semantics.

### Reduced responses

The following describes the request made by each adapter, separately from any other response formats the service may offer. Filtering fields after downloading a response is not a reduced network response. “Not verified” refers to service capabilities beyond the endpoint used by the adapter, not to the adapter's source code.

| Adapter | Response requested by this adapter | Other reduced service responses |
| --- | --- | --- |
| IP2Location.io | Default keyless JSON, without a field-selection parameter. | Not verified. |
| IPinfo Lite API | The dedicated Lite endpoint, which returns a limited country/continent and ASN schema; no per-field selection. | Other service-side reduction options not verified. |
| 2ip.ua Geo-IP | Geo-IP JSON, without a field-selection parameter. | Not verified; Provider-IP and Proxy-IP are separate services, not subsets of the same request. |
| 2ip.io | Geolocation JSON, without a field-selection parameter. | Not verified. |
| ipwhois.io | Free lookup JSON, without a field-selection parameter. | Not verified. |
| ipapi.co | JSON endpoint, without a field-selection parameter. | Not verified. |
| ip-api.com Free / Pro | Both requests explicitly set the documented `fields` parameter to the adapter's selected fields. | The provider allows field selection; requested fields remain subject to its plan and response. |
| IPGeolocation.io v3 | Default IP-geolocation JSON, without a field-selection parameter. | Not verified. |
| DaData city-by-IP | City-by-IP response, without a field-selection parameter. | Not verified. |
| Country.is | Its compact country-only endpoint, without a field-selection parameter. | Other service-side reduction options not verified. |
| GeoJS Country | The dedicated country JSON endpoint, without a field-selection parameter. | The [country API](https://www.geojs.io/docs/v1/endpoints/country/) also documents plain-text code and name endpoints; the adapter does not use them. |
| DB-IP City Lite MMDB | Local lookup; no network response or service-side field selection. | Not applicable to this file adapter. |
| IPinfo Lite MMDB | Local lookup; no network response or service-side field selection. | Not applicable to this file adapter. |

## Official documentation cross-check (2026-12-12)

The following review compares the documented interfaces and plan descriptions with the adapters. It is not a live authentication or availability test, a legal determination, or a guarantee of geographic reachability. Field availability and quotas can change; consult the provider's current terms for the actual use case.

| Provider | Documented interface and examples relevant to the adapter | Plan, terms and verification limits |
| --- | --- | --- |
| [IP2Location.io](https://www.ip2location.io/ip2location-documentation) | HTTPS JSON, keyless IP lookup; examples include country, city, coordinates, UTC offset, ASN and a provider-defined proxy flag. The provider also supports keys, which this adapter does not. | The provider documents 1,000 keyless queries daily and a separate keyed Free plan. Its [pricing page](https://www.ip2location.io/pricing) requires visible and prominent attribution for both keyless use and the keyed Free plan. The provider’s [API terms](https://www.ip2location.io/terms-of-service) describe a 30-day cache limit; verify their applicability to the intended keyless use. |
| [IPinfo Lite](https://ipinfo.io/developers/lite-api) | HTTPS Lite endpoint; IP, country, continent, ASN, AS name and domain. [Bearer authentication](https://ipinfo.io/developers) is supported. | Free authenticated Lite requests are advertised without a daily or monthly quota; the provider's [FAQ](https://community.ipinfo.io/t/ipinfo-lite-faq/6768) states CC BY-SA 4.0 and attribution for Lite API data. |
| [2ip.ua](https://2ip.ua/ru/api/our-api) | HTTPS Geo-IP JSON examples cover IPv4 and IPv6, translated country, region and city names, and coordinates. | The documentation offers two free keyless Geo-IP requests per day per source IPv4 address or IPv6 /64 network and describes paid API keys; this adapter supports only the keyless form. A separate API licence or terms page was not located during this review; confirm applicable conditions with the provider. |
| [2ip.io](https://2ip.io/api-docs/) | HTTPS geolocation JSON with a query token; documented fields include IP, city, country code, coordinates, time zone and ASN. | The [free offer](https://2ip.io/free/) advertises 10,000 geolocation requests monthly; the API documentation states 3 requests per second per source IP for free tokens. The [terms](https://2ip.io/terms/) prohibit automated access outside the approved API. |
| [ipwhois.io](https://ipwhois.io/documentation) | Free HTTPS endpoint without a token; examples include location, connection ASN and time zone. Security data is not part of this adapter. | The provider states 1,000 free requests daily per client IP and says commercial use is allowed. Its [terms](https://ipwhois.io/terms) also restrict redistribution and discuss registration; verify their application to the chosen use. |
| [ipapi.co](https://ipapi.co/api/) | HTTPS JSON, optionally authenticated by query key; documented values include location, UTC offset, ASN and organization. | The [pricing page](https://ipapi.co/pricing/) describes a limited-time free trial for testing rather than production, and may apply further restrictions; successful anonymous or keyed access was not reverified here. |
| [ip-api.com](https://ip-api.com/docs/api:json) | Free JSON uses keyless HTTP; Pro uses HTTPS with a query key. The adapter requests location, time zone, network data and the combined proxy/VPN/Tor flag. | Free is limited to 45 requests per minute per IP and is restricted by [terms](https://ip-api.com/docs/legal) to non-commercial use; Pro has separate terms. The application must respect rate-limit headers and shared-IP usage. |
| [IPGeolocation.io](https://ipgeolocation.io/documentation/ip-location-api.html) | HTTPS v3 JSON with `apiKey` query parameter; free examples include location, time zone and basic ASN fields. | The [pricing page](https://ipgeolocation.io/pricing.html) advertises 1,000 free credits per day; plan-specific fields and [terms](https://ipgeolocation.io/tos.html) apply. Keyed access was not tested. |
| [DaData](https://dadata.ru/api/iplocate/) | HTTPS city-by-IP lookup for addresses in Russia; `Authorization: Token` and optional Russian/English language. Documented data include city, region, country and coordinates. | Registration and a key are required. The provider documents up to 10,000 free requests daily and additional request/connection rate limits; review its [offer and documents](https://dadata.ru/docs/). Keyed access was not tested. |

## Country-only lookups

Each lookup sends one HTTPS GET for the supplied IPv4 or IPv6 address. Both adapters require the returned IP to parse and match the requested address, and both reject response bodies over 64 KiB. Each result records the named provider and the time the crate retrieved the response. The underlying data update time is unknown. A country result is approximate. Country.is documents MaxMind GeoLite2 for explicit-IP lookups, and [GeoJS](https://www.geojs.io/) attributes its GeoIP data to MaxMind GeoLite; agreement does not establish independent corroboration. Their database editions and update times have not been verified to match.

Use the corresponding feature and construct `ip_insight_rs::online::CountryIs` or `ip_insight_rs::online::GeoJs` with `new(&transport)` to use the common `Provider` interface. Alternatively call `ip_insight_rs::country_is::lookup` or `ip_insight_rs::geojs::lookup` directly. For the built-in transport add `http` separately. The application initiates each lookup and controls any retries or selection of another provider. See the [integration guide](integration.md#select-a-source-explicitly).

### Country.is

Enable `country-is`. The adapter uses `GET https://api.country.is/{ip}` and reports the validated two-letter country code when supplied. A null, empty or absent country produces a successful response with no country. HTTP 404 returns `Error::NotFound`. Other non-success statuses, including 429 and 5xx, return `Error::HttpStatus(status)`.

Country.is describes the hosted API as keyless and free for commercial use and documents an infrastructure limit of 10 requests per second per source IP. Verify applicable data rights, storage, redistribution and attribution requirements for your use. [Country.is usage and FAQ](https://country.is/), [OpenAPI](https://api.country.is/openapi.json).

### GeoJS

Enable `geojs`. The adapter uses `GET https://get.geojs.io/v1/ip/country/{ip}.json` and preserves the validated two-letter country code and English country name independently when available. Empty strings are treated as missing. All non-success statuses, including 404 and 429, return `Error::HttpStatus(status)`.

GeoJS examples show keyless requests. The reviewed documentation gives no formal authentication policy. The general docs describe no current rate limit, and the terms reserve the right to throttle or block excessive traffic. Confirm commercial use, data rights, storage, redistribution and attribution for your use. GeoJS's privacy policy describes Cloudflare handling and error logging. [Country endpoint](https://www.geojs.io/docs/v1/endpoints/country/), [general documentation](https://www.geojs.io/docs/general/), [terms](https://www.geojs.io/tos/), [privacy policy](https://www.geojs.io/privacy/).

These adapter descriptions draw on provider documentation and the crate source. Country-level reachability has not been established. See the [research catalogue](../PROVIDERS.md#country-only-apis-research-snapshot-2026-12-29) for individual request results, source and privacy details.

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

The provider receives both the connection's source IP address and the requested IP address. The provider requires visible and prominent attribution when using its keyless API; see its [pricing FAQ](https://www.ip2location.io/pricing) for the required statement. Review current [IP2Location.io documentation](https://www.ip2location.io/ip2location-documentation), [API terms](https://www.ip2location.io/terms-of-service) and quotas before use. The API terms describe a 30-day limit on cached data; verify their applicability to keyless usage. The provider currently documents the Free/Starter flag as a composite covering public proxies, web proxies and Tor exits; it does not specify the exact keyless scope here. A true value does not identify which category matched or prove a conventional proxy, and false does not prove that a VPN or Tor is absent.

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

The 2ip.ua Geo-IP adapter performs one explicit lookup for the given IPv4 or IPv6 address. Enable the `http` feature to use the built-in synchronous HTTPS transport, or provide a custom transport. The provider currently documents two free Geo-IP requests per IPv4 source or IPv6 /64 per day. The adapter does not automatically retry, switch providers or call the separate Provider-IP and Proxy-IP endpoints.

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
