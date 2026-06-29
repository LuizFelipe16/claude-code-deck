use crate::actions::clipboard::{Clipboard, PbcopyClipboard};
use crate::actions::resume::{self, RealLauncher};
use crate::app::AppState;

/// Resumes the selected session in a new terminal window or pane.
///
/// Reads the selected session's id and cwd; an empty or absent cwd falls
/// back to the current directory. A spawn failure surfaces as a notice.
///
/// # Arguments
///
/// * `app` - Application state holding the selection and notice line.
pub(super) fn resume_selected(app: &mut AppState) {
    let Some(session) = app.selected_session() else {
        return;
    };
    let session_id = session.session_id.clone();
    let cwd = match session.cwd.as_deref() {
        Some(dir) if !dir.is_empty() => dir.to_string(),
        _ => ".".to_string(),
    };
    let term = detect_terminal();
    if let Err(err) = resume::launch_resume(&RealLauncher, term, &cwd, &session_id) {
        app.notice = Some(format!("resume failed: {err}"));
    }
}

/// Copies the selected session's id to the clipboard.
///
/// Sets a confirmation notice on success and an error notice on failure;
/// does nothing without a selection.
///
/// # Arguments
///
/// * `app` - Application state holding the selection and notice line.
pub(super) fn copy_selected_id(app: &mut AppState) {
    let Some(session) = app.selected_session() else {
        return;
    };
    let session_id = session.session_id.clone();
    app.notice = match PbcopyClipboard.copy(&session_id) {
        Ok(()) => Some("copied session id".to_string()),
        Err(err) => Some(format!("copy failed: {err}")),
    };
}

/// Detects the terminal to resume in from the live environment.
///
/// # Returns
///
/// The [`resume::Terminal`] chosen from `$TMUX` and `$TERM_PROGRAM`.
fn detect_terminal() -> resume::Terminal {
    let inside_tmux = std::env::var_os("TMUX").is_some_and(|v| !v.is_empty());
    let term_program = std::env::var("TERM_PROGRAM").ok();
    resume::detect(term_program.as_deref(), inside_tmux)
}
