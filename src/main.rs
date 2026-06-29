use std::time::{SystemTime, UNIX_EPOCH};

use claude_deck::data::live::UnixLiveness;
use claude_deck::{data, home_dir, listing, runtime};

/// Entry point for the terminal app.
///
/// `--list` prints every known session as a table; `--poll` forces mtime
/// polling instead of FSEvents; with no arguments the dashboard starts.
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--list") {
        print!("{}", run_list());
    } else {
        runtime::run_tui(args.iter().any(|a| a == "--poll"));
    }
}

/// Scans the user's `~/.claude` data and renders the session table.
///
/// # Returns
///
/// The rendered table; empty data directories yield the friendly
/// "no sessions found" message rather than an error.
fn run_list() -> String {
    let home = home_dir();
    let snapshot = data::snapshot::scan(
        &home.join(".claude/jobs"),
        &home.join(".claude/sessions"),
        &UnixLiveness,
    );
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    listing::render(&snapshot, now_ms)
}
