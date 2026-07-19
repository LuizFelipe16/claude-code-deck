//! On-device speech recognition, fed directly from `capture`'s audio tap.
//!
//! Buffers are appended to the recognition request from the exact same tap-block call
//! site `capture.rs` installs (see [`Recognizer::append_closure`]) — never relayed
//! through a second channel/thread hop, matching Apple's own sample-code idiom. Only
//! the final transcript (or an error) string ever crosses to the UI thread.

use std::panic::{self, AssertUnwindSafe};
use std::ptr::NonNull;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;

use block2::RcBlock;
use objc2::AnyThread;
use objc2::rc::Retained;
use objc2_avf_audio::AVAudioPCMBuffer;
use objc2_foundation::{NSError, NSLocale, NSString};
use objc2_speech::{
    SFSpeechAudioBufferRecognitionRequest, SFSpeechRecognitionResult, SFSpeechRecognitionTask,
    SFSpeechRecognizer,
};

/// A running on-device recognition task, fed PCM buffers from the microphone tap.
///
/// Dropping cancels the task if it hasn't already finished delivering a result.
pub(super) struct Recognizer {
    request: Retained<SFSpeechAudioBufferRecognitionRequest>,
    task: Retained<SFSpeechRecognitionTask>,
}

impl Recognizer {
    /// Starts on-device recognition for the given locale identifier.
    ///
    /// # Arguments
    ///
    /// * `locale_identifier` - e.g. `"pt-BR"` or `"en-US"` (see [`recognizer_locale`]).
    /// * `result` - Sender the final transcript (`Ok`) or an error message (`Err`) is
    ///   delivered to, exactly once.
    /// * `wake` - Called right after a result is sent, to prompt a repaint.
    ///
    /// # Returns
    ///
    /// The running [`Recognizer`].
    ///
    /// # Errors
    ///
    /// When the recognizer can't be constructed for the locale, or the locale doesn't
    /// support on-device recognition.
    pub(super) fn start(
        locale_identifier: &str,
        result: Sender<Result<String, String>>,
        wake: Box<dyn Fn() + Send>,
    ) -> Result<Self, String> {
        let locale = NSLocale::initWithLocaleIdentifier(
            NSLocale::alloc(),
            &NSString::from_str(locale_identifier),
        );
        let recognizer = panic::catch_unwind(AssertUnwindSafe(|| unsafe {
            // SAFETY: `SFSpeechRecognizer::alloc` is a fresh allocation; `locale` is valid.
            SFSpeechRecognizer::initWithLocale(SFSpeechRecognizer::alloc(), &locale)
        }))
        .ok()
        .flatten()
        .ok_or_else(|| "speech recognizer unavailable".to_string())?;
        // SAFETY: `recognizer` is a valid, freshly constructed instance.
        if !unsafe { recognizer.supportsOnDeviceRecognition() } {
            return Err(format!(
                "on-device recognition unavailable for {locale_identifier}"
            ));
        }
        // SAFETY: `SFSpeechAudioBufferRecognitionRequest::new` has no preconditions.
        let request = unsafe { SFSpeechAudioBufferRecognitionRequest::new() };
        // SAFETY: `request` is a valid, freshly constructed instance.
        unsafe {
            request.setRequiresOnDeviceRecognition(true);
            request.setShouldReportPartialResults(false);
        }
        let sent = AtomicBool::new(false);
        let handler = RcBlock::new(
            move |res: *mut SFSpeechRecognitionResult, err: *mut NSError| {
                // SAFETY: the recognition task guarantees exactly one of `res`/`err`
                // is non-null and valid for the duration of this call.
                let (is_final, text) = match unsafe { res.as_ref() } {
                    Some(res) => (
                        unsafe { res.isFinal() },
                        Some(unsafe { res.bestTranscription().formattedString() }.to_string()),
                    ),
                    None => (false, None),
                };
                let error = unsafe { err.as_ref() }.map(|e| e.localizedDescription().to_string());
                if !should_deliver(is_final, error.is_some()) || sent.swap(true, Ordering::SeqCst) {
                    return;
                }
                let outcome = match (text, error) {
                    (_, Some(message)) => Err(message),
                    (Some(text), None) => Ok(text),
                    (None, None) => Err("no speech detected".to_string()),
                };
                let _ = result.send(outcome);
                wake();
            },
        );
        // SAFETY: `recognizer` and `request` are valid; `handler` is `'static`.
        let task =
            unsafe { recognizer.recognitionTaskWithRequest_resultHandler(&request, &handler) };
        Ok(Self { request, task })
    }

