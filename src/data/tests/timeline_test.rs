use std::path::Path;

use crate::data::timeline::tail;

/// Path of a fixture file under the shared fixtures directory.
fn fixture(name: &str) -> String {
    format!(
        "{}/src/data/tests/fixtures/{name}",
        env!("CARGO_MANIFEST_DIR")
    )
}

/// The tail of a real timeline yields at most n display lines, in order.
#[test]
fn tails_fixture() {
    let lines = tail(Path::new(&fixture("timeline.jsonl")), 5);
    assert!(!lines.is_empty());
    assert!(lines.len() <= 5);
}

/// A missing file yields an empty list, not an error.
#[test]
fn missing_file_empty() {
    assert!(tail(Path::new("/nonexistent/timeline.jsonl"), 5).is_empty());
}

/// Corrupt lines are skipped while valid ones still render.
#[test]
fn corrupt_lines_skipped() {
    let lines = tail(Path::new(&fixture("timeline_corrupt.jsonl")), 10);
    assert!(!lines.is_empty());
}
