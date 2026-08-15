use std::path::Path;

use super::super::looks_bundled;

/// The real shape produced by `scripts/bundle.sh`.
#[test]
fn app_bundle_executable_is_bundled() {
    assert!(looks_bundled(Path::new(
        "/Applications/claude-deck.app/Contents/MacOS/claude-deck-gui"
    )));
}

/// `cargo install --path .` / `cargo run` place the binary directly on a
/// plain directory, with no `.app/Contents/MacOS` ancestry.
#[test]
fn cargo_installed_binary_is_not_bundled() {
    assert!(!looks_bundled(Path::new(
        "/Users/caio/.cargo/bin/claude-deck-gui"
    )));
}

/// A same-named directory that isn't actually a `.app` bundle (missing the
/// `Contents/MacOS` layer) must not be mistaken for one.
#[test]
fn app_suffixed_dir_without_contents_macos_is_not_bundled() {
    assert!(!looks_bundled(Path::new(
        "/Users/caio/claude-deck.app/claude-deck-gui"
    )));
}
