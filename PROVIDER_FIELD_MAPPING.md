# Provider field mapping

Research snapshot: 2026-12-09. The common response types and several adapters are implemented; their API may change in future versions. These tables also retain proposed fields and historical research that are not necessarily implemented. Provider documentation, examples, plan entitlements and endpoint behavior can change. Rows describe documented fields or examples, not proof that every response or plan contains them. The original comparison did not establish country-level reachability. For endpoints, terms and later connection observations see [PROVIDERS.md](PROVIDERS.md).

## Common paths and proposed extensions

Paths below are design labels for the implemented common types or possible extensions, not a serialization schema. Unless otherwise stated, fields are optional; missing means unknown, not false. A successful response represents one provider and one requested IP. `source.provider` identifies the provider and `source.retrieved_at` is the library's observation time, not the database update time. Retain the requested IP separately and validate any returned IP against it; mismatch is an error, not silent replacement. Current-IP lookup needs a separate explicit request mode.

| Common path | Meaning and normalization |
| --- | --- |
| `ip` | IPv4 or IPv6 address, represented as an IP type. |
| `location.continent.{code,name}` | Continent code and display name, when supplied. |
| `location.country.{code,name}` | Country code and display name; validate claimed ISO 3166-1 alpha-2 codes. Preserve locale of names when known. |
| `location.region.{code,name}` | Provider's subdivision code and name. Store the code's scheme or mark it unknown; do not assume all are ISO 3166-2. |
| `location.city`, `location.district`, `location.postal_code` | Location labels and postal code as strings; preserve leading zeroes. |
| `location.coordinates.{latitude,longitude}` | Approximate degrees, validated to latitude -90..90 and longitude -180..180. An individual coordinate can be absent; do not synthesize one. |
| `location.coordinates.accuracy_radius_km` | Optional radius only where the provider explicitly defines one in compatible units; unknown is not zero. |
| `location.time_zone.iana` | An IANA zone identifier only when supplied and validated as such; it must not be inferred from a UTC offset or country. |
| `location.time_zone.utc_offset_seconds` | Signed seconds east of UTC, describing the provider's stated observation time, not an invariant of the region. Preserve observation time when known. |
| `network.asn`, `network.as_name`, `network.as_domain` | Autonomous system number (unsigned 32-bit) and AS name/domain when their semantics match; remove an `AS` prefix only after validation. |
| `network.isp`, `network.organization`, `network.domain`, `network.reverse_dns` | Distinct reported identities; an ISP, organization, network domain, AS name and AS domain are not interchangeable. |
| `classification.*` | Provider-reported indicators with explicitly documented meanings; unknown is not false and none proves a user's identity or security status. Composite indicators remain composite. |
| `country_context.*` | Optional country-level information such as currencies, country languages and calling codes. These do not describe the user's actual language or preferences. The precise shape remains open. |
| `source.*` | Provider identity, retrieval time and, if explicitly supplied, separately identified provider data/update time and relevant attribution. |

Coordinates are location estimates, not device coordinates. A provider may return a fallback city or capital without saying which, so do not mark a coordinate as city-accurate just because it exists. An endpoint may return a successful HTTP status with a logical failure; check its status before constructing a result. If a value is malformed or has unknown semantics, record an appropriate parsing/validation issue rather than inventing a value. The current contract reports invalid or conflicting optional fields as structured issues while returning the remaining usable fields; malformed whole responses remain errors.

## 2ip.io geolocation API

