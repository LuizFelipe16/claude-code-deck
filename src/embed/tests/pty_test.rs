use std::time::{Duration, Instant};

use crate::embed::pty::EmbeddedSession;

/// Blocks until the pty screen contains `needle` or the timeout elapses.
///
/// # Arguments
///
/// * `session` - The embedded session to inspect.
/// * `needle` - Substring to wait for.
/// * `timeout` - Maximum time to wait.
///
/// # Returns
///
/// The screen contents once `needle` appears, else the last contents seen.
fn wait_for(session: &EmbeddedSession, needle: &str, timeout: Duration) -> String {
    let deadline = Instant::now() + timeout;
    loop {
        let contents = session.parser().lock().unwrap().screen().contents();
        if contents.contains(needle) || Instant::now() >= deadline {
            return contents;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// A spawned command's stdout shows up on the rendered screen.
#[test]
fn spawn_renders_output() {
    let session = EmbeddedSession::spawn(
        "sh",
        &["-c".into(), "printf 'embedded-hello'".into()],
        "",
        10,
        40,
    )
    .expect("spawn");
    let contents = wait_for(&session, "embedded-hello", Duration::from_secs(5));
    assert!(contents.contains("embedded-hello"), "got: {contents:?}");
}

/// Bytes sent to an echoing child appear back on the screen.
#[test]
fn send_input_is_echoed() {
    let mut session = EmbeddedSession::spawn("cat", &[], "", 10, 40).expect("spawn cat");
    session.send(b"ping-pong\r\n").expect("send");
    let contents = wait_for(&session, "ping-pong", Duration::from_secs(5));
    assert!(contents.contains("ping-pong"), "got: {contents:?}");
}

/// Resizing updates the parser's reported dimensions.
#[test]
fn resize_updates_parser_dims() {
    let mut session = EmbeddedSession::spawn("cat", &[], "", 10, 40).expect("spawn");
    session.resize(20, 80).expect("resize");
    let (rows, cols) = session.parser().lock().unwrap().screen().size();
    assert_eq!((rows, cols), (20, 80));
}

/// A short-lived child is reported as no longer running once it exits.
#[test]
fn child_exit_flips_is_running() {
    let mut session =
        EmbeddedSession::spawn("sh", &["-c".into(), "exit 0".into()], "", 10, 40).expect("spawn");
    let deadline = Instant::now() + Duration::from_secs(5);
    while session.is_running() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(!session.is_running());
}

/// A long-lived child is reported as running right after spawn.
#[test]
fn long_lived_child_is_running() {
    let mut session = EmbeddedSession::spawn("cat", &[], "", 10, 40).expect("spawn");
    assert!(session.is_running());
}
