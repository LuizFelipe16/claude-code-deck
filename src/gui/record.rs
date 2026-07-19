//! Per-frame voice-recording bookkeeping (max-duration auto-stop, live-typing each
//! update into the target pane) and the record button's click handling.
//!
//! Every [`voice::Update`] — partial or final — is shown the same way: erase
//! everything typed for this recording so far, then paste the new hypothesis in full.
//! This deliberately doesn't try to diff/patch partial revisions (Apple's partial
//! hypotheses can revise earlier words, not just append), so there's nothing to get
//! subtly wrong — the pane always ends up showing exactly the latest hypothesis.

use eframe::egui;

use crate::gui::{DeckApp, terminal, voice};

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
/// pane, stops the in-progress one, or (with no pane focused) warns.
///
/// # Arguments
///
/// * `ui` - The egui ui the button was drawn in, for its context.
/// * `app` - The application state to read and mutate.
pub(super) fn toggle(ui: &egui::Ui, app: &mut DeckApp) {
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
/// Erases exactly what this recording sent last time (never more — so it can only
/// ever eat its own previously-typed text, not anything the pane already held or the
/// user typed elsewhere), then pastes `text` in full via the same bracketed-paste
/// path a real paste uses. Insert only, never auto-submitted.
///
/// # Arguments
///
/// * `app` - The application state to read and mutate.
/// * `pane` - The target pane's session key.
/// * `text` - The latest hypothesis (partial or final) to show.
///
/// # Returns
///
/// `true` on success, `false` if the pane's session no longer exists (closed mid
/// recording), in which case a status message is set instead.
fn show_live_text(app: &mut DeckApp, pane: &str, text: &str) -> bool {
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
