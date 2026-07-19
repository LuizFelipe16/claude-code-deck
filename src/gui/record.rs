//! Per-frame voice-recording bookkeeping (max-duration auto-stop, delivering the
//! finished transcript) and the record button's click handling.

use eframe::egui;

use crate::gui::{DeckApp, terminal, voice};

/// Runs one frame's voice-recording bookkeeping: the max-duration auto-stop and
/// delivering a finished transcript into its target pane.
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
    deliver_result(app);
}

/// Handles a click on the record button: starts a recording targeting the focused
/// pane, stops the in-progress one, or (with no pane focused) warns.
///
/// # Arguments
///
/// * `ui` - The egui ui the button was drawn in, for its context.
/// * `app` - The application state to read and mutate.
pub(super) fn toggle(ui: &egui::Ui, app: &mut DeckApp) {
    match voice::toggle_action(app.voice.is_some(), app.focused_pane.as_deref()) {
        voice::ToggleAction::Start(pane) => match voice::Recording::start(ui.ctx().clone(), pane) {
            Ok(recording) => app.voice = Some(recording),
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

/// Delivers a finished transcript (or error) into its target pane, once ready.
///
/// # Arguments
///
/// * `app` - The application state to read and mutate.
fn deliver_result(app: &mut DeckApp) {
    let Some(result) = app.voice.as_ref().and_then(voice::Recording::poll) else {
        return;
    };
    let pane = app
        .voice
        .as_ref()
        .expect("poll returned Some")
        .pane()
        .to_string();
    app.voice = None;
    match result {
        Ok(text) if !text.trim().is_empty() => send_transcript(app, &pane, &text),
        Ok(_) => {}
        Err(err) if is_no_speech_error(&err) => {}
        Err(err) => app.status = Some(format!("recognition error: {err}")),
    }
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

/// Sends a transcript into a pane's session via the paste path, inserted only —
/// never auto-submitted, so the user still presses Enter themselves.
///
/// # Arguments
///
/// * `app` - The application state to read and mutate.
/// * `pane` - The target pane's session key.
/// * `text` - The transcript to send.
fn send_transcript(app: &mut DeckApp, pane: &str, text: &str) {
    let Some(session) = app.sessions.get_mut(pane) else {
        app.status = Some("recording pane closed before the transcript arrived".to_string());
        return;
    };
    let bracketed = {
        let parser = session.parser();
        let guard = parser.lock().unwrap();
        guard.screen().bracketed_paste()
    };
    let _ = session.send(&terminal::paste_bytes(text, bracketed));
}
