use crate::data::time::{parse_rfc3339_utc_ms, relative_age};

/// The Unix epoch itself parses to zero milliseconds.
#[test]
fn parses_epoch_zero() {
    assert_eq!(parse_rfc3339_utc_ms("1970-01-01T00:00:00Z"), Some(0));
}

/// A known anchor without fractional seconds parses exactly.
#[test]
fn parses_y2k_anchor() {
    assert_eq!(
        parse_rfc3339_utc_ms("2000-01-01T00:00:00Z"),
        Some(946_684_800_000)
    );
}

/// A real state.json timestamp with milliseconds parses exactly.
#[test]
fn parses_fixture_timestamp() {
    assert_eq!(
        parse_rfc3339_utc_ms("2026-06-09T21:29:52.435Z"),
        Some(1_781_040_592_435)
    );
}

/// Garbage, offsets and out-of-range components all yield None.
#[test]
fn rejects_malformed_input() {
    assert_eq!(parse_rfc3339_utc_ms("not a time"), None);
    assert_eq!(parse_rfc3339_utc_ms(""), None);
    assert_eq!(parse_rfc3339_utc_ms("2026-13-01T00:00:00Z"), None);
    assert_eq!(parse_rfc3339_utc_ms("2026-01-01T25:00:00Z"), None);
    assert_eq!(parse_rfc3339_utc_ms("2026-01-01T00:00:00+02:00"), None);
}

/// Ages under one minute, including future timestamps, read "just now".
#[test]
fn relative_just_now() {
    assert_eq!(relative_age(120_000, 90_000), "just now");
    assert_eq!(relative_age(120_000, 500_000), "just now");
}

/// Ages between a minute and an hour read in minutes.
#[test]
fn relative_minutes() {
    assert_eq!(relative_age(600_000, 0), "10m ago");
}

/// Ages between an hour and a day read in hours.
#[test]
fn relative_hours() {
    assert_eq!(relative_age(7_200_000, 0), "2h ago");
}

/// Ages of a day or more read in days.
#[test]
fn relative_days() {
    assert_eq!(relative_age(259_200_000, 0), "3d ago");
}
