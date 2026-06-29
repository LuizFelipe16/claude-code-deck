use crate::data::title::derive_title;

/// A user overlay beats every other source.
#[test]
fn overlay_wins() {
    assert_eq!(
        derive_title(Some("my name"), Some("native"), Some("intent")),
        "my name"
    );
}

/// A blank or whitespace-only overlay is ignored.
#[test]
fn blank_overlay_skipped() {
    assert_eq!(
        derive_title(Some("   "), Some("native"), Some("intent")),
        "native"
    );
}

/// The native name is used when no overlay exists.
#[test]
fn name_when_no_overlay() {
    assert_eq!(derive_title(None, Some("native"), Some("intent")), "native");
}

/// Only the first line of a multi-line intent is used.
#[test]
fn intent_first_line_used() {
    assert_eq!(
        derive_title(None, None, Some("fix the bug\nwith more context")),
        "fix the bug"
    );
}

/// Long intents truncate to 60 characters plus an ellipsis.
#[test]
fn intent_truncated_to_60_chars() {
    let long = "x".repeat(80);
    let title = derive_title(None, None, Some(&long));
    assert_eq!(title.chars().count(), 61);
    assert!(title.ends_with('…'));
}

/// With no usable source the title falls back to "(untitled)".
#[test]
fn untitled_fallback() {
    assert_eq!(derive_title(None, None, None), "(untitled)");
    assert_eq!(derive_title(Some(""), Some(" "), Some("")), "(untitled)");
}
