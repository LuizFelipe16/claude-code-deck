use crate::gui::voice::recognize::{recognizer_locale, should_deliver};

/// A Brazilian Portuguese system locale picks the pt-BR recognizer.
#[test]
fn recognizer_locale_picks_pt_br_for_portuguese() {
    assert_eq!(recognizer_locale("pt_BR"), "pt-BR");
}

/// Portuguese from any region still picks pt-BR (only locale this feature supports).
#[test]
fn recognizer_locale_picks_pt_br_for_any_portuguese_variant() {
    assert_eq!(recognizer_locale("pt_PT"), "pt-BR");
}

/// A non-Portuguese system locale falls back to en-US.
#[test]
fn recognizer_locale_falls_back_to_en_us() {
    assert_eq!(recognizer_locale("en_GB"), "en-US");
    assert_eq!(recognizer_locale("fr_FR"), "en-US");
}

/// An empty or unrecognized locale identifier falls back to en-US.
#[test]
fn recognizer_locale_falls_back_on_empty_input() {
    assert_eq!(recognizer_locale(""), "en-US");
}

/// A final result with no error is delivered.
#[test]
fn should_deliver_final_result() {
    assert!(should_deliver(true, false));
}

/// An error is delivered even if it arrives before a final result.
#[test]
fn should_deliver_error_even_if_not_final() {
    assert!(should_deliver(false, true));
}

/// A non-final result with no error (an interim/partial result) is not delivered.
#[test]
fn should_not_deliver_interim_result() {
    assert!(!should_deliver(false, false));
}
