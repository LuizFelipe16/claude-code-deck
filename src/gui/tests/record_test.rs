use crate::gui::record::is_no_speech_error;

/// Apple's exact "No speech detected" error is recognized regardless of case.
#[test]
fn recognizes_apples_no_speech_message() {
    assert!(is_no_speech_error("No speech detected"));
}

/// A lowercase variant (e.g. a locally synthesized message) is recognized too.
#[test]
fn recognizes_lowercase_variant() {
    assert!(is_no_speech_error("no speech detected"));
}

/// A genuine recognition error is not mistaken for the quiet no-speech case.
#[test]
fn does_not_match_other_errors() {
    assert!(!is_no_speech_error(
        "on-device recognition unavailable for en-US"
    ));
    assert!(!is_no_speech_error("recognition timed out"));
}
