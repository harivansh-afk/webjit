//! Deterministic cell values. Unknown/ambiguous text remains raw with `typed: null`.
use chrono::{DateTime, NaiveDate};
use regex::Regex;
use serde_json::{json, Value};
use std::sync::LazyLock;

macro_rules! pattern {
    ($name:ident, $pattern:literal) => {
        static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new($pattern).unwrap());
    };
}
pattern!(NUMBER, r"^[+-]?(?:\d[\d., '\u{00a0}\u{202f}]*|[.,]\d+)$");
pattern!(ORDINAL, r"(?i)(\d)(?:st|nd|rd|th)\b");
pattern!(TIME, r"(?i)^(\d{1,2}):(\d{2})(?::(\d{2}))?\s*(am|pm)?$");
pattern!(
    RATING,
    r"(?i)^([\d.,]+)\s*(?:/|out of)\s*([\d.,]+)(?:\s*(?:stars?|rating))?$"
);
pattern!(
    COUNT,
    r"^([+-]?[\d., '\u{00a0}\u{202f}]+)\s*([\p{L}][\p{L} /²³]*)$"
);
pattern!(RANGE, r"^(.+?)\s*(?:–|—|\s-\s|\.\.|\s+to\s+)\s*(.+)$");
pattern!(SHORT_RANGE, r"^(\d[\d.,]*)-(\d[\d.,]*)(\s+[\p{L}]+)?$");
pattern!(
    DURATION,
    r"(?i)(\d+(?:[.,]\d+)?)\s*(milliseconds?|ms|seconds?|secs?|s|minutes?|mins?|m|hours?|hrs?|h|days?|d|weeks?|w)\b"
);

/// Common locales use decimal comma; grouping is validated rather than stripped blindly.
pub fn number(raw: &str, locale: &str) -> Option<f64> {
    let raw = raw.trim().replace('−', "-");
    if !NUMBER.is_match(&raw) {
        return None;
    }
    let comma = decimal_comma(locale);
    let decimal = if raw.contains(',') && raw.contains('.') {
        if raw.rfind(',') > raw.rfind('.') {
            ','
        } else {
            '.'
        }
    } else if comma {
        ','
    } else {
        '.'
    };
    let grouping = if decimal == ',' { '.' } else { ',' };
    let signed = raw.trim_start_matches(['+', '-']);
    let mut parts = signed.split(decimal);
    let integer = parts.next()?;
    let fraction = parts.next();
    if parts.next().is_some()
        || fraction.is_some_and(|f| f.is_empty() || !f.chars().all(|c| c.is_ascii_digit()))
    {
        return None;
    }
    let groups: Vec<_> = integer
        .split([grouping, ' ', '\u{00a0}', '\u{202f}', '\''])
        .collect();
    if groups.len() > 1 {
        let western = !groups[0].is_empty()
            && groups[0].len() <= 3
            && groups[1..].iter().all(|g| g.len() == 3);
        let indian = locale.to_ascii_lowercase().ends_with("-in")
            && !groups[0].is_empty()
            && groups[0].len() <= 2
            && groups.last().is_some_and(|g| g.len() == 3)
            && groups[1..groups.len() - 1].iter().all(|g| g.len() == 2);
        if !western && !indian {
            return None;
        }
    }
    let normal = raw
        .replace([grouping, ' ', '\u{00a0}', '\u{202f}', '\''], "")
        .replace(decimal, ".");
    normal.parse::<f64>().ok().filter(|n| n.is_finite())
}
fn decimal_comma(locale: &str) -> bool {
    matches!(
        locale
            .split(['-', '_'])
            .next()
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "de" | "fr" | "es" | "it" | "pt" | "nl" | "da" | "fi" | "sv" | "no" | "pl" | "ru" | "tr"
    )
}

