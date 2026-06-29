use ratatui::Terminal;
use ratatui::backend::TestBackend;

use crate::app::{AppState, Focus, Input};
use crate::data::jobs::JobState;
use crate::data::snapshot::{Session, Snapshot};
use crate::ui;

/// Builds a session with the fields the renderers consume.
fn session(title: &str, state: JobState, is_alive: bool) -> Session {
    Session {
        session_id: format!("id-{title}"),
        title: title.to_string(),
        state,
        detail: Some("waiting: permission prompt".to_string()),
        intent: Some("fix the login redirect loop".to_string()),
        cwd: Some("/Users/dev/projects/web-app".to_string()),
        branch: Some("fix/login-redirect".to_string()),
        is_foreground: false,
        is_alive,
        updated_at_ms: Some(880_000),
        result: None,
        job_short: Some("abc123".to_string()),
    }
}

/// Builds an app with a three-state snapshot and a cached timeline.
fn populated_app() -> AppState {
    let mut app = AppState::new();
    app.set_snapshot(Snapshot {
        sessions: vec![
            session("fix-login-redirect", JobState::Blocked, true),
            session("refactor-intervals", JobState::Working, true),
            session("copy-pass", JobState::Done, false),
        ],
    });
    app.timeline = vec![
        "14:21  ran test suite (4/7 passing)".to_string(),
        "14:24  blocked on permission prompt".to_string(),
    ];
    app
}

/// Renders the app into a test terminal and returns it for snapshotting.
fn render(app: &AppState, width: u16, height: u16) -> Terminal<TestBackend> {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| ui::draw(frame, app, None)).unwrap();
    terminal
}

/// Full screen with groups, a selected blocked session and its content.
#[test]
fn full_screen_blocked_selected() {
    let terminal = render(&populated_app(), 100, 24);
    insta::assert_snapshot!(terminal.backend());
}

/// Content pane scrolled by three lines with content focused.
#[test]
fn content_scrolled() {
    let mut app = populated_app();
    app.update(Input::Tab);
    app.update(Input::Char('j'));
    app.update(Input::Char('j'));
    app.update(Input::Char('j'));
    assert_eq!(app.focus, Focus::Content);
    let terminal = render(&app, 100, 24);
    insta::assert_snapshot!(terminal.backend());
}

/// Empty data directories render the friendly hint.
#[test]
fn empty_state() {
    let terminal = render(&AppState::new(), 80, 16);
    insta::assert_snapshot!(terminal.backend());
}

/// Two user sections split the sessions; one session carries an overlay.
#[test]
fn sections_board() {
    let mut app = populated_app();
    app.config.add_section("Working Today");
    app.config.add_section("Working Tomorrow");
    app.config.assign("id-fix-login-redirect", "working-today");
    app.config
        .assign("id-refactor-intervals", "working-tomorrow");
    app.config.set_title("id-refactor-intervals", "refactor v2");
    let snap = app.snapshot.clone();
    app.set_snapshot(snap);
    let terminal = render(&app, 100, 24);
    insta::assert_snapshot!(terminal.backend());
}

/// An open rename-session prompt takes over the status bar, prefilled.
#[test]
fn prompt_open() {
    let mut app = populated_app();
    app.update(Input::Char('r'));
    let terminal = render(&app, 100, 24);
    insta::assert_snapshot!(terminal.backend());
}

/// The help overlay renders centered over the populated board.
#[test]
fn help_overlay() {
    let mut app = populated_app();
    app.help_open = true;
    let terminal = render(&app, 100, 24);
    insta::assert_snapshot!(terminal.backend());
}

/// The delete confirmation shows the section name and a y/n hint.
#[test]
fn confirm_delete_prompt() {
    let mut app = populated_app();
    app.config.add_section("Working Today");
    app.config.assign("id-fix-login-redirect", "working-today");
    let snap = app.snapshot.clone();
    app.set_snapshot(snap);
    app.update(Input::Char('j'));
    app.update(Input::Char('j'));
    app.update(Input::Char('d'));
    let terminal = render(&app, 100, 24);
    insta::assert_snapshot!(terminal.backend());
}
