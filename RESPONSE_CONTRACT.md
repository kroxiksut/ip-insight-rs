# Normalized response contract 0.1

Status: implemented Rust data types and normalization in the 0.1 series; future versions may change the API. See [PROVIDER_FIELD_MAPPING.md](PROVIDER_FIELD_MAPPING.md) for field-level sources and provider-specific limitations. This contract describes one observation for one IP address from one provider, whether remote or local; it does not itself serialize, cache or combine provider results.

## Rust types

`IpInsight` contains `ip: IpAddr`, `source: Source`, `location: Location`, `network: Network`, `classification: Classification`, and `issues: Vec<FieldIssue>`. Nested types and field documentation are defined in [src/lib.rs](src/lib.rs). Strings, flags, and components are optional where a provider may omit them. Optional nested groups can be absent, and the `Location`, `Network`, and `Classification` defaults contain no claimed values. `SystemTime` represents absolute instants independently of a time zone; no particular JSON or timestamp serialization is part of version 0.1.

`LocalizedText` carries a value and an optional language tag; an unknown language is not assumed to be English. Country codes are ISO 3166-1 alpha-2 when identified as such. Region codes retain an optional code scheme because a code may be ISO 3166-2, FIPS, or unknown. City and country labels are not evidence of the person's language. The 2ip.ua Geo-IP adapter selects one documented language per lookup: English by default, or Russian or Ukrainian when requested. A missing selected translation remains absent; other translations are not retained in the current response shape.

Coordinates are approximate and must be finite and in their valid geographic ranges; the accuracy radius, if known, must be finite and nonnegative. They do not prove a device's location and may be a provider fallback. `TimeZone.iana` and `utc_offset_seconds` are independent; an offset cannot identify an IANA zone. The 2ip.io, ipwhois.io, ipapi.co, ip-api.com and IPGeolocation.io providers validate IANA names against the `jiff-tzdb` snapshot bundled with its optional feature; names absent from that snapshot are reported as field issues. An offset has an optional `offset_observed_at` because it may change over time. ASN is an unsigned 32-bit number. ISP, network organization, AS name, AS organization and their domains are distinct fields.

Each classification is the selected provider's statement under its own definitions. Missing is unknown; false is not proof of universal absence. Composite `proxy_vpn_or_tor` is distinct from individual flags. Provider documentation and coverage must accompany any adapter; a flag must not be interpreted more broadly than the provider warrants.

## Mapping and errors

When a remote response supplies an IP, the adapter validates and compares it to the requested IP. DaData normally does not echo the requested IP, so that comparison is unavailable for its documented response. A local range lookup reports the queried IP; no separate IP is inferred from the database record. Transport failures, provider-reported failures, malformed whole responses, invalid returned IPs and IP mismatches are request errors. Successful JSON responses with repeated object keys, including in nested objects, are treated as malformed because their values are ambiguous; non-success responses retain the adapter’s existing HTTP-status handling. Invalid or conflicting optional fields are omitted and produce a `FieldIssue` with a common field path and `InvalidValue` or `ConflictingValues`; an ordinarily missing field is not an issue. Issues do not include raw payloads, credentials or sensitive values. Individual adapters perform validation, while public response fields alone do not enforce these rules. The common provider interface distinguishes remote failures, local database failures and missing records.

One result has one source. No implicit follow-up requests or cross-provider merges occur. A future merge must preserve per-field provenance, observation time, conflicts and explicit consent for each external request.

## Provider examples

[tests/contract_examples.rs](tests/contract_examples.rs) constructs observations from reduced, documented examples of [2ip.io](https://2ip.io/ru/api-docs/) and [IPinfo Lite](https://ipinfo.io/developers/lite-api). The first illustrates decimal-string coordinates, a numeric ASN string and a negative hosting classification without inferring VPN status. The second illustrates an `AS`-prefixed ASN and leaves city, time zone and classifications unknown. The transformations are illustrative test code only; they are not production adapters and do not establish malformed-input handling, provider availability or any network guarantees.

## Remaining design work

Further work includes provider capabilities and classification scope, safe language/code wrappers, conditional serialization and additional adapters with failure-based tests. Exact future field names and compatibility guarantees for changes within the 0.1 series remain to be decided.