Source: [2ip.io API documentation](https://2ip.io/ru/api-docs/), geolocation example. JSON types below are inferred from the published example, not a complete schema or guarantee. Locale is selectable in the documentation; availability, precise definitions and behavior for missing data need verification.

| Provider field | Documented/example type and meaning | Proposed mapping or treatment |
| --- | --- | --- |
| `ip` | string; queried IP | `ip`; parse and verify. |
| `country`, `code` | strings; country name, two-letter code | `location.country.name`, `location.country.code`; validate code and locale. |
| `city` | string; city | `location.city`. |
| `lat`, `lon` | decimal strings in example | `location.coordinates.latitude`, `.longitude`; parse and validate. |
| `timezone` | string; example `Europe/Zurich` | `location.time_zone.iana` only if valid as an IANA identifier. |
| `asn.id`, `asn.name` | strings; ASN and AS name in example | `network.asn`, `network.as_name`; parse numeric ID. |
| `asn.hosting` | boolean; hosting indicator | Candidate `classification.is_hosting`; document provider-specific meaning. |
| `emoji` | string; country flag | No core mapping proposed; presentation data. |

ASN lookup, WHOIS and domains are separate endpoints and are not implied by a geolocation lookup. Do not silently call them to fill missing fields.

## IP2Location.io geolocation API

Source: [IP2Location.io API documentation](https://www.ip2location.io/ip2location-documentation). The Free example below is also subject to keyless/plan differences; check actual entitlement before implementation. JSON types are from the examples. Paid-plan fields are explicitly identified below and are not guaranteed for Free.

| Provider field | Documented/example type and meaning | Proposed mapping or treatment |
| --- | --- | --- |
| `ip` | string; queried IPv4/IPv6 | `ip`; parse and verify. |
| `country_code`, `country_name` | strings; country code and name | `location.country.code`, `.name`. |
| `region_name`, `city_name`, `zip_code` | strings; region, city, postal code | `location.region.name`, `.city`, `.postal_code`. |
| `latitude`, `longitude` | JSON numbers; coordinates | `location.coordinates.*`; documentation says capital coordinates may be returned when city is unknown. |
| `time_zone` | string; example `-07:00` | `location.time_zone.utc_offset_seconds` after strict offset parsing; not an IANA name. |
| `asn`, `as` | strings; ASN and AS name | `network.asn`, `.as_name`; parse ASN. |
| `is_proxy` | boolean; provider-defined proxy classification | Maps to `classification.proxy` with provider-specific coverage. The provider documents Free/Starter as a composite of public proxy, web proxy and Tor exit; keyless scope is not confirmed. True does not identify a category, and false does not prove the absence of VPN or Tor. |
| `isp`, `domain` | strings; Starter example | `network.isp`, `network.domain`; do not equate domain with AS domain. |
| `time_zone_info.olson`, `.gmt_offset` | IANA identifier and integer seconds; Plus example | `location.time_zone.iana`, `.utc_offset_seconds` if present and validated. Preserve offset's temporal context. |
| `as_info.as_number`, `.as_name`, `.as_domain` | strings; Security example | `network.asn`, `.as_name`, `.as_domain`; resolve any inconsistency with top-level values explicitly. |
| `mcc`, `mnc`, `mobile_brand` | strings; Plus example | Mobile-country code, mobile-network code and carrier brand are separate extension candidates; preserve leading zeroes. |
| `usage_type`, `address_type`, `as_info.as_cidr`, detailed proxy objects | provider-specific classifications/range; paid plans | Do not map without defining semantics, supported variants and provenance. |
| `error.error_code`, `error.error_message` | error object | Translate to an error, not a successful empty result; retain sanitized provider context. |

## ipwhois.io single-IP API

Source: [ipwhois.io API documentation](https://ipwhois.io/documentation). Its combined example explicitly includes fields from multiple plans: Free excludes currency and security data; exact entitlement of other fields must be checked per endpoint. Types are inferred from the published JSON example.

| Provider field | Documented/example type and meaning | Proposed mapping or treatment |
| --- | --- | --- |
| `ip`, `type` | string IP; IPv4/IPv6 type | `ip`; parse and verify; type can be derived from the parsed address, not trusted independently. |
| `success`, `message` | boolean; error message on failure | Treat `success: false` as an error even if HTTP succeeded. |
| `continent`, `continent_code` | strings | `location.continent.name`, `.code`. |
| `country`, `country_code` | strings | `location.country.name`, `.code`. |
| `region`, `region_code`, `city`, `postal` | strings | `location.region.name`, `.code`, `location.city`, `.postal_code`; retain subdivision code scheme. |
| `latitude`, `longitude` | numbers; approximate WGS84 | `location.coordinates.latitude`, `.longitude`. |
| `timezone.id`, `timezone.offset` | string IANA identifier; signed integer seconds | `location.time_zone.iana`, `.utc_offset_seconds`; validate and retain temporal context. |
| `timezone.abbr`, `.is_dst`, `.utc`, `.current_time` | abbreviation, boolean, formatted offset, local time | Optional time-zone metadata; avoid treating abbreviation as unique or provider time as data freshness. |
| `connection.asn`, `.org`, `.isp`, `.domain` | integer ASN and strings | `network.asn`, `.organization`, `.isp`, `.domain`; the organization and domain are associated with the connection, and are not assumed to describe the autonomous system itself. |
| `security.proxy`, `.vpn`, `.tor`, `.hosting`, `.relay`, `.mobile` | booleans; security data, paid | Candidate separate provider-reported classifications; honor definition and plan, missing is unknown. |
| `security.anonymous` | boolean composite of proxy, VPN or Tor | Keep as a composite indicator; cannot reconstruct the individual flags. |
| `currency.*`, `is_eu`, `calling_code`, `capital`, `borders`, `native`, `flag.*` | country context, localized names or display metadata | Optional future country context / localization; do not interpret as user's currency or language. Currency is not in Free. |

## IPinfo Lite API

Source: [IPinfo Lite schema](https://ipinfo.io/developers/lite-api). Schema requires only `ip`; other properties may be absent. This section is Lite only and does not describe the other IPinfo products.

| Provider field | Schema type and meaning | Proposed mapping or treatment |
| --- | --- | --- |
| `ip` | string | `ip`; parse and verify. |
| `country_code`, `country` | strings; ISO alpha-2 code and country name | `location.country.code`, `.name`. |
| `continent_code`, `continent` | strings | `location.continent.code`, `.name`. |
| `asn` | string such as `AS15169` | `network.asn`; validate prefix and parse the number. |
| `as_name`, `as_domain` | strings; autonomous system organization and its domain | `network.as_name`, `.as_domain`. |
| City, coordinates, time zone, ISP, proxy flags | Not present in the published Lite schema | Leave unknown; absence from Lite is not evidence that the underlying IP has no such attributes. |

## ipapi.co location API

Source: [ipapi.co API field reference](https://ipapi.co/api/) and [pricing](https://ipapi.co/pricing/). The field reference describes capabilities; free access is described as a limited trial, and per-plan availability must be checked. Some types/formats require verification against an actual authorized JSON response.

| Provider field | Documented meaning | Proposed mapping or treatment |
| --- | --- | --- |
| `ip` | IP address | `ip`; parse and verify. |
| `country`, `country_code`, `country_name` | `country` and `country_code` both describe alpha-2 codes; `country_name` is the name | `location.country.code`, `.name`; compare duplicate codes if both are present. |
| `country_code_iso3`, `continent_code` | alpha-3 country code and continent code | Optional country alpha-3 extension; `location.continent.code`. Do not replace alpha-2 with alpha-3. |
| `region`, `region_code`, `city`, `postal` | subdivision, code, city and postal code | `location.region.name`, `.code`, `location.city`, `.postal_code`; verify code scheme and response types. |
| `latitude`, `longitude`, `latlong` | coordinates; `latlong` is a comma-separated alternative | Map validated `latitude` and `longitude`; the adapter currently does not use the redundant `latlong` field. |
| `timezone`, `utc_offset` | IANA name and signed offset formatted `+HHMM`/`-HHMM` | `location.time_zone.iana`, `.utc_offset_seconds` after validation; offset is time-dependent. |
| `asn`, `org` | ASN and organization name | `network.asn`, `network.organization`; don't assume organization means AS name without stronger evidence. |
| `hostname` | hostname, optional beta add-on | Candidate `network.reverse_dns` only after confirming provenance/meaning; otherwise retain as provider-specific hostname. |
| `languages`, `currency`, `currency_name`, `country_calling_code`, `country_capital`, `country_tld`, `country_area`, `country_population`, `in_eu` | Country-level context | Optional `country_context.*`; languages refer to the country, not the person. Preserve lists and units. |

## ip-api.com JSON API

Source: [ip-api.com JSON field reference](https://ip-api.com/docs/api:json). Free endpoint is HTTP-only and restricted to non-commercial use; HTTPS and commercial use require Pro. Fields may be selected with `fields`, so omitted does not mean false or unsupported. Type descriptions below follow the field reference.

| Provider field | Type and meaning | Proposed mapping or treatment |
| --- | --- | --- |
| `status`, `message` | strings; success/fail and error | Return an error on logical failure; do not treat as an empty result. |
| `query` | string; IP used for query | `ip` when it is a valid IP and matches the requested IP; hostname lookup would require a separately defined request mode. |
| `continent`, `continentCode`, `country`, `countryCode` | strings; names and codes | `location.continent.*`, `location.country.*`. |
| `region`, `regionName`, `city`, `district`, `zip` | strings; region code/name, city, district and postal code | Map to corresponding location fields; `region` may be FIPS or ISO, so do not assert ISO scheme. |
| `lat`, `lon` | numbers | `location.coordinates.latitude`, `.longitude`. |
| `timezone`, `offset` | tz identifier string, offset integer seconds | `location.time_zone.iana`, `.utc_offset_seconds`; retain temporal context. |
| `isp`, `org` | strings | `network.isp`, `.organization`. |
| `as` | string combining AS number and organization, e.g. `AS15169 Google Inc.` | Parse validated numeric prefix to `network.asn` and `network.as_organization`; the trailing organization is not the AS name. Empty/unannounced values stay absent. |
| `asname` | string; AS name | `network.as_name`; empty may mean unannounced. |
| `reverse` | string; reverse DNS | The current adapter does not request this field because reverse lookup may delay the response. |
| `mobile`, `hosting` | booleans; mobile connection / hosting, colocated or data center | Separate candidate indicators with provider definitions, not universal facts. |
| `proxy` | boolean; proxy, VPN **or** Tor exit | Composite `classification.proxy_vpn_or_tor` candidate only; never map to individual `is_proxy`, `is_vpn`, or `is_tor`. |
| `currency` | string; national currency | Optional `country_context.currency` after validating meaning and code format. |

## 2ip.ua separate IP services

Source: [2ip.ua API field descriptions and request examples](https://2ip.ua/ru/api/our-api). Geo-IP, Provider-IP and Proxy-IP are separate requests with separate limits; no implicit enrichment. The published JSON example represents coordinates as decimal strings; the adapter also accepts JSON numbers. Other field details and live behavior should be checked against authorized fixtures.

| Endpoint and provider field | Documented meaning | Proposed mapping or treatment |
| --- | --- | --- |
| Geo: `ip`, `country_code` | IP and ISO country code | `ip`, `location.country.code`; parse and validate. |
| Geo: `country`, `country_rus`, `country_ua` | Country names in English, Russian and Ukrainian | `location.country.name` with explicit locale; preserve multiple translations only if the eventual contract supports them. |
| Geo: `region`, `region_rus`, `region_ua` | Region names in three languages | `location.region.name` with locale; no region code is documented here. |
| Geo: `city`, `city_rus`, `city_ua` | City names in three languages | `location.city` with locale. |
| Geo: `latitude`, `longitude` | Geographic coordinates | `location.coordinates.*` after type and range validation. |
| Provider: `ip`, `name_ripe`, `name_rus`, `site`, `as` | IP, IRR provider name, Russian brand, site, provider AS number | `ip`, candidate `network.isp`, `.asn`; preserve brand and site separately. Here `as` means a number, unlike IP2Location.io's `as` name. |
| Provider: `ip_range_start`, `ip_range_end`, `route`, `mask` | Provider range and route | Candidate network-range extension after format and IPv6 support are verified; don't coerce numerical ranges into CIDR blindly. |
| Proxy: `if_this_proxy_ip`, `proxy_type`, `last_seen`, `threat`, `provider` | Membership in a proxy database and related metadata | Provider-specific proxy evidence; preserve detection scope, `last_seen` units (days), source and unknown state. Not a generic VPN determination. |
| Proxy: `country_code`, `country_name`, `region_name`, `city_name`, `isp`, `domain`, `asn`, `as` | Geographic, network and AS details | Candidate matching paths after verifying exact types and data semantics. Here `as` is the AS name, unlike Provider-IP's `as`. |

## 2ip.ru HTML page

Source: [2ip.ru IP/domain lookup page](https://2ip.ru/whois/), which redirected to 2ip.io/ru/whois/ when checked on 2026-12-09. The form can present a CAPTCHA. Automated extraction permission, a stable HTML structure and actual data fields have not been verified. No field mapping is claimed. Verify the provider's terms and capture an authorized, sanitized fixture before designing an adapter; do not bypass access controls. The 2ip.io API is documented separately above; its relationship with 2ip.ua remains unverified.

## Historical design questions and ongoing verification

Some questions below have since been addressed by the current [response contract](RESPONSE_CONTRACT.md); the remainder describe research and future work.

- Specify localization: localized text plus optional language tag, requested language, and how to represent multiple translations without assigning a language when the source does not identify one.
- Decide whether malformed optional values yield a partial result with structured per-field issues or a failure; bound response size and avoid unbounded raw payload storage.
- Define the treatment of nulls, empty strings, sentinel values such as `-`, negative/overflow ASN, conflicting duplicate fields, unexpected formats, unannounced addresses and returned-IP mismatches.
- Agree on versioned classification semantics: provider-specific definitions and detection scope must accompany flags; avoid implying equivalence among different providers.
- Define coordinate fallback and temporal semantics for UTC offsets and dataset freshness; never infer a precise location from a country default.
- Validate plan-specific entitlements, terms and data licence requirements before implementing an adapter. Use sanitized offline fixtures and separately authorized low-volume live tests; geographic access remains untested.
- Model a single-provider response first. Any later multi-provider merge needs per-field provenance, observation time, conflict handling and explicit user consent to each external request.

## Country.is and GeoJS country APIs

Both adapters use explicit address lookups. The successful result describes one provider and one requested address.

| Provider and field | Common field and treatment |
| --- | --- |
| Both `ip` | Require an IPv4 or IPv6 address matching the request. An absent or invalid address returns `InvalidIp`. A different address returns `IpMismatch`. |
| Country.is `country` | `location.country.code` after ISO 3166-1 alpha-2 validation. Null, absent or empty means `location.country` is absent. There is no country name in the compact response. |
| GeoJS `country` | `location.country.code` after ISO 3166-1 alpha-2 validation. An empty string represents an unknown code. |
| GeoJS `name` | `location.country.name` with language `en` if usable. Code and name are mapped independently. `location.country` is absent if both are missing or unusable. |
| GeoJS `country_3` | The three-letter code is outside the normalized mapping. |
| Adapter metadata | `source.provider` is `country.is` or `geojs.io`, respectively. `source.retrieved_at` records the retrieval time. `source.data_updated_at` is absent. |

Malformed optional fields produce field issues and can still yield a successful observation. Remaining location, network and classification fields are unknown. Country.is extra fields and its `/info` route are outside the compact lookup. GeoJS's separate Geo endpoint is outside the adapter. That endpoint's documented ASN `64512` and organization `Unknown` represent missing data. [Country.is OpenAPI](https://api.country.is/openapi.json), [GeoJS Country API](https://www.geojs.io/docs/v1/endpoints/country/), [GeoJS Geo API](https://www.geojs.io/docs/v1/endpoints/geo/).

## Local MMDB adapters

Local files are selected by the application; the schema and data licence depend on the provider and edition. Each lookup returns the queried `IpAddr`, not a separate address inferred from the matched network. The file build timestamp is exposed separately and does not establish individual record freshness.

| Database and field | Normalized field or treatment |
| --- | --- |
| DB-IP City Lite `country.iso_code`, `country.names.en` | `location.country.code`, `.name`; names use `en` when present. |
| DB-IP City Lite `continent.code`, `continent.names.en` | `location.continent.code`, `.name`. |
| DB-IP City Lite `city.names.en`, first `subdivisions[].names.en` | `location.city`, `location.region.name`. |
| DB-IP City Lite `location.latitude`, `.longitude` | Validated approximate coordinates. ASN and classification fields remain unknown. |
| IPinfo Lite `country_code`, `country`, `continent_code`, `continent` | The same normalized country and continent fields used by the IPinfo Lite API. |
| IPinfo Lite `asn`, `as_name`, `as_domain` | `network.asn`, `.as_name`, `.as_domain`, using the API adapter's shared normalization. |

See [DB-IP City Lite schema](https://db-ip.com/db/format/ip-to-city-lite/mmdb.html) and [IPinfo Lite schema](https://ipinfo.io/developers/ipinfo-lite-database). These adapters do not interpret a different provider or edition merely because it also uses MMDB.

## IPGeolocation.io v3 API

Source: [IPGeolocation.io v3 documentation](https://ipgeolocation.io/documentation/ip-location-api.html). Fields and entitlements depend on the plan; this table maps the default response.

| Provider field | Common field and treatment |
| --- | --- |
| `ip` | `ip`; parse and verify against the request. |
| `location.continent_code`, `continent_name` | `location.continent.code`, `.name`. |
| `location.country_code2`, `country_name` | `location.country.code`, `.name`; validate ISO alpha-2. |
| `location.state_code`, `state_prov`, `city`, `district`, `zipcode` | Region code/name, city, district and postal code; keep code scheme unknown. |
| `location.latitude`, `longitude` | Validate decimal strings as geographic coordinates. |
| `time_zone.name`, `offset_with_dst` | IANA zone and current offset in seconds. `offset` is standard time and is not substituted for the current offset. |
| `asn.as_number`, `organization`, `domain` | `network.asn`, `.as_organization`, `.as_domain`. |
| `company.name`, `domain` | `network.organization`, `.domain`; paid-plan fields when supplied. |
| security fields | Not requested by this adapter; unknown rather than false. |

## DaData city-by-IP API

Source: [DaData IP geolocation documentation](https://dadata.ru/api/iplocate/) and its linked address response schema. City lookup targets IP addresses in Russia.

| Provider field | Common field and treatment |
| --- | --- |
| Requested IP | `ip`; the documented response does not echo it, so it cannot normally be cross-checked. |
| `location: null` | No matching result; return `NotFound`. |
| `location.data.country_iso_code`, `.country` | Country code and localized name; validate ISO alpha-2. |
| `location.data.region_iso_code`, `.region`, `.city`, `.postal_code` | Region code/name, city and postal code; validate the reported ISO 3166-2 code. |
| `location.data.geo_lat`, `.geo_lon` | Optional decimal-string coordinates, validated to geographic bounds. |
| ASN, ISP and security indicators | Not provided by this endpoint; remain unknown. |
