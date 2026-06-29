# Changelog

All notable changes to claude-deck are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/) and the project adheres to
[Semantic Versioning](https://semver.org/).

## [0.1.0] — 2026-06-10

First usable version: an organized, real-time dashboard over Claude Code's
native session data.

### Added
- Read-only data layer parsing `~/.claude/jobs/*/state.json` and the live
  session registry into one ordered, deduplicated snapshot; `--list` table.
- Two-pane TUI: sessions sidebar | content pane with selection-follows-cursor,
  timeline tail, panic-safe terminal restore.
- User-defined sections (Inbox default) with create / rename / delete, move
  between sections, fold, and session rename overlays — persisted atomically
  to `~/.config/claude-deck/config.json`.
- Live FSEvents file watching with a `--poll` mtime fallback.
- macOS notifications on *needs input* and *completed* transitions, with
  channel auto-detection (terminal-notifier / OSC escape / osascript) and a
  first-run self-test.
- Resume a session in a new external terminal (`o`, tmux / iTerm2 /
  Terminal.app / Ghostty aware), copy session id, and a `?` help overlay.
- Embedded conversation: Enter opens the real `claude --resume` session in a
  pty rendered inside the content pane (portable-pty + vt100 + tui-term), with
  raw key forwarding and `Ctrl-]` to exit — works for live blocked agents.

### Notes
- claude-deck never writes to `~/.claude`; all of its own state lives under
  `~/.config/claude-deck/`.
