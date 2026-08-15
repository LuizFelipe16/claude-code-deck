<p align="center">
  <img src="assets/icon.png" width="120" alt="claude-deck" />
</p>

<h1 align="center">claude-deck</h1>

<p align="center"><em>Mission control for your Claude Code sessions — on the desktop or in the terminal.</em></p>

<p align="center">
  <a href="https://github.com/LuizFelipe16/claude-code-deck/actions/workflows/ci.yml">
    <img src="https://github.com/LuizFelipe16/claude-code-deck/actions/workflows/ci.yml/badge.svg" alt="CI" />
  </a>
</p>

When you run several [Claude Code](https://claude.com/claude-code) agents at once,
you lose the thread: which one is **waiting on you**, which **finished**, which is
still **working**? Claude Code's built-in agents view lists them, but it can't sort
them into your own buckets, rename them to something memorable, or reliably ping you
when one needs input.

**claude-deck** does. It reads Claude Code's own data under `~/.claude` (strictly
read-only) and gives you a board: your own **sections** ("Working Today", "Working
Tomorrow"…), **renamed** titles, **live status** as agents move between working /
needs-input / done, **native notifications** the moment one needs you, and — when you
want to jump in — the real `claude` conversation **embedded right in the app**. It
ships as both a native **desktop app** and a **terminal TUI**.

![claude-deck desktop app](assets/screenshot.png)

> **macOS only.** The desktop app, the `.app` bundle and notifications use macOS
> frameworks; the terminal TUI also targets macOS.

## Requirements

- **macOS** (Apple Silicon or Intel).
- **[Claude Code](https://claude.com/claude-code)** installed — claude-deck reads its
  local session data and shells out to the `claude` CLI to resume/attach sessions.
- **[Rust](https://rustup.rs)** toolchain, to build from source.

## Features

- **Two-pane board** — sessions sidebar | content pane; selection follows the
  cursor, so switching sessions never needs an enter/back cycle
- **Manual sections** — boards like "Working Today" / "Working Tomorrow"; move
  sessions between them; new sessions land in Inbox
- **Rename sessions** — overlay titles stored in claude-deck's own config;
  Claude's files are never touched
- **Live updates** — the board reflects each agent's status the moment it changes,
  no refresh button
- **macOS notifications** — a banner the moment a session *needs input* or *completes*
- **Embedded conversation** — Enter opens the real `claude` session *inside*
  the board (an embedded terminal); type to it live, even a blocked agent;
  `Ctrl-]` returns to the board
- **Split terminals (desktop)** — open up to **three** sessions side-by-side as
  resizable panes; drag the dividers to resize, click a pane to focus it, and
  each pane carries its own title and live/ended marker
- **Right-click a session (desktop)** — a context menu with *Attach/Resume in
  App* and *Open in VS Code*
- **External resume** — `o` opens `claude --resume <id>` in a new terminal
  tab in the session's directory; `y` copies the session id

## Two front-ends

claude-deck ships as a shared `claude_deck` library with two binaries over the
same data and config:

- **`claude-deck`** — the terminal TUI (full-featured, incl. the embedded
  conversation view):

  ```
   claude-deck                                            2 need input · 1 working
  ─────────────────────────────────┬────────────────────────────────────────────────
   ▾ WORKING TODAY (3)             │  fix-login-redirect                  ● blocked
     ● fix-login-redirect         ◀│  waiting: permission prompt              2m ago
     ◐ refactor-intervals          │  intent    fix the login redirect loop
     ✓ copy-pass                   │  cwd       ~/projects/web-app
   ▾ WORKING TOMORROW (1)          │  branch    fix/login-redirect
     ○ migrate auth to PKCE        │  timeline
   ▾ INBOX (2)                     │  14:21  ran test suite (4/7 passing)
     ● specs viewer phase 2        │  14:24  blocked on permission prompt
  ─────────────────────────────────┴────────────────────────────────────────────────
   j/k select · J/K move · s/e/d section · r rename · ⏎ open · o resume · ? help · q quit
  ```

- **`claude-deck-gui`** — a native desktop window (egui) with a terminal-style
  design (dark canvas, **JetBrains Mono**, a single scarce cyan accent — see
  [`docs/design-system.md`](docs/design-system.md)): sessions grouped by
  sections, create/delete sections, move via dropdown, inline rename, live
  auto-refresh, and **up to three `claude` sessions embedded side-by-side** as
  resizable panes (Attach/Resume in App). When terminals are open the panes take
  the full window — Close lives in the sidebar footer and *Open in VS Code* in
  the row's right-click menu. Native macOS notifications carry claude-deck's own
  icon. Packaged as `dist/claude-deck.app` with a custom dock icon.

Both read `~/.claude` (read-only) and share `~/.config/claude-deck/config.json`,
so run **one at a time** to avoid clobbering saves.

## Install

### Download (recommended)

Grab the latest build from the
[**Releases**](https://github.com/LuizFelipe16/claude-code-deck/releases/latest) page:

- **`claude-deck-<version>-macos.app.zip`** — the desktop app. Unzip and drag
  `claude-deck.app` into `/Applications`.
- **`claude-deck-<version>-macos-bin.tar.gz`** — the command-line binaries
  (`claude-deck` TUI and `claude-deck-gui`). Extract and move them somewhere on
  your `PATH`, e.g. `/usr/local/bin`. Run outside a `.app` bundle this way,
  `claude-deck-gui` still opens and works, but skips native notification
  banners (no bundle for macOS to attribute them to) — use the `.app.zip`
  above if you want those.

The app is ad-hoc signed, not notarized, so macOS blocks it on first launch.
Either **right-click the app → Open** and confirm once, or clear the quarantine
flag from a terminal:

```sh
xattr -dr com.apple.quarantine /Applications/claude-deck.app
```

### Build from source

Requires a Rust toolchain ([rustup](https://rustup.rs)).

```sh
git clone https://github.com/LuizFelipe16/claude-code-deck.git
cd claude-deck
cargo install --path .          # installs the claude-deck TUI on your PATH
bash scripts/bundle.sh          # builds dist/claude-deck.app (desktop)
```

Run the TUI with `claude-deck`. **Always launch the GUI as the app bundle**
(`open dist/claude-deck.app`, or from Finder/Spotlight) — a bare
`claude-deck-gui` binary outside a `.app` (e.g. from `cargo install` or
`cargo run`) has no bundle for macOS to hand to `UNUserNotificationCenter`
and exits immediately.

### Cutting a release (maintainers)

CI runs tests, clippy and fmt on every push (macOS). Pushing a `v*` tag builds
and publishes a GitHub release with the `.app` bundle and standalone binaries:

```sh
git tag v0.2.0 && git push origin v0.2.0
```

## Usage

```sh
claude-deck            # launch the dashboard
claude-deck --list     # print all sessions as a table and exit
claude-deck --poll     # force mtime polling instead of FSEvents
```

### Keybindings

| Key | Action |
| --- | --- |
| `j` / `k` | Select session (content updates instantly) |
| `J` / `K` | Move selected session to next / previous section |
| `s` | Create a section |
| `e` / `d` | Rename / delete the section under the cursor |
| `Space` | Fold / unfold a section |
| `r` | Rename the selected session |
| `Enter` | Open the session as an embedded conversation |
| `Ctrl-]` | Exit the embedded conversation, back to the board |
| `o` | Resume the session in a new external terminal |
| `y` | Copy the session id |
| `Tab` | Toggle focus to the content pane (then `j/k` scrolls) |
| `?` | Help overlay |
| `q` | Quit |

Sections and renames persist in `~/.config/claude-deck/config.json` across
restarts.

## Notifications & permissions

You get a notification when a session needs input (blocked) or completes (done).

- **Desktop app (`.app`)**: posts notifications natively via
  `UNUserNotificationCenter`, so the banner shows claude-deck's own icon. This
  needs the app bundle to be ad-hoc code-signed — `scripts/bundle.sh` does that
  automatically (no Apple account; local notifications need no entitlement). A
  foreground-presentation delegate makes banners show even when claude-deck is
  the active window. First launch asks for notification permission — allow it.
- **TUI**: uses `terminal-notifier` (installed via `brew install
  terminal-notifier`) by absolute path, falling back to OSC escapes on
  Ghostty/kitty/iTerm2/WezTerm, else `osascript`.

Resuming a session in an external terminal uses AppleScript, which triggers a
one-time macOS Automation permission prompt — expected, allow it once.

## How it works

Two read-only sources — `~/.claude/jobs/*/state.json` (background jobs) and
`~/.claude/sessions/*.json` (the live pid registry, foreground + background)
— feed a watcher thread. Any change triggers a rescan into an immutable
snapshot; diffing consecutive snapshots yields the transitions that drive UI
refresh and notifications. User intent (sections, titles, preferences) lives
in `~/.config/claude-deck/`, written atomically.

## Development

Engineering conventions — TDD, docstrings, file-size caps, test layout — are
defined in [`CLAUDE.md`](CLAUDE.md). The GUI design system is documented in
[`docs/design-system.md`](docs/design-system.md). The phased plan lives in
`.plan/` (local only).

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt
```

## Status

Complete (**v0.2.0**): the TUI (data layer, two-pane board, sections & rename,
live watching & notifications, resume, embedded conversation) and a native egui
desktop app — a HiveTerm-inspired, JetBrains Mono reskin with up to three
resizable embedded terminal panes, a right-click session menu, live status,
native notifications carrying the app icon, and a packaged `.app`. See
[`docs/design-system.md`](docs/design-system.md) for the design system.

## License

MIT