pub fn date(raw: &str, locale: &str) -> Option<Value> {
    let raw = raw.trim();
    if let Ok(dt) = DateTime::parse_from_rfc3339(raw) {
        return Some(
            json!({"kind":"date","value":dt.with_timezone(&chrono::Utc).to_rfc3339_opts(chrono::SecondsFormat::Nanos,true),"format":"RFC3339"}),
        );
    }
    let clean = ORDINAL.replace_all(raw, "$1");
    let clean = clean.replace(",", "");
    let formats = [
        "%Y-%m-%d",
        "%Y/%m/%d",
        "%Y.%m.%d",
        "%B %d %Y",
        "%b %d %Y",
        "%d %B %Y",
        "%d %b %Y",
        "%d-%b-%Y",
        "%d.%m.%Y",
        "%A %B %d %Y",
        "%a %b %d %Y",
    ];
    for format in formats {
        if let Ok(d) = NaiveDate::parse_from_str(&clean, format) {
            // Keep the exact input punctuation in the source format.
            let mut source = if raw.contains(',') {
                format
                    .replace("%d %Y", "%d, %Y")
                    .replace("%A ", "%A, ")
                    .replace("%a ", "%a, ")
            } else {
                format.into()
            };
            if source.contains("%B")
                && raw.split_whitespace().any(|word| {
                    word.trim_end_matches(',').len() == 3
                        && [
                            "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct",
                            "nov", "dec",
                        ]
                        .contains(&word.trim_end_matches(',').to_ascii_lowercase().as_str())
                })
            {
                source = source.replace("%B", "%b");
            }
            if source.contains("%A")
                && raw
                    .split_whitespace()
                    .next()
                    .is_some_and(|word| word.trim_end_matches(',').len() == 3)
            {
                source = source.replace("%A", "%a");
            }
            return Some(
                json!({"kind":"date","value":d.format("%Y-%m-%d").to_string(),"format":source}),
            );
        }
    }
    let month_first = locale.eq_ignore_ascii_case("en-US")
        || locale.eq_ignore_ascii_case("en")
        || locale.is_empty();
    for format in if month_first {
        ["%m/%d/%Y", "%m-%d-%Y", "%m/%d/%y"]
    } else {
        ["%d/%m/%Y", "%d-%m-%Y", "%d/%m/%y"]
    } {
        if let Ok(d) = NaiveDate::parse_from_str(raw, format) {
            return Some(
                json!({"kind":"date","value":d.format("%Y-%m-%d").to_string(),"format":format}),
            );
        }
    }
    None
}

pub fn money(raw: &str, locale: &str) -> Option<Value> {
    let raw = raw.trim();
    let negative = raw.starts_with('(') && raw.ends_with(')');
    let text = if negative {
        &raw[1..raw.len() - 1]
    } else {
        raw
    };
    let negative = negative || text.starts_with('-');
    let text = text.trim_start_matches(['-', '+']);
    // A bare dollar or yen sign does not establish an ISO currency code.
    for (token, code) in [
        ("US$", Some("USD")),
        ("CA$", Some("CAD")),
        ("C$", Some("CAD")),
        ("AU$", Some("AUD")),
        ("A$", Some("AUD")),
        ("USD", Some("USD")),
        ("EUR", Some("EUR")),
        ("GBP", Some("GBP")),
        ("JPY", Some("JPY")),
        ("INR", Some("INR")),
        ("CAD", Some("CAD")),
        ("AUD", Some("AUD")),
        ("CNY", Some("CNY")),
        ("CHF", Some("CHF")),
        ("QAR", Some("QAR")),
        ("AED", Some("AED")),
        ("€", Some("EUR")),
        ("£", Some("GBP")),
        ("₹", Some("INR")),
        ("¥", None),
        ("$", None),
    ] {
        if let Some(rest) = text
            .strip_prefix(token)
            .or_else(|| text.strip_suffix(token))
        {
            let amount = number(rest.trim(), locale)? * if negative { -1.0 } else { 1.0 };
            return Some(
                json!({"kind":"currency","value":amount,"amount":amount,"currency":code,"symbol":token}),
            );
        }
    }
    None
}

