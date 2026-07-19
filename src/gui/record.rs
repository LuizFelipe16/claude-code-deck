//! The record button (rendering + click handling) and per-frame voice-recording
//! bookkeeping (max-duration auto-stop, live-typing each update into the target pane).
//!
//! Every [`voice::Update`] — partial or final — is shown the same way: erase
//! everything typed for this recording so far, then paste the new hypothesis in full.
//! This deliberately doesn't try to diff/patch partial revisions (Apple's partial
//! hypotheses can revise earlier words, not just append), so there's nothing to get
//! subtly wrong — the pane always ends up showing exactly the latest hypothesis.

use eframe::egui;

use crate::gui::{DeckApp, terminal, voice, widgets};

/// Renders the record button: starts/stops a voice recording targeting the focused
/// pane. While capturing, the label shows the live peak level instead of static
/// text; while waiting on the recognizer after a stop, it reads "transcribing…" and
/// ignores clicks; with mic or speech access denied, it reads "grant access" and
/// opens System Settings instead of starting.
///
/// # Arguments
///
/// * `ui` - The egui ui for the sidebar footer.
/// * `app` - The application state to read and mutate.
pub(super) fn button(ui: &mut egui::Ui, app: &mut DeckApp) {
    let (label, kind, clickable) = match &app.voice {
        Some(recording) if recording.is_capturing() => (
            format!("\u{25cf} {:.2} \u{b7} stop", recording.peak()),
            widgets::Kind::Live,
            true,
        ),
        Some(_) => (
            "transcribing\u{2026}".to_string(),
            widgets::Kind::Secondary,
            false,
        ),
        None if voice::permission::combine(
            voice::permission::mic_status(),
            voice::permission::speech_status(),
        ) == voice::permission::PermissionState::Denied =>
        {
            (
                "\u{26a0} grant access".to_string(),
                widgets::Kind::Danger,
                true,
            )
        }
        None => (
            "\u{25cf} record".to_string(),
            widgets::Kind::Secondary,
            true,
        ),
    };
    let response = widgets::button_full(ui, &label, kind);
    if clickable && response.clicked() {
        toggle(ui, app);
    }
}

/// Runs one frame's voice-recording bookkeeping: the max-duration auto-stop and
/// live-typing the latest update into the target pane.
///
/// # Arguments
///
/// * `app` - The application state to read and mutate.
pub(super) fn tick(app: &mut DeckApp) {
    if app
        .voice
        .as_ref()
        .is_some_and(voice::Recording::should_auto_stop)
    {
        app.voice.as_mut().expect("just checked Some").stop();
        app.status = Some("recording auto-stopped after 3 minutes".to_string());
    }
    deliver_updates(app);
}

/// Handles a click on the record button: starts a recording targeting the focused
/// pane, stops the in-progress one, warns (with no pane focused), or — with mic or
/// speech access denied — opens the relevant System Settings pane instead of
/// attempting to start.
///
/// # Arguments
///
/// * `ui` - The egui ui the button was drawn in, for its context.
/// * `app` - The application state to read and mutate.
fn toggle(ui: &egui::Ui, app: &mut DeckApp) {
    if app.voice.is_none() {
        let mic = voice::permission::mic_status();
        let speech = voice::permission::speech_status();
        if voice::permission::combine(mic, speech) == voice::permission::PermissionState::Denied {
            open_permission_settings(app, mic);
            return;
        }
    }
    match voice::toggle_action(app.voice.is_some(), app.focused_pane.as_deref()) {
        voice::ToggleAction::Start(pane) => match voice::Recording::start(ui.ctx().clone(), pane) {
            Ok(recording) => {
                app.voice = Some(recording);
                app.voice_sent_chars = 0;
            }
            Err(err) => app.status = Some(format!("could not start recording: {err}")),
        },
        voice::ToggleAction::Stop => {
            if let Some(recording) = &mut app.voice {
                recording.stop();
            }
        }
        voice::ToggleAction::Noop => {
            app.status = Some("no terminal pane focused to record into".to_string());
        }
    }
}

