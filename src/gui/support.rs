use crate::config::store::Store;
use crate::data::live::UnixLiveness;
use crate::data::snapshot::{self, Snapshot};
use crate::home_dir;

/// Writes the bundled notification thumbnail next to the config.
///
/// The image is shown as the side thumbnail on native notifications; it is
/// written to `~/.config/claude-deck/notification.png` so it can be passed
/// by absolute path.
///
/// # Returns
///
/// The image path, or `None` when it could not be written.
pub(super) fn install_icon() -> Option<String> {
    let path = Store::default_path().parent()?.join("notification.png");
    std::fs::create_dir_all(path.parent()?).ok()?;
    std::fs::write(&path, include_bytes!("../../assets/notification.png")).ok()?;
    Some(path.to_string_lossy().into_owned())
}

/// Scans both `~/.claude` data directories into a snapshot.
///
/// # Returns
///
/// The ordered snapshot; empty when nothing could be read.
pub(super) fn scan() -> Snapshot {
    let home = home_dir();
    snapshot::scan(
        &home.join(".claude/jobs"),
        &home.join(".claude/sessions"),
        &UnixLiveness,
    )
}