pub fn parse(raw: &str, locale: &str) -> Value {
    let s = raw.trim();
    if s.is_empty() {
        return Value::Null;
    }
    if let Some(v) = date(s, locale).or_else(|| money(s, locale)) {
        return v;
    }
    if let Some(c) = RATING.captures(s) {
        if let (Some(v), Some(max)) = (number(&c[1], locale), number(&c[2], locale)) {
            if max > 0.0 && v >= 0.0 && v <= max {
                return json!({"kind":"rating","value":v,"max":max});
            }
        }
    }
    if let Some(n) = s.strip_suffix('%').and_then(|n| number(n.trim(), locale)) {
        return json!({"kind":"percentage","value":n,"fraction":n/100.0});
    }
    if let Some(c) = TIME.captures(s) {
        let mut h: u32 = c[1].parse().unwrap_or(99);
        let m: u32 = c[2].parse().unwrap_or(99);
        let sec: u32 = c.get(3).map_or("0", |m| m.as_str()).parse().unwrap_or(99);
        if let Some(ap) = c.get(4) {
            if !(1..=12).contains(&h) {
                return Value::Null;
            }
            h = h % 12
                + if ap.as_str().eq_ignore_ascii_case("pm") {
                    12
                } else {
                    0
                };
        }
        if h < 24 && m < 60 && sec < 60 {
            return json!({"kind":"time","value":format!("{h:02}:{m:02}:{sec:02}"),"format":if c.get(4).is_some(){"12h"}else{"24h"}});
        }
    }
    if let Some(c) = RANGE.captures(s).or_else(|| SHORT_RANGE.captures(s)) {
        let a = parse(&c[1], locale);
        let b = parse(&c[2], locale);
        if !a.is_null()
            && !b.is_null()
            && a["kind"] == b["kind"]
            && (a["kind"] != "currency"
                || (a["currency"] == b["currency"] && a["symbol"] == b["symbol"]))
        {
            return json!({"kind":"range","value":[a["value"],b["value"]],"start":a,"end":b,"unit":c.get(3).map(|v|v.as_str().trim())});
        }
        if let Some(right) = COUNT.captures(&c[2]) {
            if let (Some(low), Some(high)) = (number(&c[1], locale), number(&right[1], locale)) {
                return json!({"kind":"range","value":[low,high],"unit":right[2].trim()});
            }
        }
    }
    let mut seconds = 0.0;
    let mut end = 0;
    let mut duration = false;
    for c in DURATION.captures_iter(s) {
        let m = c.get(0).unwrap();
        if !s[end..m.start()].trim().is_empty() {
            duration = false;
            break;
        }
        let unit = c[2].to_ascii_lowercase();
        let multiplier = if unit == "ms" || unit.starts_with("millisecond") {
            0.001
        } else if unit.starts_with('s') {
            1.0
        } else if unit.starts_with('m') {
            60.0
        } else if unit.starts_with('h') {
            3600.0
        } else if unit.starts_with('d') {
            86400.0
        } else {
            604800.0
        };
        seconds += number(&c[1], locale).unwrap_or(0.0) * multiplier;
        end = m.end();
        duration = true;
    }
    if duration && s[end..].trim().is_empty() {
        return json!({"kind":"duration","value":seconds,"unit":"seconds"});
    }
    if let Some(n) = number(s, locale) {
        return json!({"kind":"number","value":n});
    }
    if let Some(c) = COUNT.captures(s) {
        if let Some(n) = number(c[1].trim(), locale) {
            return json!({"kind":"count","value":n,"unit":c[2].trim()});
        }
    }
    Value::Null
}

