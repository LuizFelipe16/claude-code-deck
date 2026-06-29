use std::fs;
use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;

use crate::watch::{poll, watcher};

/// Writes a file atomically: write a temp sibling, then rename over.
///
/// # Arguments
///
/// * `path` - Destination path.
/// * `contents` - Bytes to write.
fn atomic_replace(path: &Path, contents: &[u8]) {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, contents).unwrap();
    fs::rename(&tmp, path).unwrap();
}

/// Receives until the channel is momentarily silent.
///
/// # Arguments
///
/// * `rx` - Channel to drain.
fn drain(rx: &mpsc::Receiver<()>) {
    while rx.recv_timeout(Duration::from_millis(300)).is_ok() {}
}

/// A file creation and an atomic replace each fire a debounced event.
#[test]
fn watcher_fires_on_file_change() {
    let dir = tempfile::tempdir().unwrap();
    let (tx, rx) = mpsc::channel();
    let _handle = watcher::spawn(&[dir.path().to_path_buf()], tx).unwrap();
    std::thread::sleep(Duration::from_millis(300));
    let file = dir.path().join("state.json");
    fs::write(&file, b"{}").unwrap();
    assert!(rx.recv_timeout(Duration::from_secs(5)).is_ok());
    drain(&rx);
    atomic_replace(&file, b"{\"state\":\"done\"}");
    assert!(rx.recv_timeout(Duration::from_secs(5)).is_ok());
}

/// Non-existent paths are skipped while existing ones keep working.
#[test]
fn watcher_skips_missing_paths() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("does-not-exist");
    let (tx, rx) = mpsc::channel();
    let _handle = watcher::spawn(&[dir.path().to_path_buf(), missing], tx).unwrap();
    std::thread::sleep(Duration::from_millis(300));
    fs::write(dir.path().join("state.json"), b"{}").unwrap();
    assert!(rx.recv_timeout(Duration::from_secs(5)).is_ok());
}

/// The poller fires on a fingerprint change, then falls silent.
#[test]
fn poll_fires_on_mtime_change() {
    let dir = tempfile::tempdir().unwrap();
    let (tx, rx) = mpsc::channel();
    let handle = poll::spawn(
        vec![dir.path().to_path_buf()],
        Duration::from_millis(100),
        tx,
    );
    fs::write(dir.path().join("session.json"), b"{}").unwrap();
    assert!(rx.recv_timeout(Duration::from_secs(2)).is_ok());
    drain(&rx);
    assert!(rx.recv_timeout(Duration::from_millis(500)).is_err());
    handle.stop();
}

/// After stop() the poller thread sends nothing more.
#[test]
fn poll_stops_cleanly() {
    let dir = tempfile::tempdir().unwrap();
    let (tx, rx) = mpsc::channel();
    let handle = poll::spawn(
        vec![dir.path().to_path_buf()],
        Duration::from_millis(100),
        tx,
    );
    fs::write(dir.path().join("session.json"), b"{}").unwrap();
    let _ = rx.recv_timeout(Duration::from_secs(2));
    handle.stop();
    drain(&rx);
    fs::write(dir.path().join("session.json"), b"{\"status\":\"busy\"}").unwrap();
    assert!(rx.recv_timeout(Duration::from_millis(500)).is_err());
}