/// Opens the relevant System Settings privacy pane for a denied permission, and
/// leaves a status hint either way.
///
/// # Arguments
///
/// * `app` - The application state to mutate (sets `app.status`).
/// * `mic` - The microphone's current authorization — if it's the denied one, its
///   Settings pane is opened; otherwise speech's is (since `combine` already
///   established at least one of the two is denied).
fn open_permission_settings(app: &mut DeckApp, mic: voice::permission::Authorization) {
    let mic_denied = matches!(
        mic,
        voice::permission::Authorization::Denied | voice::permission::Authorization::Restricted
    );
    let result = if mic_denied {
        voice::permission::open_microphone_settings()
    } else {
        voice::permission::open_speech_settings()
    };
    app.status = Some(match result {
        Ok(()) => {
            "microphone/speech access is denied — grant it in System Settings, then try again"
                .to_string()
        }
        Err(err) => {
            format!("microphone/speech access is denied, and System Settings didn't open: {err}")
        }
    });
}

/// Applies the most recent pending update (partial, final, or error) to its target
/// pane, dropping any stale updates queued behind it.
///
/// Draining to the latest rather than acting on every queued update avoids visible
/// flicker (and wasted erase/retype cycles) when several partials arrive in the same
/// frame.
///
/// # Arguments
///
/// * `app` - The application state to read and mutate.
fn deliver_updates(app: &mut DeckApp) {
    let mut latest = None;
    while let Some(update) = app.voice.as_ref().and_then(voice::Recording::next_update) {
        latest = Some(update);
    }
    let Some(update) = latest else {
        return;
    };
    let Some(pane) = app.voice.as_ref().map(|r| r.pane().to_string()) else {
        return;
    };
    match update {
        voice::Update::Partial(text) => {
            if !show_live_text(app, &pane, &text) {
                finish_recording(app);
            }
        }
        voice::Update::Final(text) => {
            show_live_text(app, &pane, &text);
            finish_recording(app);
        }
        voice::Update::Error(err) => {
            if !is_no_speech_error(&err) {
                app.status = Some(format!("recognition error: {err}"));
            }
            finish_recording(app);
        }
    }
}

/// Clears the recording state: the recognizer's finished (or errored), and there's no
/// more live text to track.
///
/// # Arguments
///
/// * `app` - The application state to read and mutate.
fn finish_recording(app: &mut DeckApp) {
    app.voice = None;
    app.voice_sent_chars = 0;
}

/// Recognizes the recognizer's "no speech detected" error, so it can be treated as
/// quietly as an empty transcript instead of surfaced as a status message.
///
/// A recording where the user said nothing (or too little to recognize) is a
/// mundane, common case, not a failure worth a status line — unlike a genuine
/// recognition error (e.g. on-device unavailable), which still gets shown.
///
/// # Arguments
///
/// * `message` - The error message delivered by the recognizer.
///
/// # Returns
///
/// `true` when `message` indicates no speech was detected.
pub(super) fn is_no_speech_error(message: &str) -> bool {
    message.to_lowercase().contains("no speech")
}

/// Replaces whatever this recording has typed into a pane so far with `text`.
///
/// A no-op when `text` is empty — an empty hypothesis means "nothing new," not
/// "erase what's shown" (Apple's `Final` can arrive empty even after real partials,
/// and blindly erasing on that made typed text vanish right on stop). Otherwise
/// erases exactly what this recording sent last time (never more) and pastes `text`
/// in full via the same bracketed-paste path a real paste uses. Insert only, never
/// auto-submitted.
///
/// # Arguments
///
/// * `app` - The application state to read and mutate.
/// * `pane` - The target pane's session key.
/// * `text` - The latest hypothesis (partial or final) to show.
///
/// # Returns
///
/// `true` on success (including the empty-text no-op), `false` if the pane's session
/// no longer exists (closed mid recording).
fn show_live_text(app: &mut DeckApp, pane: &str, text: &str) -> bool {
    if text.is_empty() {
        return true;
    }
    let Some(session) = app.sessions.get_mut(pane) else {
        app.status = Some("recording pane closed before the transcript arrived".to_string());
        return false;
    };
    let bracketed = {
        let parser = session.parser();
        let guard = parser.lock().unwrap();
        guard.screen().bracketed_paste()
    };
    let mut bytes = vec![0x7f_u8; app.voice_sent_chars];
    bytes.extend(terminal::paste_bytes(text, bracketed));
    let _ = session.send(&bytes);
    app.voice_sent_chars = text.chars().count();
    true
}
