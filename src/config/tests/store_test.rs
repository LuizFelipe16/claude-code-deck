use std::path::PathBuf;

use crate::config::model::Config;
use crate::config::store::{Store, path_from};

/// Builds a store pointing at `config.json` inside a fresh temp dir.
fn temp_store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path().join("config.json"));
    (dir, store)
}

/// A missing config file loads as the default with no warning.
#[test]
fn load_missing_yields_default() {
    let (_dir, store) = temp_store();
    let (config, warning) = store.load();
    assert_eq!(config, Config::default());
    assert_eq!(warning, None);
}

/// A saved config loads back unchanged.
#[test]
fn save_then_load_roundtrip() {
    let (_dir, store) = temp_store();
    let mut config = Config::default();
    config.add_section("Working Today");
    config.set_title("sess-1", "My title");
    store.save(&config).unwrap();
    let (loaded, warning) = store.load();
    assert_eq!(loaded, config);
    assert_eq!(warning, None);
}

/// A corrupt file is moved to `.bak`, defaults returned, and the next load
/// is clean.
#[test]
fn corrupt_backs_up_and_defaults() {
    let (dir, store) = temp_store();
    let path = dir.path().join("config.json");
    std::fs::write(&path, "{ not json").unwrap();
    let (config, warning) = store.load();
    assert_eq!(config, Config::default());
    let bak = dir.path().join("config.json.bak");
    assert!(warning.unwrap().contains(&bak.display().to_string()));
    assert!(bak.exists());
    let (again, warning_again) = store.load();
    assert_eq!(again, Config::default());
    assert_eq!(warning_again, None);
}

/// After a save the directory holds only the target file, no temp leftovers.
#[test]
fn atomic_save_leaves_no_temp_files() {
    let (dir, store) = temp_store();
    store.save(&Config::default()).unwrap();
    let names: Vec<String> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, vec!["config.json".to_string()]);
}

/// The pure path logic prefers a non-empty XDG_CONFIG_HOME over HOME.
#[test]
fn default_path_honors_xdg() {
    assert_eq!(
        path_from(Some("/xdg"), "/home/u"),
        PathBuf::from("/xdg/claude-deck/config.json")
    );
    assert_eq!(
        path_from(Some(""), "/home/u"),
        PathBuf::from("/home/u/.config/claude-deck/config.json")
    );
    assert_eq!(
        path_from(None, "/home/u"),
        PathBuf::from("/home/u/.config/claude-deck/config.json")
    );
}
