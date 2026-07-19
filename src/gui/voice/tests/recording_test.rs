use std::time::Duration;

use crate::gui::voice::recording::exceeded_max_duration;
use crate::gui::voice::{ToggleAction, toggle_action};

/// Idle with a focused pane starts a recording targeting it.
#[test]
fn starts_recording_on_the_focused_pane_when_idle() {
    match toggle_action(false, Some("session-a")) {
        ToggleAction::Start(pane) => assert_eq!(pane, "session-a"),
        other => panic!("expected Start, got {other:?}"),
    }
}

/// Idle with no pane focused does nothing — there's nowhere to send a transcript.
#[test]
fn does_nothing_when_idle_with_no_pane_focused() {
    assert!(matches!(toggle_action(false, None), ToggleAction::Noop));
}

/// Already recording always stops, regardless of what's currently focused — the
/// locked pane never changes mid-recording.
#[test]
fn stops_regardless_of_current_focus_when_already_recording() {
    assert!(matches!(
        toggle_action(true, Some("session-b")),
        ToggleAction::Stop
    ));
    assert!(matches!(toggle_action(true, None), ToggleAction::Stop));
}

/// Well within the cap, a recording hasn't run long enough to auto-stop.
#[test]
fn not_exceeded_well_within_the_cap() {
    assert!(!exceeded_max_duration(Duration::from_secs(60)));
}

/// Past the cap, a recording has run long enough to auto-stop.
#[test]
fn exceeded_past_the_cap() {
    assert!(exceeded_max_duration(Duration::from_secs(200)));
}
