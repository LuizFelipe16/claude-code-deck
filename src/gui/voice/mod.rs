//! Voice capture and on-device speech recognition.
//!
//! Phase 1 (this module, so far): request speech-recognition authorization and prove
//! microphone capture works via [`Capture`]. Later phases add recognition (Phase 2) and
//! the record/send UI (Phase 3). Every Apple-framework call is guarded the same way
//! `gui::native_notify` guards notifications, so an unbundled or unauthorized run is a
//! silent no-op, never a crash.

mod capture;
#[cfg(test)]
mod tests;

pub(super) use capture::Capture;

use std::panic::catch_unwind;

use block2::RcBlock;
use objc2_speech::SFSpeechRecognizer;

/// Requests on-device speech-recognition authorization, fire-and-forget.
///
/// Mirrors `native_notify::init`: this shows the system prompt (backed by
/// `NSSpeechRecognitionUsageDescription`) once per install. The result isn't read yet —
/// it will gate recognition starting in Phase 2. Microphone authorization is not
/// requested explicitly here; starting the audio engine ([`Capture::start`]) triggers
/// macOS's own `NSMicrophoneUsageDescription`-backed prompt, and a denied microphone
/// simply fails that call rather than crashing.
pub(super) fn init() {
    let _ = catch_unwind(|| unsafe {
        SFSpeechRecognizer::requestAuthorization(&RcBlock::new(|_status| {}));
    });
}
