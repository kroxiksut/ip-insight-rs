# IP information provider candidates

This is a research list, not a list of implemented or recommended providers. Information was reviewed on 2026-12-08 and can change. Check current documentation, terms, data licences, attribution requirements and pricing before implementing or using a provider. The library must not contact a provider without the consuming application's decision.

The country from which a service can be reached is distinct from the country associated with a queried IP address. Availability from individual countries and networks has not been tested for any entry below. Geolocation is approximate, and data fields vary by plan.

| Provider | Access and available information | Free access and conditions | Sources |
| --- | --- | --- | --- |
| 2ip.ru | IP or domain information on a web page. The lookup form presents a CAPTCHA; automated HTML extraction and its terms remain unverified. | Unknown for automated page access. | [IP lookup](https://2ip.ru/whois/) |
| 2ip.io | HTTPS API, JSON; location, time zone and ASN among other data. | Token required; documentation states 3 requests per second per source IP for free tokens. The free offer is subject to its own terms. A relationship with 2ip.ru's service has not been established here. | [API documentation](https://2ip.io/ru/api-docs/), [free offer](https://2ip.io/ru/free/) |
| 2ip.ua | HTTP/HTTPS API, JSON or XML; separate geolocation, provider and other services. | Two free requests per day from one IP for each specified service; review the other terms. | [API information](https://2ip.ua/ru/api/our-api) |
| IP2Location.io | HTTPS API, JSON or XML; country, region, city, coordinates, time zone and ASN, depending on plan. | Documentation states up to 1,000 requests per day without a key, or 50,000 per month with a free key. The free plan requires attribution; verify terms for keyless use. | [API documentation](https://www.ip2location.io/ip2location-documentation), [pricing](https://www.ip2location.io/pricing) |
| ipwhois.io | HTTPS API, JSON and other formats; geographic, time zone and network fields vary by plan. | The provider states 1,000 requests per day without a token on the free plan, with commercial use allowed; verify current terms. | [API documentation](https://ipwhois.io/documentation), [provider FAQ](https://ipwhois.io/), [terms](https://ipwhois.io/terms) |
| IPinfo Lite | HTTPS API, JSON; country, continent, ASN and organization, without city-level location in Lite. | Free account token required; unlimited authenticated Lite requests are advertised. Attribution and applicable data licence conditions must be reviewed. | [Lite API](https://ipinfo.io/developers/lite-api), [Lite FAQ and licensing](https://community.ipinfo.io/t/ipinfo-lite-faq/6768) |
| ipapi.co | HTTPS API; location, time zone, ASN and other fields. | The free offer is a time-limited trial for testing, not production deployment. | [API documentation](https://ipapi.co/api/), [pricing](https://ipapi.co/pricing/) |
| ip-api.com | JSON API; location and network fields. | The free endpoint is HTTP only, limited to 45 requests per minute and restricted to non-commercial use. HTTPS and commercial use require Pro. | [JSON API](https://ip-api.com/docs/api:json), [terms](https://ip-api.com/docs/legal) |

## Regional availability

No country-level availability claims have been verified. A later check should record the date and time, country, network or ASN, IPv4/IPv6, endpoint, DNS and TLS outcomes, HTTP status, and whether a valid response was obtained. A result describes that particular connection at that time, not an entire country. Keep credentials and personal IP addresses out of published results, use a public test address, and respect provider limits and terms. A TLS success alone does not establish that the API works; authentication, quota or provider-side policy may still prevent a usable response.

A small number of checks from authorized machines in relevant countries can establish initial evidence. RIPE Atlas can help investigate DNS and TLS reachability, but its user-defined HTTP measurements are limited to Atlas anchors and therefore do not generally verify a provider's API response: [RIPE Atlas measurement documentation](https://atlas.ripe.net/docs/getting-started/user-defined-measurements/).
