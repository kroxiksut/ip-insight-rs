# IP information provider candidates

This research catalogue includes both implemented and candidate providers; it is not a recommendation. Online entries were checked against provider documentation on 2026-12-12; offline entries remain a 2026-12-08 research snapshot. Information can change. Check current documentation, terms, data licences, attribution requirements and pricing before implementing or using a provider. The library must not contact a provider without the consuming application's decision.

The country from which a service can be reached is distinct from the country associated with a queried IP address. Country-level reachability has not been established for the online services below. Geolocation is approximate, and data fields vary by plan.

## Online providers

| Provider | Access and available information | Free access and conditions | Sources |
| --- | --- | --- | --- |
| DaData | HTTPS city-by-IP API for Russian IP addresses; country, region, city and optionally coordinates. | Registration and API key required; provider documents up to 10,000 free requests per day. | [API documentation and limits](https://dadata.ru/api/iplocate/), [offer and documents](https://dadata.ru/docs/) |
| IPGeolocation.io | HTTPS v3 API; location, time zone and basic ASN fields. | API key required; the provider lists 1,000 free credits per day. Review applicable terms and plan restrictions. | [API documentation](https://ipgeolocation.io/documentation/ip-location-api.html), [pricing](https://ipgeolocation.io/pricing.html), [terms](https://ipgeolocation.io/tos.html) |
| 2ip.io (2ip.ru redirects to 2ip.io) | HTTPS API, JSON; location, time zone and ASN among other data. The web lookup form can present a CAPTCHA; provider terms prohibit automated access outside the approved API. | API token required; documentation states 3 requests per second per source IP for free tokens. The free page advertises 10,000 geolocation requests monthly; review current terms. A relationship with 2ip.ua has not been established. | [2ip.ru redirect](https://2ip.ru/), [IP lookup](https://2ip.ru/whois/), [API documentation](https://2ip.io/api-docs/), [free offer](https://2ip.io/free/), [terms](https://2ip.io/terms/) |
| 2ip.ua | HTTPS API, JSON or XML; separate geolocation, provider and other services. | Two free requests per day from one IP for each specified service; review the other terms. | [API information](https://2ip.ua/ru/api/our-api) |
| IP2Location.io | HTTPS API, JSON or XML; country, region, city, coordinates, time zone and ASN, depending on plan. | Documentation states up to 1,000 requests per day without a key, or 50,000 per month with a free key. The free plan requires attribution; the API terms describe a 30-day cache limit. Verify applicability to keyless use. | [API documentation](https://www.ip2location.io/ip2location-documentation), [pricing](https://www.ip2location.io/pricing), [API terms](https://www.ip2location.io/terms-of-service) |
| ipwhois.io | HTTPS API, JSON and other formats; geographic, time zone and network fields vary by plan. | The provider states 1,000 requests per day without a token on the free plan, with commercial use allowed; verify current terms. | [API documentation](https://ipwhois.io/documentation), [provider FAQ](https://ipwhois.io/), [terms](https://ipwhois.io/terms) |
| IPinfo Lite | HTTPS API, JSON; country, continent, ASN and organization, without city-level location in Lite. | Free account token required; unlimited authenticated Lite requests are advertised. Attribution and applicable data licence conditions must be reviewed. | [Lite API](https://ipinfo.io/developers/lite-api), [Lite FAQ and licensing](https://community.ipinfo.io/t/ipinfo-lite-faq/6768) |
| ipapi.co | HTTPS API; location, time zone, ASN and other fields. | The free offer is a time-limited trial for testing, not production deployment. | [API documentation](https://ipapi.co/api/), [pricing](https://ipapi.co/pricing/) |
| ip-api.com | JSON API; location and network fields. | The free endpoint is HTTP only, limited to 45 requests per minute and restricted to non-commercial use. HTTPS and commercial use require Pro. The adapter exposes both modes explicitly and requires a rate-limit-aware transport for Free. | [JSON API](https://ip-api.com/docs/api:json), [terms](https://ip-api.com/docs/legal) |

For implemented adapters and usage, see the [provider guide](docs/providers.md). For a field-by-field comparison and proposed normalized paths, see [PROVIDER_FIELD_MAPPING.md](PROVIDER_FIELD_MAPPING.md).

### Regional availability

No country-level availability claims have been verified.

On 2026-12-09, a free HTTP lookup to ip-api.com through the built-in adapter from an Ubuntu test laptop timed out. A later attempt with the configured AmneziaWG secondary route also timed out while that tunnel had no successful handshake; this does not establish whether the provider was reachable through a working tunnel. A later lookup from WSL on the primary PC succeeded through the built-in Free adapter for a public test IP. The Pro endpoint was not verified, and these observations do not establish country-level availability.

On 2026-12-09, one anonymous HTTPS lookup to ipapi.co from an Ubuntu test laptop returned HTTP 429 with `RateLimited`. A successful lookup and paid-key authentication were not verified; this observation does not establish country-level availability.

On 2026-12-09, the free ipwhois.io endpoint returned a successful JSON response for a public test IP from an Ubuntu test laptop; a second lookup through the built-in Rust HTTPS transport and adapter also succeeded. These observations describe that connection, not availability for a country.

On 2026-12-09, one HTTPS request to 2ip.io from an Ubuntu test laptop returned HTTP 401 for a synthetic invalid token. This confirms only that the endpoint responded to that request; successful authentication and lookup with a valid token were not tested.

On 2026-12-09, one 2ip.ua Geo-IP lookup from an Ubuntu test laptop ended in the built-in transport's global timeout; a separate DNS lookup resolved the hostname. The cause was not determined, and this single observation does not establish availability for a country or other networks.

A later check should record the date and time, country, network or ASN, IPv4/IPv6, endpoint, DNS and TLS outcomes, HTTP status, and whether a valid response was obtained. A result describes that particular connection at that time, not an entire country. Keep credentials and personal IP addresses out of published results, use a public test address, and respect provider limits and terms. A TLS success alone does not establish that the API works; authentication, quota or provider-side policy may still prevent a usable response.

A small number of checks from authorized machines in relevant countries can establish initial evidence. RIPE Atlas can help investigate DNS and TLS reachability, but its user-defined HTTP measurements are limited to Atlas anchors and therefore do not generally verify a provider's API response: [RIPE Atlas measurement documentation](https://atlas.ripe.net/docs/getting-started/user-defined-measurements/).

## Offline IP data providers

The application developer selects a source, obtains and supplies the database file, and determines whether the licence is compatible with their project and distribution. The crate does not bundle, download, update, relicense or implicitly choose databases. Terms can change; consult the provider's current licence for the exact edition and intended use. The common MMDB container does not imply a common record schema or licence.

| Provider and edition | Files and information | Licensing and distribution starting points | Adapter status |
| --- | --- | --- | --- |
| DB-IP IP to City Lite | MMDB or CSV; country, continent, region, city and approximate coordinates. The Lite dataset has reduced coverage and accuracy. | [DB-IP Lite downloads and attribution](https://db-ip.com/db/lite.php); [licensing FAQ](https://db-ip.com/faq.php). Lite is CC BY 4.0; paid editions have separate terms. | `dbip-city` reads the City Lite MMDB file selected by the application. |
| DB-IP Country Lite and ASN Lite | Separate MMDB or CSV files containing country or autonomous-system information. | [DB-IP Lite downloads](https://db-ip.com/db/lite.php). | Candidate; City adapter must not be used for other editions. |
| IPinfo Lite | MMDB, CSV and other formats; country, continent and ASN, organization and domain. | [IPinfo Lite database and licence](https://ipinfo.io/developers/ipinfo-lite-database). The provider describes CC BY-SA 4.0 and attribution. | `ipinfo-lite-mmdb` reads the current Lite MMDB schema; it differs from DB-IP and from the legacy Country + ASN schema. |
| MaxMind GeoLite | Separate local MMDB datasets including City, Country and ASN. Account and licence key are used for downloads. | [GeoLite EULA](https://www.maxmind.com/en/geolite/eula); [licence keys](https://support.maxmind.com/knowledge-base/articles/using-maxmind-license-keys). Review redistribution and other terms for the specific use. | Candidate; not currently implemented. |
| IP2Location LITE | Separate BIN, CSV and, for listed editions, MMDB datasets covering location, ASN or proxy information. | [LITE licences](https://www.ip2location.com/lite-terms); [LITE FAQ](https://lite.ip2location.com/faq). Some specifically identified editions use CC BY-SA 4.0; others use the provider's LITE agreement. | Candidate; check edition, schema and licence independently. |

### Local database semantics

`DbIpCity::open` and `IpinfoLite::open` read an uncompressed MMDB file selected by the application, up to 256 MiB into memory, and perform subsequent lookups without network access. The database is a snapshot: replace it explicitly and reopen the provider when the application chooses to use a newer snapshot. Each adapter provides `database_build_time()`, which exposes the database's metadata timestamp; it is not evidence that every record was updated then. The DB-IP response omits fields the City Lite schema does not supply, including ASN and VPN classifications; names use the English label where present. IPinfo Lite includes country and ASN but not city or VPN flags. IPinfo cautions that database type metadata is not a stable interface; the adapter accepts known current Lite and sample identifiers and may need an update if the provider changes them.

The `Provider` trait exposes the same lookup contract for local and online adapters, and applications can implement it for their own sources, including HTML parsers. Missing database records and failures remain explicit; there is no silent network fallback or merging of observations from different sources.
