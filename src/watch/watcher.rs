use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::time::Duration;

use notify::{RecommendedWatcher, RecursiveMode};
use notify_debouncer_mini::{DebounceEventResult, Debouncer, new_debouncer};

/// Debounce window: bursts of fs events within it collapse to one signal.
const DEBOUNCE: Duration = Duration::from_millis(300);

/// Keeps the filesystem watcher alive; dropping it stops watching.
pub struct WatchHandle {
    /// The debouncer owning the underlying watcher and its thread.
    _debouncer: Debouncer<RecommendedWatcher>,
}

/// Starts watching the given paths, signalling `tx` on every change burst.
///
/// Event kinds are deliberately ignored: any debounced batch sends exactly
/// one `()` meaning "rescan everything". Send errors are swallowed because
/// a gone receiver simply means the app is shutting down. Paths that do not
/// exist are skipped without failing.
///
/// # Arguments
///
/// * `paths` - Directories to watch recursively.
/// * `tx` - Channel signalled once per debounced event batch.
///
/// # Returns
///
/// A [`WatchHandle`] that must be kept alive for watching to continue.
///
/// # Errors
///
/// When the watcher cannot be created or no path could be watched at all.
pub fn spawn(paths: &[PathBuf], tx: Sender<()>) -> anyhow::Result<WatchHandle> {
    let mut debouncer = new_debouncer(DEBOUNCE, move |result: DebounceEventResult| {
        if result.is_ok() {
            let _ = tx.send(());
        }
    })?;
    let mut watched = 0;
    for path in paths {
        if path.exists()
            && debouncer
                .watcher()
                .watch(path, RecursiveMode::Recursive)
                .is_ok()
        {
            watched += 1;
        }
    }
    anyhow::ensure!(
        watched > 0,
        "none of the {} paths could be watched",
        paths.len()
    );
    Ok(WatchHandle {
        _debouncer: debouncer,
    })
}
