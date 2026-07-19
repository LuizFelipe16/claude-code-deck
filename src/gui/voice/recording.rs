//! A voice recording targeting one terminal pane, and the toggle logic that drives it.

use std::time::{Duration, Instant};

use eframe::egui;

use super::Session;

/// How long a recording can run before it auto-stops.
///
/// A simple, focus-independent guard against a recording left running by mistake
/// (e.g. the app lost window focus and the toggle-off keypress never arrived).
const MAX_RECORDING_DURATION: Duration = Duration::from_secs(180);

/// An active voice recording: which pane it targets, and the underlying
/// capture-and-recognition session.
pub(crate) struct Recording {
    pane: String,
    session: Session,
    started_at: Instant,
}

impl Recording {
    /// Starts a recording targeting `pane`.
    ///
    /// # Arguments
    ///
    /// * `ctx` - The egui context, passed through to [`Session::start`].
    /// * `pane` - The pane this recording's transcript will eventually be sent to.
    ///
    /// # Returns
    ///
    /// The running [`Recording`].
    ///
    /// # Errors
    ///
    /// When [`Session::start`] fails (see its docs).
    pub(crate) fn start(ctx: egui::Context, pane: String) -> Result<Self, String> {
        Ok(Self {
            pane,
            session: Session::start(ctx)?,
            started_at: Instant::now(),
        })
    }

    /// The pane this recording targets.
    pub(crate) fn pane(&self) -> &str {
        &self.pane
    }

    /// Stops capturing; see [`Session::stop`].
    pub(crate) fn stop(&mut self) {
        self.session.stop();
    }

    /// Reports whether the microphone is still capturing; see [`Session::is_capturing`].
    pub(crate) fn is_capturing(&self) -> bool {
        self.session.is_capturing()
    }

    /// Reports whether this recording has been running long enough to auto-stop.
    ///
    /// # Returns
    ///
    /// `true` once it's been capturing for longer than [`MAX_RECORDING_DURATION`].
    pub(crate) fn should_auto_stop(&self) -> bool {
        self.is_capturing() && exceeded_max_duration(self.started_at.elapsed())
    }

    /// Reads the live microphone peak level; see [`Session::peak`].
    pub(crate) fn peak(&self) -> f32 {
        self.session.peak()
    }

    /// Reads the finished transcript or error, if delivered; see [`Session::poll`].
    pub(crate) fn poll(&self) -> Option<Result<String, String>> {
        self.session.poll()
    }
}

/// What a toggle-key press should do, given the current recording state.
#[derive(Debug)]
pub(crate) enum ToggleAction {
    /// Start a new recording targeting the named pane.
    Start(String),
    /// Stop the in-progress recording.
    Stop,
    /// Nothing to do (not recording, and no pane is focused to start one on).
    Noop,
}

/// Decides what a toggle-key press should do.
///
/// # Arguments
///
/// * `currently_recording` - Whether a recording is already in progress.
/// * `focused_pane` - The pane currently focused, if any. Irrelevant once already
///   recording — the locked pane never changes mid-recording.
///
/// # Returns
///
/// The [`ToggleAction`] to take.
pub(crate) fn toggle_action(currently_recording: bool, focused_pane: Option<&str>) -> ToggleAction {
    if currently_recording {
        return ToggleAction::Stop;
    }
    match focused_pane {
        Some(pane) => ToggleAction::Start(pane.to_string()),
        None => ToggleAction::Noop,
    }
}

/// Decides whether a recording has run long enough to auto-stop.
///
/// # Arguments
///
/// * `elapsed` - How long the recording has been capturing.
///
/// # Returns
///
/// `true` once `elapsed` exceeds [`MAX_RECORDING_DURATION`].
pub(super) fn exceeded_max_duration(elapsed: Duration) -> bool {
    elapsed > MAX_RECORDING_DURATION
}
