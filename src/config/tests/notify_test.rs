use crate::config::notify::NotifyPrefs;

/// JSON setting only `on_failed` keeps the true defaults for the rest.
#[test]
fn partial_json_keeps_true_defaults() {
    let prefs: NotifyPrefs = serde_json::from_str(r#"{"on_failed": true}"#).unwrap();
    assert!(prefs.on_blocked);
    assert!(prefs.on_done);
    assert!(prefs.on_failed);
    assert!(!prefs.on_progress);
}

/// An empty JSON object deserializes to the full default prefs.
#[test]
fn empty_object_yields_defaults() {
    let prefs: NotifyPrefs = serde_json::from_str("{}").unwrap();
    assert_eq!(prefs, NotifyPrefs::default());
    assert!(prefs.on_blocked);
    assert!(prefs.on_done);
    assert!(!prefs.on_failed);
    assert!(!prefs.on_progress);
    assert!(!prefs.self_test_done);
}

/// The first-run self-test marker survives a JSON round trip.
#[test]
fn self_test_marker_roundtrips() {
    let prefs = NotifyPrefs {
        self_test_done: true,
        ..NotifyPrefs::default()
    };
    let json = serde_json::to_string(&prefs).unwrap();
    let back: NotifyPrefs = serde_json::from_str(&json).unwrap();
    assert!(back.self_test_done);
    assert_eq!(prefs, back);
}
