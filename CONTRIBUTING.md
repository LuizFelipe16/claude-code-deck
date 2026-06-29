# Contributing to claude-deck

Thanks for your interest! claude-deck is a Rust app (a shared library + a
terminal TUI and a native macOS desktop GUI) that organizes Claude Code
sessions. Contributions are welcome.

## Platform

The desktop GUI, the `.app` bundle, and the notification code are **macOS-only**
(they use AppKit/UserNotifications via objc2). The terminal TUI and the core
library build and run on macOS; other platforms are not currently supported.

## Setup

```sh
git clone https://github.com/LuizFelipe16/claude-code-deck.git
cd claude-deck
cargo run --bin claude-deck          # the terminal TUI
cargo run --bin claude-deck-gui      # the desktop GUI
bash scripts/bundle.sh               # build dist/claude-deck.app
```

claude-deck reads `~/.claude` strictly read-only; its own state lives in
`~/.config/claude-deck/`.

## Before you open a PR

Run the same checks CI runs — they must all pass:

```sh
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
```

## Engineering conventions (please follow)

These are enforced in review (full detail in [`CLAUDE.md`](CLAUDE.md)):

- **Test-first (TDD).** New behavior comes with a failing test that drives it.
  Tests live in a `tests/` folder per module (`src/<module>/tests/...`).
- **Docstrings.** Every function gets a `///` doc comment (summary, then
  `# Arguments` / `# Returns` / `# Errors` as applicable).
- **No narrating comments.** Inline comments only where a line would surprise.
- **≤250 lines per file.** Split modules that grow past it.
- **Tolerant parsing.** Claude Code's on-disk schemas are undocumented and
  drift — every field `Option`/`#[serde(default)]`, unknown fields ignored, one
  bad file never crashes the scan.
- **No tokio.** Plain threads + `std::sync::mpsc`.

## Commits & PRs

- Scoped conventional commits, e.g. `feat(gui): ...`, `fix(data): ...`.
- Keep PRs focused; describe what changed and how you verified it.
- For UI changes, a screenshot helps (the GUI can't be tested headlessly).

## Reporting bugs / ideas

Open an issue with what you expected, what happened, your macOS version, and —
for the TUI — your terminal. For session-data parsing bugs, the shape of the
offending `~/.claude/jobs/<id>/state.json` (with anything sensitive redacted)
is very helpful.
