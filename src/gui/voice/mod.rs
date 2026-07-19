//! Voice capture and on-device speech recognition.
//!
//! Phase 1 built [`Capture`] (microphone audio via `AVAudioEngine`). Phase 2 added
//! on-device recognition: [`Session`] combines a `Capture` with a
//! `recognize::Recognizer` fed from the exact same tap-block call site, streaming each
//! partial hypothesis and the final transcript over a channel as an [`Update`]. Phase 3
//! ties a `Session` to a specific pane as a [`Recording`], with [`toggle_action`]
//! deciding what a click on the record button should do — see `gui::record` for how
//! updates get typed live into the locked pane as they arrive, and `gui::frame`'s
//! record button for the only visible recording-state indicator (its label shows the
//! live peak while recording). Every Apple-framework call is guarded the same way
//! `gui::native_notify` guards notifications, so an unbundled or unauthorized run is a
//! silent no-op, never a crash.

mod capture;
pub(crate) mod permission;
mod recognize;
mod recording;
#[cfg(test)]
mod tests;

use std::panic::catch_unwind;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use block2::RcBlock;
use eframe::egui;
use objc2_foundation::NSLocale;
use objc2_speech::SFSpeechRecognizer;

use capture::Capture;
use recognize::Recognizer;

pub(crate) use recognize::Update;
pub(crate) use recording::{Recording, ToggleAction, toggle_action};

/// How long to wait for a result after [`Session::stop`] before giving up.
///
/// On-device recognition normally finalizes within a second or two of ending the
/// audio stream; this bounds the rare case where the recognizer's result handler
/// never fires again, so the UI can't hang in "transcribing" forever.
const RESULT_TIMEOUT: Duration = Duration::from_secs(8);

/// Requests on-device speech-recognition authorization, fire-and-forget.
///
/// Mirrors `native_notify::init`: this shows the system prompt (backed by
/// `NSSpeechRecognitionUsageDescription`) once per install. The result isn't read yet —
/// it will gate recognition once Phase 4 adds permission-denied UX. Microphone
/// authorization is not requested explicitly here; starting the audio engine
/// ([`Capture::start`]) triggers macOS's own `NSMicrophoneUsageDescription`-backed
/// prompt, and a denied microphone simply fails that call rather than crashing.
pub(super) fn init() {
    let _ = catch_unwind(|| unsafe {
        SFSpeechRecognizer::requestAuthorization(&RcBlock::new(|_status| {}));
    });
}

/// A recording-and-recognition session: microphone capture feeding an on-device
/// recognizer directly from its audio tap.
///
/// `capture` is `None` once [`Session::stop`] has been called — the engine has
/// stopped, but the recognizer may still be finishing up; poll [`Session::next_update`]
/// for the partial and final transcripts it delivers as it goes.
pub(crate) struct Session {
    capture: Option<Capture>,
    recognizer: Recognizer,
    updates: Receiver<Update>,
    stopped_at: Option<Instant>,
}

impl Session {
    /// Starts capturing microphone audio and recognizing it for the system's locale.
    ///
    /// # Arguments
    ///
    /// * `ctx` - The egui context, cloned to wake the UI when captured audio arrives
    ///   or when the transcript is ready.
    ///
    /// # Returns
    ///
    /// The running [`Session`].
    ///
    /// # Errors
    ///
    /// When the recognizer is unavailable for the system's locale, on-device
    /// recognition isn't supported for it, or the microphone capture fails to start
    /// (see [`Capture::start`], [`Recognizer::start`]).
    pub(crate) fn start(ctx: egui::Context) -> Result<Self, String> {
        let (tx, rx) = mpsc::channel();
        let locale = recognize::recognizer_locale(&system_locale_identifier());
        let recognize_ctx = ctx.clone();
        let recognizer = Recognizer::start(
            locale,
            tx,
            Box::new(move || recognize_ctx.request_repaint()),
        )?;
        let on_buffer = recognizer.append_closure();
        let capture = Capture::start(Box::new(move || ctx.request_repaint()), on_buffer)?;
        Ok(Self {
            capture: Some(capture),
            recognizer,
            updates: rx,
            stopped_at: None,
        })
    }

    /// Stops the microphone capture and ends the recognition request.
    ///
    /// The transcript isn't available yet when this returns — the recognizer needs a
    /// moment to finish processing already-buffered audio. Poll [`Session::poll`] on
    /// subsequent frames to read it once ready.
    pub(crate) fn stop(&mut self) {
        self.capture = None;
        self.recognizer.end();
        self.stopped_at = Some(Instant::now());
    }

    /// Reads the next update (partial hypothesis, final transcript, or error), if the
    /// recognizer has delivered one since the last call.
    ///
    /// Once [`RESULT_TIMEOUT`] has passed since [`Session::stop`] with no `Final` or
    /// `Error` delivered, synthesizes a timeout error instead of waiting forever.
    ///
    /// # Returns
    ///
    /// The next [`Update`], if one has arrived (or the wait timed out), else `None`.
    pub(crate) fn next_update(&self) -> Option<Update> {
        if let Ok(update) = self.updates.try_recv() {
            return Some(update);
        }
        let gave_up = self.stopped_at.is_some_and(|at| timed_out(at.elapsed()));
        gave_up.then(|| Update::Error("recognition timed out".to_string()))
    }

    /// Reports whether the microphone is still capturing.
    ///
    /// # Returns
    ///
    /// `true` until [`Session::stop`] has been called.
    pub(crate) fn is_capturing(&self) -> bool {
        self.capture.is_some()
    }

    /// Reads the live microphone peak level, while still capturing.
    ///
    /// # Returns
    ///
    /// The current peak amplitude in `0.0..=1.0`, or `0.0` once [`Session::stop`] has
    /// been called.
    pub(crate) fn peak(&self) -> f32 {
        self.capture.as_ref().map_or(0.0, Capture::peak)
    }
}

/// Decides whether a stopped session has waited too long for a result.
///
/// # Arguments
///
/// * `elapsed_since_stop` - Time since [`Session::stop`] was called.
///
/// # Returns
///
/// `true` once `elapsed_since_stop` exceeds [`RESULT_TIMEOUT`].
fn timed_out(elapsed_since_stop: Duration) -> bool {
    elapsed_since_stop > RESULT_TIMEOUT
}

/// Reads the system's current locale identifier.
///
/// # Returns
///
/// The identifier (e.g. `"pt_BR"`, `"en_US"`), or an empty string if unavailable.
fn system_locale_identifier() -> String {
    catch_unwind(|| NSLocale::currentLocale().localeIdentifier().to_string()).unwrap_or_default()
}
