# claude-deck — Design System

The visual system for claude-deck: a calm, dark, monospace operator's console for
managing many Claude Code sessions. Layout and polish are inspired by
[HiveTerm](https://hiveterm.com); the identity is claude-deck's own — **dark, JetBrains
Mono, a single scarce cyan accent**. Every value maps 1:1 to egui primitives (flat
fills, 1px strokes, uniform radii, Unicode glyphs, one soft shadow for menus).

> Source of truth for the tokens is `src/gui/design.rs`. The rendered mockups live in
> [`design-system.html`](./design-system.html) (open in a browser). This doc is the
> text reference; keep it in sync with `design.rs` when tokens change.

---

## 1. Identity & principles

- **Dark only.** Real terminals are embedded; a light theme would clash.
- **Monospace everywhere.** JetBrains Mono is the only family — chrome, data, and the
  terminal share one grid. (Single Regular weight is shipped; hierarchy is carried by
  size + the ink scale, not font weight.)
- **One accent, scarce.** Cyan `#29b8db` marks only: the primary action, the 2px
  selection / focus cap, the "working" glyph, and "● live". Nothing else is colored.
- **Elevation by surface-lift, not shadow.** `canvas → surface-1 → surface-2`. The
  single drop shadow is reserved for popovers / the context menu.
- **4 / 8 px grid.** All spacing, sizes, and radii sit on it.

---

## 2. Color tokens (sRGB hex — used verbatim, `design.rs`)

### Surfaces — flat surface-lift elevation
| Token | Hex | Use |
|---|---|---|
| `CANVAS` | `#161616` | Central pane, sidebar, top bar — the base plane |
| `SURFACE_1` | `#242424` | Inputs, secondary buttons, selected-row rest fill |
| `SURFACE_2` | `#323232` | Hover lift on surface-1, dropdown item hover |
| `BELOW_CANVAS` | `#121212` | Recessed input wells |
| `TERM_HEADER` | `#0d0d0d` | Terminal body + per-pane header strip; primary-button ink |
| `SECTION_BG` | `#101010` | Recessed sidebar section-header band |

### Lines & dividers
| Token | Hex | Use |
|---|---|---|
| `BORDER` | `#2a2a2a` | Window border, button/input outlines, menu edge |
| `DIVIDER` | `#1c1c1c` | Top-bar underline, sidebar↔pane split, column dividers, footer rule |
| `HAIRLINE` | `#242424` | Section-band rules, field separators |

### Ink — binary-leaning grayscale
| Token | Hex | Use |
|---|---|---|
| `INK` | `#f0f0f0` | Primary text; selected / hovered row title |
| `VALUE` | `#d8d8d8` | Read-only field values, terminal grid text |
| `TITLE_UNSEL` | `#c4c4c4` | Resting session-row title; pane-header title |
| `NAME` | `#cfcfcf` | Section-header name |
| `INK_MUTED` | `#999999` | Hints, secondary status, empty-state text |
| `LABEL` | `#777777` | Uppercase field labels, caret |
| `CAPTION` | `#6a6a6a` | Captions, count pills, stale chip, "ended" marker |

### Accent — one cyan, principal & scarce
| Token | Hex | Use |
|---|---|---|
| `ACCENT` | `#29b8db` | Primary button, 2px selection/focus cap, working glyph, ● live |
| `ACCENT_HOVER` | `#45c3e4` | Hovered primary button (accent +8% L) |
| `ACCENT_DIM` | `#103a46` | Selection-highlight background |

### Status — semantic hue + Unicode glyph
| State | Glyph | Token | Hex |
|---|---|---|---|
| blocked (needs input) | ● `●` | `GLYPH_BLOCKED` | `#d08a7d` |
| working (running) | ◐ `◐` | `ACCENT` | `#29b8db` |
| idle (waiting) | ○ `○` | `GLYPH_IDLE` | `#8a8a8a` |
| done (complete) | ✓ `✓` | `GLYPH_DONE` | `#7fb08e` |
| failed (errored) | ✗ `✗` | `GLYPH_FAILED` | `#c47c6f` |
| stopped / other | ■ `■` | `GLYPH_IDLE` | `#8a8a8a` |

### Interaction backgrounds
`HOVER_UNSEL #1e1e1e` · `HOVER_SEL #282828` · `HEADER_HOVER #1b1b1b` · `RAIL #232323`
(timeline) · `SEP #2f2f2f`.

---

## 3. Type scale — JetBrains Mono

One family (`assets/fonts/JetBrainsMono-Regular.ttf`), mapped to egui's Monospace **and**
Proportional families in `theme.rs`. Sizes are points; `design.rs` `SIZE_*` constants.

| Role | Const | px | Color | Notes |
|---|---|---|---|---|
| Detail / pane title | `SIZE_TITLE` | 15 | `INK` | |
| Status glyph | `SIZE_GLYPH` | 16 | semantic | kept large for legibility (see §8) |
| Session-row title | `SIZE_ROW` | 13 | `TITLE_UNSEL` → `INK` selected/hover | |
| Section-header name | `SIZE_SECTION` | 12 | `NAME` → `INK` hover | uppercase |
| Body / value / button | `SIZE_VALUE` | 12 | `VALUE` / per-button | |
| Caption / count pill | `SIZE_CAPTION` | 11 | `CAPTION` | |
| Small label | `SIZE_LABEL` | 10 | `LABEL` | uppercase field labels |
| Terminal grid | — | 13 | `VALUE` | `terminal.rs FONT_SIZE` |

*(The generated spec assigns weights 400/500/700 per role; since only Regular ships, the
scale is realized through size + the ink colors above.)*

---

## 4. Geometry

**Radii** (`design.rs`): `R_WINDOW` 10 (app window) · `R_CARD` 8 (cards, menus,
popovers) · `R_BUTTON` 6 (buttons) · `R_CHIP` 4 (chips, pills, inputs, badges).

**Strokes:** 1px borders/hairlines; 2px for the selection cap, focus cap, and focus ring.

**Spacing (4/8 grid):** 4 (glyph↔text, chip inset) · 8 (icon↔label, control gaps) · 12
(row/control padding) · 16 (pane padding, group spacing) · 24 (section gaps, card
padding) · 32 (pane gutters) · 48 (major separation). egui `item_spacing` 8, `button_padding` 12×8.

**Elevation:** the one allowed shadow — `offset 0,8 · blur 24 · rgba(0,0,0,0.5)` —
`visuals.popup_shadow`, popovers/menus only. All other depth is surface-lift.

---

## 5. Layout model

**Window:** dark, 1px `BORDER`, radius 10. A resizable left sidebar (180–420px, default
240) beside a central pane.

**Board mode (no terminals open):**
- 52px top bar — New-section input · "Add Section" (secondary) · semantic status line ·
  "New session" (primary).
- Sidebar = the session board (sections + rows).
- Central pane = the detail view (or the "Select a session" empty state).

**Session mode (terminals open):**
- **No top bar** — panes reclaim the full height.
- **Close** lives in a **sidebar footer** (full-width danger button, top rule).
- **VS Code** lives in the **row right-click menu**.
- Central pane = 1–3 resizable terminal columns.

---

## 6. Components

- **Buttons** (`widgets.rs`, h30/r6, 12pt): `Primary` filled `ACCENT` / `TERM_HEADER`
  ink, hover `ACCENT_HOVER`; `Secondary` `SURFACE_1` + `BORDER` / `INK`, hover
  `SURFACE_2`; `Danger` transparent + `BORDER` / `GLYPH_FAILED`, hover `HOVER_UNSEL` +
  `GLYPH_FAILED` border; `DangerConfirm` filled `GLYPH_FAILED` / `CANVAS` (2-click
  confirm). `button` auto-widths; `button_full` fills the available width.
- **Text input** (`BELOW_CANVAS` well, `BORDER`, r4, 10×6 margin).
- **Section header** (`sidebar/section.rs`, h28): `SECTION_BG` band (hover
  `HEADER_HOVER`), top+bottom `HAIRLINE` rules, caret ▾/▸ (12pt), name (12pt `NAME`,
  uppercase), bordered count pill (h18, r4, `CAPTION`).
- **Session row** (`sidebar/row.rs`, h34, in a 4px-padded group): 16pt status glyph in a
  14px cell · 8 gap · 13pt title · optional stale chip (h16, r4, `CAPTION`). Hover =
  `HOVER_UNSEL` r4; selected = `SURFACE_1` + 2px `ACCENT` left cap, trailing corners r4,
  content shifted 2px (no reflow); selected+hover = `HOVER_SEL`.
- **Context menu** (egui, r8 + the one shadow): "▶ Attach/Resume in App",
  "↗ Open in VS Code" (session mode).
- **Detail pane** (`detail.rs`): 16pt glyph · 15pt title · bordered **badge chip**
  (semantic hue, h20, r4); action row (Primary / Secondary / right-aligned 2-click
  Danger Remove); title well + Rename (secondary) + section dropdown; stacked
  label-over-value fields (10pt uppercase `LABEL`, 12pt `VALUE`); timeline rail (1px
  `RAIL`, semantic dots, time caption + value).
- **Terminal panes** (`panes.rs`, `terminal.rs`): body `TERM_HEADER` `#0d0d0d`, grid 13.
  With 2+ panes each column gets a header — a 2px cyan focus cap (transparent when
  unfocused) over a 28px strip with the pane title (`TITLE_UNSEL`) + ● live / "ended ·
  ↵ close". Dividers stay neutral 1px regardless of focus.
- **Empty states:** "No sessions yet" (empty board), "Select a session on the left"
  (no selection) — centered, `INK_MUTED`.

---

## 7. Where it lives (egui mapping)

| File | Responsibility |
|---|---|
| `src/gui/design.rs` | All color / size / radius tokens + glyph helpers |
| `src/gui/theme.rs` | Fonts, text styles, widget visuals, radii, popup shadow |
| `src/gui/widgets.rs` | The button system (`button`, `button_full`, `Kind`) |
| `src/gui/frame.rs` | Window layout, board top bar, sidebar footer, central routing |
| `src/gui/sidebar.rs` + `sidebar/{section,row}.rs` | Session board |
| `src/gui/panes.rs` | Terminal split + per-pane headers |
| `src/gui/terminal.rs` | vt100 grid rendering |
| `src/gui/detail.rs` + `detail/{fields,badge,timeline}.rs` | Detail pane |
| `src/gui/status.rs`, `create.rs` | Status line, New-session button |

---

## 8. Deliberate deviations from the generated spec

Where the generated design clashed with the product's needs or prior user decisions, the
implementation wins — recorded here so they aren't "fixed" by mistake:

- **Status glyphs 16px** (spec: 12) — kept large; small glyphs were reported as hard to
  read.
- **Section caret ~12px** (spec: 9) — kept visible per the same preference.
- **Close stays red / Danger** (spec: neutral secondary) — explicit user preference.
- **Section titles gray `NAME`** (followed the spec, reversing an earlier cyan choice) —
  preserves cyan scarcity.
- **🔔 test button kept** (spec omits it) — it's a working notification affordance.
- **Detail fields stay stacked** (spec: a 4-col metadata grid) — claude-deck's real
  fields (detail / intent / result) are long free text, not short metadata; the design's
  label-over-value styling is applied to the stacked layout instead.
- **Single JetBrains Mono Regular** (spec: 3 weights) — per user request; no Medium/Bold
  TTFs embedded.