    /// Builds a Send-safe closure that appends a captured buffer to this request.
    ///
    /// Meant to be passed straight into [`super::capture::Capture::start`]'s
    /// `on_buffer` hook, so buffers are appended synchronously from the same
    /// tap-block call site capture installs — never relayed through a second
    /// channel/thread hop.
    ///
    /// # Returns
    ///
    /// The closure, owning a clone of the request handle.
    pub(super) fn append_closure(&self) -> Box<dyn Fn(NonNull<AVAudioPCMBuffer>) + Send> {
        let request = SendRequest(self.request.clone());
        Box::new(move |buffer| {
            // SAFETY: `buffer` is valid for the duration of the tap-block call this
            // closure runs inside of; `appendAudioPCMBuffer` is designed to be called
            // from that background thread.
            unsafe { request.get().appendAudioPCMBuffer(buffer.as_ref()) };
        })
    }

    /// Signals no more audio is coming; the task delivers its final result soon after.
    pub(super) fn end(&self) {
        // SAFETY: `request` is valid for the lifetime of `self`.
        unsafe { self.request.endAudio() };
    }
}

impl Drop for Recognizer {
    /// Cancels the task if it's still running, so no recognition outlives the handle.
    fn drop(&mut self) {
        // SAFETY: `task` is valid for the lifetime of `self`.
        unsafe { self.task.cancel() };
    }
}

/// Wraps a recognition request as `Send`.
///
/// # Safety
///
/// `appendAudioPCMBuffer` is designed to be called from the audio tap's background
/// thread (Apple's own sample code does exactly this), so sharing the retained request
/// into that closure is sound.
struct SendRequest(Retained<SFSpeechAudioBufferRecognitionRequest>);
// SAFETY: see the type's doc comment.
unsafe impl Send for SendRequest {}

impl SendRequest {
    /// Returns the wrapped request.
    ///
    /// A method (rather than direct field access) so closures capture this whole
    /// `Send` wrapper — Rust's precise closure captures would otherwise capture just
    /// the inner `Retained<_>` field, which isn't `Send` on its own.
    fn get(&self) -> &SFSpeechAudioBufferRecognitionRequest {
        &self.0
    }
}

/// Picks the recognizer locale identifier for a system locale identifier.
///
/// # Arguments
///
/// * `system_locale` - The system's current locale identifier (e.g. `"pt_BR"`,
///   `"en_US"`).
///
/// # Returns
///
/// `"pt-BR"` when the system locale is Portuguese, else `"en-US"` — the two locales
/// this feature supports in v1.
pub(super) fn recognizer_locale(system_locale: &str) -> &'static str {
    if system_locale.starts_with("pt") {
        "pt-BR"
    } else {
        "en-US"
    }
}

/// Decides whether one recognition-task callback invocation should be delivered.
///
/// The task's result handler fires once per partial result before the final one; only
/// the final transcript (or any error) should reach the result channel.
///
/// # Arguments
///
/// * `is_final` - Whether this invocation carries the final transcript.
/// * `has_error` - Whether this invocation carries an error.
///
/// # Returns
///
/// `true` when this invocation should be forwarded.
pub(super) fn should_deliver(is_final: bool, has_error: bool) -> bool {
    is_final || has_error
}
