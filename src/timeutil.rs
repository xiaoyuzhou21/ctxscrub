//! Unix time helpers: parse (unix seconds or RFC3339-ish UTC), format,
//! and TTL durations like `30m`, `12h`, `7d`, `90d`, `never`.

use std::time::{SystemTime, UNIX_EPOCH};

pub fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Days since epoch for a civil date (Howard Hinnant's algorithm).
fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 } as i64;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

pub fn format_iso(unix: i64) -> String {
    let days = unix.div_euclid(86400);
    let secs = unix.rem_euclid(86400);
    let (y, m, d) = civil_from_days(days);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        y,
        m,
        d,
        secs / 3600,
        (secs % 3600) / 60,
        secs % 60
    )
}

/// Parse unix seconds, `YYYY-MM-DD`, or `YYYY-MM-DDTHH:MM:SSZ` (UTC).
pub fn parse_time(s: &str) -> Result<i64, String> {
    let s = s.trim();
    if let Ok(v) = s.parse::<i64>() {
        return Ok(v);
    }
    let bad = || format!("bad time: {s} (want unix seconds or YYYY-MM-DDTHH:MM:SSZ)");
    let (date, time) = match s.split_once('T') {
        Some((d, t)) => (d, Some(t.trim_end_matches('Z'))),
        None => (s, None),
    };
    let mut dp = date.split('-');
    let y: i64 = dp.next().and_then(|v| v.parse().ok()).ok_or_else(bad)?;
    let mo: u32 = dp.next().and_then(|v| v.parse().ok()).ok_or_else(bad)?;
    let d: u32 = dp.next().and_then(|v| v.parse().ok()).ok_or_else(bad)?;
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) {
        return Err(bad());
    }
    let mut secs = days_from_civil(y, mo, d) * 86400;
    if let Some(t) = time {
        let mut tp = t.split(':');
        let h: i64 = tp.next().and_then(|v| v.parse().ok()).ok_or_else(bad)?;
        let mi: i64 = tp.next().and_then(|v| v.parse().ok()).ok_or_else(bad)?;
        let se: i64 = tp.next().map(|v| v.parse().unwrap_or(-1)).unwrap_or(0);
        if !(0..24).contains(&h) || !(0..60).contains(&mi) || !(0..60).contains(&se) {
            return Err(bad());
        }
        secs += h * 3600 + mi * 60 + se;
    }
    Ok(secs)
}

/// Parse a TTL: `45s`, `30m`, `12h`, `7d`, `4w`, bare seconds, or
/// `never` / `none` / `0` meaning no expiry (returns None). The gate
/// requires the caller to choose explicitly; there is no silent default.
pub fn parse_ttl(s: &str) -> Result<Option<i64>, String> {
    let s = s.trim().to_ascii_lowercase();
    if s == "never" || s == "none" || s == "0" {
        return Ok(None);
    }
    let (num, mult) = match s.chars().last() {
        Some('s') => (&s[..s.len() - 1], 1),
        Some('m') => (&s[..s.len() - 1], 60),
        Some('h') => (&s[..s.len() - 1], 3600),
        Some('d') => (&s[..s.len() - 1], 86400),
        Some('w') => (&s[..s.len() - 1], 604800),
        _ => (s.as_str(), 1),
    };
    let n: i64 = num
        .parse()
        .map_err(|_| format!("bad ttl: {s} (want e.g. 30m, 12h, 7d, never)"))?;
    if n <= 0 {
        return Err(format!("bad ttl: {s} (must be positive or never)"));
    }
    Ok(Some(n * mult))
}

pub fn human_ttl(secs: i64) -> String {
    if secs % 86400 == 0 {
        format!("{}d", secs / 86400)
    } else if secs % 3600 == 0 {
        format!("{}h", secs / 3600)
    } else if secs % 60 == 0 {
        format!("{}m", secs / 60)
    } else {
        format!("{secs}s")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iso_roundtrip() {
        for t in [0, 1_700_000_000, 1_767_225_600, -1] {
            assert_eq!(parse_time(&format_iso(t)).unwrap(), t);
        }
        assert_eq!(format_iso(0), "1970-01-01T00:00:00Z");
        assert_eq!(
            parse_time("2026-12-28").unwrap(),
            parse_time("2026-12-28T00:00:00Z").unwrap()
        );
    }

    #[test]
    fn ttl_parse() {
        assert_eq!(parse_ttl("7d").unwrap(), Some(604800));
        assert_eq!(parse_ttl("30m").unwrap(), Some(1800));
        assert_eq!(parse_ttl("never").unwrap(), None);
        assert!(parse_ttl("-3d").is_err());
        assert!(parse_ttl("soon").is_err());
    }
}
