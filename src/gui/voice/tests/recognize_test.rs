use crate::gui::voice::recognize::{Outcome, classify, recognizer_locale};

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

/// A final result with text and no error classifies as `Final`.
#[test]
fn classifies_final_result() {
    assert_eq!(classify(true, true, false), Outcome::Final);
}

/// A non-final result with text classifies as `Partial`.
#[test]
fn classifies_interim_result_as_partial() {
    assert_eq!(classify(false, true, false), Outcome::Partial);
}

/// An error classifies as `Error` even if it arrives before a final result.
#[test]
fn classifies_error_even_if_not_final() {
    assert_eq!(classify(false, false, true), Outcome::Error);
}

/// An error takes priority over text, however unlikely that combination is.
#[test]
fn classifies_error_over_text() {
    assert_eq!(classify(true, true, true), Outcome::Error);
}

/// No text and no error (regardless of the final flag) has nothing to forward.
#[test]
fn classifies_nothing_as_ignore() {
    assert_eq!(classify(false, false, false), Outcome::Ignore);
    assert_eq!(classify(true, false, false), Outcome::Ignore);
}
