use std::sync::{Arc, Mutex};

use crate::alert::channel::{ChannelKind, CommandRunner, Notifier, choose};

/// A recorded invocation: program name plus its argument vector.
type Call = (String, Vec<String>);

/// Test double recording every command instead of running it.
struct FakeRunner {
    /// Shared log of recorded calls, inspectable after the send.
    calls: Arc<Mutex<Vec<Call>>>,
}

impl CommandRunner for FakeRunner {
    /// Records the call and reports success.
    ///
    /// # Arguments
    ///
    /// * `program` - Program that would have been executed.
    /// * `args` - Arguments that would have been passed.
    ///
    /// # Returns
    ///
    /// Always `Ok(())`.
    fn run(&self, program: &str, args: &[String]) -> anyhow::Result<()> {
        self.calls
            .lock()
            .unwrap()
            .push((program.to_string(), args.to_vec()));
        Ok(())
    }
}

/// Builds a notifier of the given kind plus the shared call log.
///
/// # Arguments
///
/// * `kind` - Channel the notifier should use.
///
/// # Returns
///
/// The notifier and the log its fake runner records into.
fn fake_notifier(kind: ChannelKind) -> (Notifier, Arc<Mutex<Vec<Call>>>) {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let runner = FakeRunner {
        calls: Arc::clone(&calls),
    };
    (Notifier::new(kind, Box::new(runner)), calls)
}

/// terminal-notifier on PATH wins over any terminal program.
#[test]
fn choose_prefers_terminal_notifier() {
    assert_eq!(choose(Some("ghostty"), true), ChannelKind::TerminalNotifier);
    assert_eq!(choose(None, true), ChannelKind::TerminalNotifier);
}

/// Known OSC-capable terminals select the OSC channel.
#[test]
fn choose_osc_for_known_terminals() {
    assert_eq!(choose(Some("ghostty"), false), ChannelKind::Osc);
    assert_eq!(choose(Some("iTerm.app"), false), ChannelKind::Osc);
}

/// Unknown or absent terminal programs fall back to osascript.
#[test]
fn choose_osascript_fallback() {
    assert_eq!(
        choose(Some("Apple_Terminal"), false),
        ChannelKind::Osascript
    );
    assert_eq!(choose(None, false), ChannelKind::Osascript);
}

/// The terminal-notifier channel builds the exact documented argv.
#[test]
fn terminal_notifier_argv() {
    let (notifier, calls) = fake_notifier(ChannelKind::TerminalNotifier);
    notifier.send("My title", "My body").unwrap();
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert!(
        calls[0].0.ends_with("terminal-notifier"),
        "program was {}",
        calls[0].0
    );
    assert_eq!(
        calls[0].1,
        vec![
            "-title",
            "My title",
            "-message",
            "My body",
            "-activate",
            "com.apple.Terminal",
            "-group",
            "claude-deck",
        ]
    );
}

/// A body containing a double quote still produces a single -e script.
#[test]
fn osascript_argv_quotes_body() {
    let (notifier, calls) = fake_notifier(ChannelKind::Osascript);
    notifier.send("Deploy", r#"he said "ok""#).unwrap();
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, "osascript");
    assert_eq!(calls[0].1[0], "-e");
    let script = &calls[0].1[1];
    assert!(script.contains("Deploy"));
    assert!(script.contains("he said"));
    assert!(script.contains("ok"));
}

/// ESC and BEL bytes never survive into the osascript argv.
#[test]
fn control_bytes_stripped() {
    let (notifier, calls) = fake_notifier(ChannelKind::Osascript);
    notifier.send("Ti\x1btle", "Bo\x07dy").unwrap();
    let calls = calls.lock().unwrap();
    let script = &calls[0].1[1];
    assert!(!script.contains('\x1b'));
    assert!(!script.contains('\x07'));
    assert!(script.contains("Title"));
    assert!(script.contains("Body"));
}
