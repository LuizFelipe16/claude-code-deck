use std::time::Duration;

use crate::gui::voice::timed_out;

/// Well before the timeout, the session hasn't given up.
#[test]
fn not_timed_out_before_the_limit() {
    assert!(!timed_out(Duration::from_secs(1)));
}

/// Right at the limit, the session hasn't (yet) given up.
#[test]
fn not_timed_out_exactly_at_the_limit() {
    assert!(!timed_out(Duration::from_secs(8)));
}

/// Past the limit, the session gives up and synthesizes a timeout error.
#[test]
fn timed_out_past_the_limit() {
    assert!(timed_out(Duration::from_secs(9)));
}
