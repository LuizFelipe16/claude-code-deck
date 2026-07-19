//! Microphone + speech-recognition authorization checks, so a denial can be surfaced
//! with a clear "grant in System Settings" hint instead of a generic start failure.

use std::panic::catch_unwind;

use objc2_av_foundation::{AVAuthorizationStatus, AVCaptureDevice, AVMediaTypeAudio};
use objc2_speech::{SFSpeechRecognizer, SFSpeechRecognizerAuthorizationStatus};

/// Unified view of one hardware/API's authorization state.
///
/// Mirrors `AVAuthorizationStatus` and `SFSpeechRecognizerAuthorizationStatus`, which
/// carry the same four cases under different names, so both can be handled the same
/// way from here on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Authorization {
    NotDetermined,
    Restricted,
    Denied,
    Authorized,
}

/// What the record button should do about permissions right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PermissionState {
    /// Both mic and speech are authorized — safe to start recording.
    Ready,
    /// At least one was explicitly denied (or restricted) — show the Settings hint.
    Denied,
    /// Neither is denied, but at least one hasn't been asked yet — starting a
    /// recording triggers the system prompt(s) as usual.
    Undetermined,
}

/// Reads the microphone's current authorization status.
///
/// # Returns
///
/// The current [`Authorization`], or [`Authorization::NotDetermined`] if the check
/// itself is unavailable (e.g. an unbundled process).
pub(crate) fn mic_status() -> Authorization {
    catch_unwind(|| {
        // SAFETY: `AVMediaTypeAudio` is a framework constant, valid once the process
        // has the AVFoundation framework loaded (guarded by the outer catch_unwind).
        let Some(media_type) = (unsafe { AVMediaTypeAudio }) else {
            return Authorization::NotDetermined;
        };
        // SAFETY: `media_type` is a valid, non-null media type constant.
        from_av(unsafe { AVCaptureDevice::authorizationStatusForMediaType(media_type) })
    })
    .unwrap_or(Authorization::NotDetermined)
}

/// Reads the speech recognizer's current authorization status.
///
/// # Returns
///
/// The current [`Authorization`], or [`Authorization::NotDetermined`] if the check
/// itself is unavailable (e.g. an unbundled process).
pub(crate) fn speech_status() -> Authorization {
    // SAFETY: `authorizationStatus` is a class method with no preconditions.
    catch_unwind(|| from_sf(unsafe { SFSpeechRecognizer::authorizationStatus() }))
        .unwrap_or(Authorization::NotDetermined)
}

/// Converts an `AVFoundation` authorization status to our unified [`Authorization`].
fn from_av(status: AVAuthorizationStatus) -> Authorization {
    match status {
        AVAuthorizationStatus::Authorized => Authorization::Authorized,
        AVAuthorizationStatus::Denied => Authorization::Denied,
        AVAuthorizationStatus::Restricted => Authorization::Restricted,
        _ => Authorization::NotDetermined,
    }
}

/// Converts a `Speech` framework authorization status to our unified [`Authorization`].
fn from_sf(status: SFSpeechRecognizerAuthorizationStatus) -> Authorization {
    match status {
        SFSpeechRecognizerAuthorizationStatus::Authorized => Authorization::Authorized,
        SFSpeechRecognizerAuthorizationStatus::Denied => Authorization::Denied,
        SFSpeechRecognizerAuthorizationStatus::Restricted => Authorization::Restricted,
        _ => Authorization::NotDetermined,
    }
}

/// Combines mic + speech authorization into one state for the record button.
///
/// # Arguments
///
/// * `mic` - The microphone's current authorization.
/// * `speech` - The speech recognizer's current authorization.
///
/// # Returns
///
/// The combined [`PermissionState`].
pub(crate) fn combine(mic: Authorization, speech: Authorization) -> PermissionState {
    let denied = |a: Authorization| matches!(a, Authorization::Denied | Authorization::Restricted);
    if denied(mic) || denied(speech) {
        PermissionState::Denied
    } else if mic == Authorization::Authorized && speech == Authorization::Authorized {
        PermissionState::Ready
    } else {
        PermissionState::Undetermined
    }
}

/// Opens System Settings to the Microphone privacy pane.
///
/// # Errors
///
/// When the `open` command can't be spawned.
pub(crate) fn open_microphone_settings() -> Result<(), String> {
    open_settings_url("x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone")
}

/// Opens System Settings to the Speech Recognition privacy pane.
///
/// # Errors
///
/// When the `open` command can't be spawned.
pub(crate) fn open_speech_settings() -> Result<(), String> {
    open_settings_url(
        "x-apple.systempreferences:com.apple.preference.security?Privacy_SpeechRecognition",
    )
}

/// Shells out to `open <url>`, the standard way to open a deep link on macOS.
///
/// The exact System Settings anchor (`Privacy_Microphone`, etc.) has shifted across
/// macOS versions; if it doesn't resolve to the precise pane, macOS still opens
/// System Settings generally, which is enough for the user to find their way.
///
/// # Arguments
///
/// * `url` - The URL to open.
///
/// # Errors
///
/// When the `open` command can't be spawned.
fn open_settings_url(url: &str) -> Result<(), String> {
    std::process::Command::new("open")
        .arg(url)
        .spawn()
        .map(|_| ())
        .map_err(|err| err.to_string())
}
