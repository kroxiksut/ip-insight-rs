//! Shared validation for normalized provider data.
use crate::transport::{Error, HttpResponse, MAX_RESPONSE_BYTES};
use serde::de::{self, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use std::fmt;
use std::net::IpAddr;

// Validate keys separately, then let serde_json construct Value as usual. Keeping
// the passes separate preserves serde_json feature-unified number semantics.
struct UniqueKeys;

impl<'de> Deserialize<'de> for UniqueKeys {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(UniqueKeysVisitor)
    }
}

struct UniqueKeysVisitor;

impl<'de> Visitor<'de> for UniqueKeysVisitor {
    type Value = UniqueKeys;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("JSON without duplicate object keys")
    }

    fn visit_bool<E: de::Error>(self, _: bool) -> Result<Self::Value, E> {
        Ok(UniqueKeys)
    }

    fn visit_i64<E: de::Error>(self, _: i64) -> Result<Self::Value, E> {
        Ok(UniqueKeys)
    }

    fn visit_u64<E: de::Error>(self, _: u64) -> Result<Self::Value, E> {
        Ok(UniqueKeys)
    }

    fn visit_f64<E: de::Error>(self, _: f64) -> Result<Self::Value, E> {
        Ok(UniqueKeys)
    }

    fn visit_str<E: de::Error>(self, _: &str) -> Result<Self::Value, E> {
        Ok(UniqueKeys)
    }

    fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
        Ok(UniqueKeys)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut values: A) -> Result<Self::Value, A::Error> {
        while values.next_element::<UniqueKeys>()?.is_some() {}
        Ok(UniqueKeys)
    }

    fn visit_map<A: MapAccess<'de>>(self, mut values: A) -> Result<Self::Value, A::Error> {
        let mut keys = std::collections::BTreeSet::new();
        while let Some(key) = values.next_key::<String>()? {
            if !keys.insert(key) {
                return Err(de::Error::custom("duplicate JSON object key"));
            }
            values.next_value::<UniqueKeys>()?;
        }
        Ok(UniqueKeys)
    }
}

pub(crate) fn decode(response: &HttpResponse) -> Result<Result<Value, serde_json::Error>, Error> {
    if response.body.len() > MAX_RESPONSE_BYTES {
        return Err(Error::ResponseTooLarge);
    }
    Ok(serde_json::from_slice::<UniqueKeys>(&response.body)
        .and_then(|_| serde_json::from_slice::<Value>(&response.body)))
}

pub(crate) fn check_ip(value: &Value, requested: IpAddr) -> Result<(), Error> {
    check_ip_field(value, requested, "ip")
}

pub(crate) fn check_ip_field(value: &Value, requested: IpAddr, field: &str) -> Result<(), Error> {
    let actual = value
        .get(field)
        .and_then(Value::as_str)
        .and_then(|v| v.parse::<IpAddr>().ok())
        .ok_or(Error::InvalidIp)?;
    if actual != requested {
        return Err(Error::IpMismatch);
    }
    Ok(())
}
pub(crate) fn valid_country(code: &str) -> bool {
    const CODES: &str = "AD AE AF AG AI AL AM AO AQ AR AS AT AU AW AX AZ BA BB BD BE BF BG BH BI BJ BL BM BN BO BQ BR BS BT BV BW BY BZ CA CC CD CF CG CH CI CK CL CM CN CO CR CU CV CW CX CY CZ DE DJ DK DM DO DZ EC EE EG EH ER ES ET FI FJ FK FM FO FR GA GB GD GE GF GG GH GI GL GM GN GP GQ GR GS GT GU GW GY HK HM HN HR HT HU ID IE IL IM IN IO IQ IR IS IT JE JM JO JP KE KG KH KI KM KN KP KR KW KY KZ LA LB LC LI LK LR LS LT LU LV LY MA MC MD ME MF MG MH MK ML MM MN MO MP MQ MR MS MT MU MV MW MX MY MZ NA NC NE NF NG NI NL NO NP NR NU NZ OM PA PE PF PG PH PK PL PM PN PR PS PT PW PY QA RE RO RS RU RW SA SB SC SD SE SG SH SI SJ SK SL SM SN SO SR SS ST SV SX SY SZ TC TD TF TG TH TJ TK TL TM TN TO TR TT TV TW TZ UA UG UM US UY UZ VA VC VE VG VI VN VU WF WS YE YT ZA ZM ZW";
    CODES.split_ascii_whitespace().any(|entry| entry == code)
}

use crate::{FieldIssue, FieldIssueKind, LocalizedText};

pub(crate) fn invalid(field: &str, issues: &mut Vec<FieldIssue>) {
    issues.push(FieldIssue {
        field: field.into(),
        kind: FieldIssueKind::InvalidValue,
    });
}
pub(crate) fn boolean(
    value: Option<&Value>,
    field: &str,
    issues: &mut Vec<FieldIssue>,
) -> Option<bool> {
    match value {
        None | Some(Value::Null) => None,
        Some(Value::Bool(v)) => Some(*v),
        Some(_) => {
            invalid(field, issues);
            None
        }
    }
}
pub(crate) fn localized(value: Option<String>) -> Option<LocalizedText> {
    value.map(|value| LocalizedText {
        value,
        language: None,
    })
}

pub(crate) fn text(
    value: Option<&Value>,
    field: &str,
    issues: &mut Vec<FieldIssue>,
) -> Option<String> {
    text_with_sentinel(value, field, issues, false)
}

pub(crate) fn text_dash_missing(
    value: Option<&Value>,
    field: &str,
    issues: &mut Vec<FieldIssue>,
) -> Option<String> {
    text_with_sentinel(value, field, issues, true)
}

fn text_with_sentinel(
    value: Option<&Value>,
    field: &str,
    issues: &mut Vec<FieldIssue>,
    dash_missing: bool,
) -> Option<String> {
    match value {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) if s.is_empty() || (dash_missing && s == "-") => None,
        Some(Value::String(s)) => Some(s.clone()),
        Some(_) => {
            invalid(field, issues);
            None
        }
    }
}

pub(crate) fn coordinate(
    value: Option<&Value>,
    field: &str,
    min: f64,
    max: f64,
    allow_strings: bool,
    issues: &mut Vec<FieldIssue>,
) -> Option<f64> {
    match value {
        None | Some(Value::Null) => None,
        Some(v) => {
            let number = v.as_f64().or_else(|| {
                if allow_strings {
                    v.as_str().and_then(|s| s.parse::<f64>().ok())
                } else {
                    None
                }
            });
            match number {
                Some(number) if number.is_finite() && (min..=max).contains(&number) => Some(number),
                _ => {
                    invalid(field, issues);
                    None
                }
            }
        }
    }
}

/// Parse a provider field documented as AS followed by a positive decimal ASN.
pub(crate) fn prefixed_asn(value: Option<&Value>, issues: &mut Vec<FieldIssue>) -> Option<u32> {
    text(value, "network.asn", issues).and_then(|value| {
        let parsed = value
            .strip_prefix("AS")
            .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|s| s.parse::<u32>().ok())
            .filter(|number| *number > 0);
        if parsed.is_none() {
            invalid("network.asn", issues);
        }
        parsed
    })
}
