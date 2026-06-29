use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// One observed file: path, last modification time, and size.
type Entry = (PathBuf, SystemTime, u64);

/// Controls a background polling thread; `stop` ends it.
pub struct PollHandle {
    /// Set to ask the polling thread to exit at its next tick.
    stop: Arc<AtomicBool>,
}

impl PollHandle {
    /// Asks the polling thread to exit; returns immediately.
    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// Starts a polling fallback that signals `tx` when files change.
///
/// Each tick fingerprints the watched directories one level deep
/// (`jobs/*/state.json` plus `sessions/*.json`) and sends one `()` only
/// when the fingerprint differs from the previous tick. The baseline is
/// taken synchronously before `spawn` returns, so any later change fires.
/// The thread exits when the stop flag is set or the receiver is dropped.
///
/// # Arguments
///
/// * `paths` - Directories to fingerprint each tick.
/// * `interval` - Sleep between ticks.
/// * `tx` - Channel signalled once per detected change.
///
/// # Returns
///
/// A [`PollHandle`] whose `stop` ends the thread.
pub fn spawn(paths: Vec<PathBuf>, interval: Duration, tx: Sender<()>) -> PollHandle {
    let stop = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&stop);
    let mut previous = fingerprint(&paths);
    std::thread::spawn(move || {
        while !flag.load(Ordering::Relaxed) {
            std::thread::sleep(interval);
            let current = fingerprint(&paths);
            if current != previous {
                previous = current;
                if tx.send(()).is_err() {
                    return;
                }
            }
        }
    });
    PollHandle { stop }
}

/// Fingerprints the watched directories one level deep.
///
/// Direct children that are directories contribute their `state.json`
/// (the jobs layout); direct `.json` files contribute themselves (the
/// sessions layout). Unreadable directories and vanished files are skipped.
///
/// # Arguments
///
/// * `paths` - Directories to walk.
///
/// # Returns
///
/// The sorted list of `(path, mtime, len)` entries.
fn fingerprint(paths: &[PathBuf]) -> Vec<Entry> {
    let mut entries = Vec::new();
    for root in paths {
        let Ok(dir) = std::fs::read_dir(root) else {
            continue;
        };
        for child in dir.flatten() {
            let path = child.path();
            let candidate = if path.is_dir() {
                path.join("state.json")
            } else {
                path
            };
            if candidate.extension().is_some_and(|e| e == "json")
                && let Ok(meta) = std::fs::metadata(&candidate)
            {
                let mtime = meta.modified().unwrap_or(UNIX_EPOCH);
                entries.push((candidate, mtime, meta.len()));
            }
        }
    }
    entries.sort();
    entries
}
