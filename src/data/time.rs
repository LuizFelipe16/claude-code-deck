/// Parses an RFC 3339 UTC timestamp into epoch milliseconds.
///
/// Only the exact shape Claude Code writes is supported:
/// `YYYY-MM-DDTHH:MM:SS[.fff]Z`. Anything else — offsets, missing `Z`,
/// out-of-range components, pre-epoch dates — yields `None` rather than an
/// error, because a malformed timestamp must never fail a snapshot scan.
///
/// # Arguments
///
/// * `s` - Timestamp string, e.g. `"2026-06-09T21:29:52.435Z"`.
///
/// # Returns
///
/// Epoch milliseconds, or `None` when the string is not a valid UTC
/// timestamp of the supported shape.
pub fn parse_rfc3339_utc_ms(s: &str) -> Option<u64> {
    let s = s.strip_suffix('Z')?;
    let (date, time) = s.split_once('T')?;
    let mut date_parts = date.split('-');
    let year: i64 = date_parts.next()?.parse().ok()?;
    let month: i64 = date_parts.next()?.parse().ok()?;
    let day: i64 = date_parts.next()?.parse().ok()?;
    if date_parts.next().is_some() || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let (clock, frac) = match time.split_once('.') {
        Some((clock, frac)) => (clock, frac),
        None => (time, ""),
    };
    let mut clock_parts = clock.split(':');
    let hour: u64 = clock_parts.next()?.parse().ok()?;
    let minute: u64 = clock_parts.next()?.parse().ok()?;
    let second: u64 = clock_parts.next()?.parse().ok()?;
    if clock_parts.next().is_some() || hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    let millis = parse_frac_ms(frac)?;
    let days = days_from_civil(year, month, day);
    if days < 0 {
        return None;
    }
    let secs = days as u64 * 86_400 + hour * 3_600 + minute * 60 + second;
    Some(secs * 1_000 + millis)
}

/// Converts a fractional-seconds suffix into whole milliseconds.
///
/// # Arguments
///
/// * `frac` - Digits after the decimal point; empty means zero.
///
/// # Returns
///
/// Milliseconds (extra precision truncated), or `None` when `frac` contains
/// non-digit characters.
fn parse_frac_ms(frac: &str) -> Option<u64> {
    if frac.is_empty() {
        return Some(0);
    }
    if !frac.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let padded = format!("{frac:0<3}");
    padded[..3].parse().ok()
}

/// Counts days from the Unix epoch to a civil date.
///
/// Howard Hinnant's `days_from_civil` algorithm: exact for any Gregorian
/// date, negative before 1970-01-01.
///
/// # Arguments
///
/// * `y` - Civil year.
/// * `m` - Civil month (1-12).
/// * `d` - Civil day of month.
///
/// # Returns
///
/// Days since 1970-01-01.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Formats the age of a past timestamp as a coarse human label.
///
/// # Arguments
///
/// * `now_ms` - Current time in epoch milliseconds.
/// * `then_ms` - Past time in epoch milliseconds.
///
/// # Returns
///
/// `"just now"` under one minute (or when `then_ms` is in the future),
/// then `"Nm ago"`, `"Nh ago"`, `"Nd ago"` for minutes, hours and days.
pub fn relative_age(now_ms: u64, then_ms: u64) -> String {
    let secs = now_ms.saturating_sub(then_ms) / 1_000;
    match secs {
        0..=59 => "just now".to_string(),
        60..=3_599 => format!("{}m ago", secs / 60),
        3_600..=86_399 => format!("{}h ago", secs / 3_600),
        _ => format!("{}d ago", secs / 86_400),
    }
}
