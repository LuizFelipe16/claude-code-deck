use std::collections::BTreeSet;

use crate::config::model::{Config, NotifyPrefs, Section};

/// Builds a config with two sections, an assignment, a title, and
/// non-default notify prefs.
fn populated_config() -> Config {
    let mut config = Config::default();
    let id = config.add_section("Working Today");
    config.assign("sess-1", &id);
    config.set_title("sess-1", "My renamed session");
    config.notify = NotifyPrefs {
        on_blocked: false,
        on_done: false,
        on_failed: true,
        on_progress: true,
        ..NotifyPrefs::default()
    };
    config
}

/// A populated config survives a JSON round trip unchanged.
#[test]
fn serde_roundtrip() {
    let config = populated_config();
    let json = serde_json::to_string_pretty(&config).unwrap();
    let back: Config = serde_json::from_str(&json).unwrap();
    assert_eq!(config, back);
}

/// Folding toggles a section id; a config without the field defaults empty.
#[test]
fn toggle_folded_flips_and_defaults_empty() {
    let mut config = Config::default();
    assert!(config.folded.is_empty());
    config.toggle_folded("work");
    assert!(config.folded.contains("work"));
    config.toggle_folded("work");
    assert!(!config.folded.contains("work"));
    let legacy: Config = serde_json::from_str("{}").unwrap();
    assert!(legacy.folded.is_empty());
}

/// Hiding a session records its id; a config without the field defaults empty.
#[test]
fn hide_records_id_and_defaults_empty() {
    let mut config = Config::default();
    assert!(config.hidden.is_empty());
    config.hide("sess-9");
    assert!(config.hidden.contains("sess-9"));
    let legacy: Config = serde_json::from_str("{}").unwrap();
    assert!(legacy.hidden.is_empty());
}

/// The default config contains exactly the built-in Inbox section.
#[test]
fn default_has_inbox() {
    let config = Config::default();
    assert_eq!(
        config.sections,
        vec![Section {
            id: "inbox".to_string(),
            name: "Inbox".to_string(),
        }]
    );
}

/// Unknown keys at the top level and inside a section are ignored.
#[test]
fn unknown_fields_ignored() {
    let json = r#"{
        "sections": [{"id": "inbox", "name": "Inbox", "color": "red"}],
        "assignments": {},
        "titles": {},
        "notify": {"on_blocked": true, "on_done": true, "on_failed": false, "on_progress": false},
        "made_up_future_key": [1, 2, 3]
    }"#;
    let config: Config = serde_json::from_str(json).unwrap();
    assert_eq!(config.sections[0].id, "inbox");
}

/// The same name twice yields the base slug, then a numbered variant.
#[test]
fn add_section_generates_unique_ids() {
    let mut config = Config::default();
    assert_eq!(config.add_section("Working Today"), "working-today");
    assert_eq!(config.add_section("Working Today"), "working-today-2");
}

/// A blank name adds nothing and falls back to the inbox id.
#[test]
fn blank_section_name_rejected() {
    let mut config = Config::default();
    assert_eq!(config.add_section("   "), "inbox");
    assert_eq!(config.sections.len(), 1);
}

/// Renaming changes the display name but never the id.
#[test]
fn rename_section_keeps_id() {
    let mut config = Config::default();
    let id = config.add_section("Working Today");
    assert!(config.rename_section(&id, "Done Today"));
    let section = config.sections.iter().find(|s| s.id == id).unwrap();
    assert_eq!(section.name, "Done Today");
    assert!(!config.rename_section("nope", "x"));
    assert!(!config.rename_section(&id, "  "));
}

/// Deleting a section sends its sessions back to the Inbox.
#[test]
fn delete_section_reassigns_to_inbox() {
    let mut config = Config::default();
    let id = config.add_section("Working Today");
    config.assign("sess-1", &id);
    assert!(config.delete_section(&id));
    assert_eq!(config.section_of("sess-1"), "inbox");
    assert!(config.assignments.is_empty());
}

/// The built-in Inbox section refuses deletion.
#[test]
fn inbox_cannot_be_deleted() {
    let mut config = Config::default();
    assert!(!config.delete_section("inbox"));
    assert_eq!(config.sections.len(), 1);
}

/// Assigning a session to the Inbox removes its explicit entry.
#[test]
fn assign_to_inbox_clears_entry() {
    let mut config = Config::default();
    let id = config.add_section("Working Today");
    config.assign("sess-1", &id);
    config.assign("sess-1", "inbox");
    assert!(config.assignments.is_empty());
    assert_eq!(config.section_of("sess-1"), "inbox");
}

/// Setting a blank title removes the overlay for that session.
#[test]
fn blank_title_clears_overlay() {
    let mut config = Config::default();
    config.set_title("sess-1", "My title");
    config.set_title("sess-1", "   ");
    assert!(config.titles.is_empty());
}

/// Garbage collection drops stale entries once, then reports no change.
#[test]
fn gc_removes_stale_entries() {
    let mut config = Config::default();
    let id = config.add_section("Working Today");
    config.assign("stale", &id);
    config.assign("alive", &id);
    config.set_title("stale", "Old");
    config.set_title("alive", "New");
    let known: BTreeSet<String> = ["alive".to_string()].into();
    assert!(config.gc(&known));
    assert_eq!(config.assignments.len(), 1);
    assert_eq!(config.titles.len(), 1);
    assert!(!config.gc(&known));
}

/// Display order keeps user sections first and Inbox last.
#[test]
fn display_order_puts_inbox_last() {
    let mut config = Config::default();
    config.add_section("Work Today");
    config.add_section("Work Tomorrow");
    let names: Vec<&str> = config
        .display_order()
        .iter()
        .map(|s| s.name.as_str())
        .collect();
    assert_eq!(names, vec!["Work Today", "Work Tomorrow", "Inbox"]);
}