pub fn cell(raw: &str, locale: &str) -> Value {
    json!({"raw":raw,"typed":parse(raw,locale)})
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dates_ten_formats_and_locale_and_invalid() {
        for raw in [
            "2026-11-06",
            "2026/11/06",
            "2026.11.06",
            "November 6, 2026",
            "Nov 6, 2026",
            "6 November 2026",
            "6 Nov 2026",
            "06-Nov-2026",
            "06.11.2026",
            "11/06/2026",
        ] {
            assert_eq!(date(raw, "en-US").unwrap()["value"], "2026-11-06", "{raw}");
            assert!(date(raw, "en-US").unwrap()["format"].is_string());
        }
        assert_eq!(date("06/11/2026", "en-GB").unwrap()["value"], "2026-11-06");
        assert_eq!(date("01/02/2026", "en-US").unwrap()["value"], "2026-01-02");
        assert_eq!(date("01/02/2026", "fr-FR").unwrap()["value"], "2026-02-01");
        assert!(date("2025-02-29", "en-US").is_none());
        assert!(date("latest", "en-US").is_none());
        assert_eq!(date("Nov 6, 2026", "en-US").unwrap()["format"], "%b %d, %Y");
        assert_eq!(
            date("November 6, 2026", "en-US").unwrap()["format"],
            "%B %d, %Y"
        );
    }
    #[test]
    fn money_six_currencies_and_ambiguous_symbols() {
        for (raw, code, locale, amount) in [
            ("USD 1,234.50", "USD", "en-US", 1234.5),
            ("1.234,50 €", "EUR", "de-DE", 1234.5),
            ("£12.50", "GBP", "en-GB", 12.5),
            ("JPY 1200", "JPY", "ja-JP", 1200.0),
            ("₹120.50", "INR", "en-IN", 120.5),
            ("CA$12.00", "CAD", "en-CA", 12.0),
        ] {
            let v = money(raw, locale).unwrap();
            assert_eq!(v["currency"], code);
            assert_eq!(v["amount"], amount);
        }
        assert!(money("$12", "en-US").unwrap()["currency"].is_null());
        assert_eq!(money("(USD 12.00)", "en-US").unwrap()["amount"], -12.0);
        assert!(money("$Call us", "en-US").is_none());
        assert_eq!(money("₹1,23,456.50", "en-IN").unwrap()["amount"], 123456.5);
        assert_eq!(money("-£12.50", "en-GB").unwrap()["amount"], -12.5);
    }
    #[test]
    fn numeric_formats_are_not_guessed_from_prose() {
        for (s, locale, n) in [
            ("1,234.5", "en-US", 1234.5),
            ("1.234,5", "de-DE", 1234.5),
            ("1\u{202f}234,5", "fr-FR", 1234.5),
            ("-12", "en-US", -12.0),
            (".5", "en-US", 0.5),
        ] {
            assert_eq!(number(s, locale), Some(n));
        }
        for s in ["12,34,567", "hello 12", "1.2.3", "12,34"] {
            assert!(number(s, "en-US").is_none(), "{s}");
        }
    }
    #[test]
    fn percentages_ratings_counts_times_durations_ranges() {
        assert_eq!(parse("12.5%", "en-US")["fraction"], 0.125);
        assert_eq!(parse("12,5 %", "fr-FR")["value"], 12.5);
        assert_eq!(
            parse("4.4/5", "en-US"),
            json!({"kind":"rating","value":4.4,"max":5.0})
        );
        assert_eq!(parse("4 out of 5 stars", "en-US")["max"], 5.0);
        assert_eq!(parse("12 reviews", "en-US")["unit"], "reviews");
        assert_eq!(parse("1,200 votes", "en-US")["value"], 1200.0);
        assert_eq!(parse("11:05 pm", "en-US")["value"], "23:05:00");
        assert_eq!(parse("09:05:03", "en-US")["value"], "09:05:03");
        assert!(parse("25:99", "en-US").is_null());
        assert_eq!(parse("1h 30m", "en-US")["value"], 5400.0);
        assert_eq!(parse("12–23 kg", "en-US")["value"], json!([12.0, 23.0]));
        assert_eq!(parse("10-20", "en-US")["value"], json!([10.0, 20.0]));
        assert_eq!(
            cell("  unknown  ", "en-US"),
            json!({"raw":"  unknown  ","typed":null})
        );
    }
}
