use crate::alert::channel::{ChannelKind, Notifier, RealRunner};
use crate::alert::transitions::{Transition, TransitionKind};
use crate::app::AppState;
use crate::config::store::Store;

/// Announces transitions: status-bar notice plus desktop notifications.
///
/// # Arguments
///
/// * `app` - Application state holding the notice line.
/// * `channel` - Notification channel for desktop alerts.
/// * `transitions` - Transitions detected by the latest rescan.
pub(super) fn announce(app: &mut AppState, channel: ChannelKind, transitions: Vec<Transition>) {
    for transition in transitions {
        app.notice = Some(format!(
            "{} — {}",
            transition.title,
            kind_label(transition.kind)
        ));
        send(channel, transition);
    }
}

/// Fires the one-time notification self-test and records it.
///
/// macOS silently drops osascript notifications until Terminal gets
/// permission, so the first run sends a visible probe and banners a hint.
///
/// # Arguments
///
/// * `app` - Application state holding the config and notice.
/// * `store` - Config persistence.
/// * `channel` - Notification channel to probe.
pub(super) fn self_test(app: &mut AppState, store: &Store, channel: ChannelKind) {
    if app.config.notify.self_test_done {
        return;
    }
    send(
        channel,
        Transition {
            session_id: String::new(),
            title: "claude-deck".to_string(),
            kind: TransitionKind::Done,
            body: "notifications are working".to_string(),
        },
    );
    app.config.notify.self_test_done = true;
    super::save_config(app, store);
    app.notice = Some(
        "sent a test notification — if none appeared, allow Terminal in System Settings → \
         Notifications (or: brew install terminal-notifier)"
            .to_string(),
    );
}

/// Sends one transition notification on a background thread.
///
/// Channel senders shell out (osascript/terminal-notifier) and can take
/// ~100ms, so they never run on the UI thread.
///
/// # Arguments
///
/// * `channel` - Notification channel to use.
/// * `transition` - The transition to announce.
fn send(channel: ChannelKind, transition: Transition) {
    std::thread::spawn(move || {
        let notifier = Notifier::new(channel, Box::new(RealRunner));
        let body = format!(
            "{} — {}",
            kind_label(transition.kind),
            transition.body.chars().take(120).collect::<String>()
        );
        let _ = notifier.send(&transition.title, &body);
    });
}

/// Returns the human label for a transition kind.
///
/// # Arguments
///
/// * `kind` - The transition kind.
///
/// # Returns
///
/// A short label like "needs input".
fn kind_label(kind: TransitionKind) -> &'static str {
    match kind {
        TransitionKind::Blocked => "needs input",
        TransitionKind::Done => "completed",
        TransitionKind::Failed => "failed",
    }
}
