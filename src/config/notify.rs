use serde::{Deserialize, Serialize};

/// Per-event notification toggles.
///
/// Field-level serde defaults mirror [`NotifyPrefs::default`], so a partial
/// or empty JSON object yields the same prefs as a missing one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NotifyPrefs {
    /// Notify when a session blocks waiting for user input.
    #[serde(default = "default_true")]
    pub on_blocked: bool,
    /// Notify when a session finishes successfully.
    #[serde(default = "default_true")]
    pub on_done: bool,
    /// Notify when a session fails.
    #[serde(default)]
    pub on_failed: bool,
    /// Notify on intermediate progress updates.
    #[serde(default)]
    pub on_progress: bool,
    /// Whether the first-run notification self-test already ran.
    #[serde(default)]
    pub self_test_done: bool,
}

/// Returns `true`, the serde field default for the opt-out toggles.
fn default_true() -> bool {
    true
}

impl Default for NotifyPrefs {
    /// Returns the user-decided defaults: blocked and done on, the rest off.
    fn default() -> Self {
        NotifyPrefs {
            on_blocked: true,
            on_done: true,
            on_failed: false,
            on_progress: false,
            self_test_done: false,
        }
    }
}
