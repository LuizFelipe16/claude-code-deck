# CLAUDE.md

claude-deck — manage Claude Code sessions: custom sections, overlay renames,
live updates and macOS notifications, built read-only over `~/.claude`. Ships
as a **shared library + two binaries**: a terminal TUI (`claude-deck`) and a
native desktop GUI (`claude-deck-gui`, packaged as `dist/claude-deck.app`).

**Plan of record:** `.plan/claude-deck/` (`plan.html`, `research.md`,
`decisions.md`, `phases/`). Work proceeds phase by phase with approval gates —
never start the next phase without the user's explicit approval, and keep
phase statuses in those files honest.

## Toolchain

Use whatever `cargo` is already on `PATH`. If your Rust toolchain lives
somewhere other than the default `~/.cargo` (e.g. a separate volume/drive),
export `RUSTUP_HOME`/`CARGO_HOME`/`PATH` to match your own setup before
running the commands below — that's a per-machine convention, not something
this repo assumes.

## Commands

```sh
cargo test                                  # the whole suite (lib holds all tests)
cargo clippy --all-targets -- -D warnings   # lint, warnings are errors
cargo fmt                                   # format
cargo run --bin claude-deck                 # the TUI
cargo run --bin claude-deck -- --list       # print sessions as a table
cargo run --bin claude-deck-gui             # the desktop GUI (opens a window)
bash scripts/bundle.sh                      # build dist/claude-deck.app (ad-hoc signed)
```

The GUI opens a window — don't launch it from an automated/headless context
expecting it to return. Build/lint/test instead, and launch the `.app` to
verify visually.

## Engineering conventions (non-negotiable)

- **Extreme Programming / TDD.** Write code test-first: red → green → refactor.
  No production code without a failing `cargo test` driving it. Simple design
  (YAGNI). (GUI rendering and objc2/native glue are the pragmatic exceptions —
  they can't be unit-tested headlessly; keep their *logic* in testable modules.)
- **Docstrings.** Every function, including private helpers, gets a `///` doc
  comment in Google style adapted to Rust: summary line, blank line,
  description, then `# Arguments`, `# Returns`, `# Errors` / `# Panics` as
  applicable. The docstring is the spec the test pins down.
- **Comments.** None by default. Add an inline comment only when a *specific
  line* would surprise a reader (a bug workaround, a non-obvious invariant).
  Never narrate what the code already says.
- **File size.** Max **250 lines per file**. Split a module that grows past it
  into focused sibling modules (e.g. `gui/detail.rs` + `gui/detail/`).
- **Test layout.** Unit tests live in a `tests/` folder inside each module
  sub-folder (e.g. `src/data/tests/jobs_test.rs`), wired with
  `#[cfg(test)] mod tests;` — not inline `mod tests` blocks. Fixtures captured
  from real `~/.claude` data sit next to the tests that use them.

## Hard rules

- **`~/.claude` is read-only.** Never write, move, or delete anything under it.
  claude-deck's own state lives in `~/.config/claude-deck/`, written atomically
  (`tempfile::NamedTempFile::persist`). Both front-ends share that config, so
  run one at a time.
- **Tolerant parsing.** External schemas (state.json, sessions registry) are
  undocumented and drift across Claude Code versions: every field is
  `Option`/`#[serde(default)]`, unknown fields are ignored, and a parse failure
  of one file must never take down the scan.
- **No tokio.** Plain threads + `std::sync::mpsc`. The TUI ticks with
  `recv_timeout`; the GUI repaints on a watcher-set dirty flag via
  `egui::Context::request_repaint`.

## Architecture map

```
src/
├── lib.rs        crate root: pub mod for every module + home_dir()
├── main.rs       the TUI binary (claude-deck): args, --list
├── bin/gui.rs    the GUI binary (claude-deck-gui) → claude_deck::gui::run()
├── data/         read-only parsers: jobs, live, snapshot, title, time, timeline
├── config/       sections + title overlays: model.rs, store.rs (atomic, XDG)
├── watch/        watcher.rs (notify + debounce), poll.rs (--poll fallback)
├── alert/        transitions.rs (snapshot diff), channel.rs (terminal-notifier/osc/osascript)
├── embed/        pty.rs (portable-pty + vt100), encode.rs, launch.rs (attach vs resume)
├── actions/      resume.rs (tmux / iTerm2 / Terminal.app), clipboard.rs
├── runtime/      the TUI event loop: input, refresh, notify, embed, actions
├── ui/           ratatui TUI views: layout, sidebar, content, statusbar, prompt, help, embed
├── listing/      the --list table renderer
└── gui/          egui desktop app: frame, sidebar/, detail/, terminal/, theme,
                  design (tokens), live (watch+notify), native_notify (UNUserNotificationCenter), open
```

Shared, UI-agnostic core: `data/ config/ watch/ alert/ embed/ actions/`. The
TUI (`app/ ui/ runtime/ listing/`) and the GUI (`gui/`) are parallel front-ends.

## Notes that bite

- **Session state.** A session's display state comes from its job `state.json`
  unless a *live* registry entry overrides it: alive + `status:"busy"` →
  working, `"waiting"` → blocked (needs input), `"idle"` → the job state. This
  is what makes the icon update live and drives notifications.
- **Notifications.** The GUI posts via **`UNUserNotificationCenter`** (objc2) so
  the banner shows claude-deck's own icon; it needs the `.app` to be **ad-hoc
  signed** (`scripts/bundle.sh` does this) and installs a foreground-presentation
  delegate so banners show even when the app is focused. The TUI uses the
  `alert::channel` path (terminal-notifier by absolute path, else osc/osascript).
- **Embedded terminal.** `claude --resume <id>` for ended sessions,
  `claude attach <short>` for live background agents (a live agent owns its
  session and rejects `--resume`). The vt100 parser keeps 5000 lines of
  scrollback; the GUI paints it clipped to its rect.
- **Title precedence:** config overlay > native `name` in state.json >
  truncated `intent`.
