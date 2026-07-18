//! Microphone capture via `AVAudioEngine`, producing a Send-safe peak-level reading.
//!
//! The tap closure installed in [`Capture::start`] is the shared call site Phase 2
//! will extend to also feed `SFSpeechAudioBufferRecognitionRequest::appendAudioPCMBuffer`
//! (see `.plan/prompt-transcription/decisions.md`): the raw `AVAudioPCMBuffer` the tap
//! receives is only valid for the duration of the call and is not `Send`, so nothing
//! here ships it across a thread boundary — only the derived `f32` peak crosses to the
//! UI thread.

use std::panic::catch_unwind;
use std::ptr::NonNull;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use block2::RcBlock;
use objc2::rc::Retained;
use objc2_avf_audio::{AVAudioEngine, AVAudioPCMBuffer, AVAudioTime};

/// Sample frames requested per tap callback (roughly 23ms at 44.1kHz).
const TAP_BUFFER_SIZE: u32 = 1024;

/// A running microphone capture, tapping the input node for a live peak level.
///
/// Dropping stops the engine so no capture outlives the handle, matching
/// `EmbeddedSession`'s kill-on-drop convention.
pub(crate) struct Capture {
    engine: Retained<AVAudioEngine>,
    peak: Arc<AtomicU32>,
}

impl Capture {
    /// Starts capturing microphone audio and installs a peak-level tap.
    ///
    /// Builds an `AVAudioEngine`, installs a tap on its input node using the node's
    /// own native format, and starts the engine — which triggers macOS's own
    /// `NSMicrophoneUsageDescription`-backed permission prompt on first use. The tap
    /// closure runs off the main thread; it computes a Send-safe peak from the
    /// buffer's samples and stores it, then calls `wake` so a GUI can repaint.
    ///
    /// # Arguments
    ///
    /// * `wake` - Called after each captured buffer, to prompt a repaint.
    ///
    /// # Returns
    ///
    /// The running [`Capture`].
    ///
    /// # Errors
    ///
    /// When the engine is unavailable (unbundled/unsigned process), the input node has
    /// no usable format, or the engine fails to start (denied mic permission, no input
    /// device).
    pub(crate) fn start(wake: Box<dyn Fn() + Send>) -> Result<Self, String> {
        // SAFETY: `AVAudioEngine::new` has no preconditions beyond the Apple-runtime
        // requirements this module already assumes (main thread, bundled process).
        let engine = catch_unwind(|| unsafe { AVAudioEngine::new() })
            .map_err(|_| "microphone unavailable".to_string())?;
        let peak = Arc::new(AtomicU32::new(0.0_f32.to_bits()));
        let sink = peak.clone();
        // SAFETY: `engine` is a freshly created, uniquely owned `AVAudioEngine`.
        let input = unsafe { engine.inputNode() };
        // SAFETY: `input` is a valid node owned by `engine`; bus 0 is its sole input bus.
        let format = unsafe { input.inputFormatForBus(0) };
        let tap_block = RcBlock::new(
            move |buffer: NonNull<AVAudioPCMBuffer>, _when: NonNull<AVAudioTime>| {
                // SAFETY: the tap guarantees `buffer` is valid for the duration of this call.
                let level = peak_level(unsafe { samples(buffer.as_ref()) });
                sink.store(level.to_bits(), Ordering::Relaxed);
                wake();
            },
        );
        // SAFETY: `input` outlives the tap for as long as `engine` (and therefore
        // this `Capture`) is alive; the block is dropped only when the tap is removed.
        unsafe {
            input.installTapOnBus_bufferSize_format_block(
                0,
                TAP_BUFFER_SIZE,
                Some(&format),
                &*tap_block as *const _ as *mut _,
            );
        }
        // SAFETY: `engine` is valid and not yet running.
        unsafe { engine.prepare() };
        // SAFETY: `engine` is valid; starting is the documented way to begin capture.
        match catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
            engine.startAndReturnError()
        })) {
            Ok(Ok(())) => Ok(Self { engine, peak }),
            Ok(Err(err)) => Err(format!("could not start capture: {err}")),
            Err(_) => Err("microphone unavailable".to_string()),
        }
    }

    /// Reads the most recently computed peak level.
    ///
    /// # Returns
    ///
    /// The last peak amplitude seen, in `0.0..=1.0`.
    pub(crate) fn peak(&self) -> f32 {
        f32::from_bits(self.peak.load(Ordering::Relaxed))
    }
}

impl Drop for Capture {
    /// Stops the engine so no capture outlives the handle.
    fn drop(&mut self) {
        // SAFETY: `engine` is valid for the lifetime of `self`.
        unsafe { self.engine.stop() };
    }
}

/// Reads a PCM buffer's first channel as a slice of float samples.
///
/// # Arguments
///
/// * `buffer` - The captured audio buffer, valid for the duration of the call.
///
/// # Returns
///
/// The buffer's first-channel samples, or an empty slice when the buffer carries no
/// float channel data.
///
/// # Safety
///
/// `buffer` must be a valid, currently-alive `AVAudioPCMBuffer`.
unsafe fn samples(buffer: &AVAudioPCMBuffer) -> &[f32] {
    unsafe {
        let channels = buffer.floatChannelData();
        if channels.is_null() {
            return &[];
        }
        let len = buffer.frameLength() as usize;
        std::slice::from_raw_parts((*channels).as_ptr(), len)
    }
}

/// Computes the peak (largest absolute) amplitude of a sample slice.
///
/// # Arguments
///
/// * `samples` - PCM float samples in `-1.0..=1.0`.
///
/// # Returns
///
/// The largest absolute sample value, or `0.0` for an empty slice.
pub(super) fn peak_level(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0_f32, |acc, s| acc.max(s.abs()))
}
