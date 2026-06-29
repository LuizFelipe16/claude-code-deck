use eframe::egui::{self, Rect, Response};
use vt100::Screen;

use crate::embed::pty::EmbeddedSession;

/// A text-flow selection over the grid, in `(row, col)` cell coordinates.
#[derive(Clone, Copy)]
pub(super) struct Selection {
    anchor: (usize, usize),
    head: (usize, usize),
}

impl Selection {
    /// Builds a selection between two cells.
    ///
    /// # Arguments
    ///
    /// * `anchor` - The cell where the drag started.
    /// * `head` - The cell under the pointer now.
    ///
    /// # Returns
    ///
    /// The selection.
    pub(super) fn new(anchor: (usize, usize), head: (usize, usize)) -> Self {
        Self { anchor, head }
    }

    /// Returns the start and end cells in reading order.
    ///
    /// # Returns
    ///
    /// `(start, end)` with `start <= end`.
    fn bounds(self) -> ((usize, usize), (usize, usize)) {
        if self.anchor <= self.head {
            (self.anchor, self.head)
        } else {
            (self.head, self.anchor)
        }
    }

    /// Reports whether the cell at `(row, col)` falls within the selection.
    ///
    /// Selection flows like text: the first and last rows are bounded by the
    /// anchor/head columns, and full rows in between are selected end to end.
    ///
    /// # Arguments
    ///
    /// * `row` - Zero-based grid row.
    /// * `col` - Zero-based grid column.
    ///
    /// # Returns
    ///
    /// `true` when the cell is selected.
    pub(super) fn contains(self, row: usize, col: usize) -> bool {
        let (start, end) = self.bounds();
        if row < start.0 || row > end.0 {
            return false;
        }
        let lo = if row == start.0 { start.1 } else { 0 };
        let hi = if row == end.0 { end.1 } else { usize::MAX };
        col >= lo && col <= hi
    }
}

/// Tracks click-drag selection over the grid, returning the current one.
///
/// A drag sets the selection from its start cell to the cell under the pointer;
/// a plain click clears it. The selection lives in egui temp memory so it
/// survives between frames.
///
/// # Arguments
///
/// * `ui` - The egui ui, for the pointer and temp memory.
/// * `id` - The terminal pane's unique id, keying its stored selection.
/// * `response` - The terminal widget's interaction response.
/// * `rect` - The grid rectangle.
/// * `char_w` - Cell width in points.
/// * `line_h` - Cell height in points.
///
/// # Returns
///
/// The active selection, if any.
pub(super) fn track(
    ui: &egui::Ui,
    id: egui::Id,
    response: &Response,
    rect: Rect,
    char_w: f32,
    line_h: f32,
) -> Option<Selection> {
    let mem_id = id.with("sel");
    let mut sel = ui
        .data(|d| d.get_temp::<Option<Selection>>(mem_id))
        .flatten();
    if response.drag_started() {
        sel = cell_at(ui, rect, char_w, line_h).map(|cell| Selection::new(cell, cell));
    } else if response.dragged() {
        if let (Some(cell), Some(current)) = (cell_at(ui, rect, char_w, line_h), sel.as_mut()) {
            current.head = cell;
        }
    } else if response.clicked() {
        sel = None;
    }
    ui.data_mut(|d| d.insert_temp(mem_id, sel));
    sel
}

/// Copies the selected text to the clipboard when a copy was requested.
///
/// # Arguments
///
/// * `ui` - The egui ui, for input events and the clipboard.
/// * `session` - The session whose screen is read.
/// * `selection` - The active selection, if any.
/// * `scroll` - The scrollback offset the grid is showing.
pub(super) fn copy(
    ui: &egui::Ui,
    session: &EmbeddedSession,
    selection: Option<Selection>,
    scroll: usize,
) {
    let Some(selection) = selection else {
        return;
    };
    if !ui.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Copy))) {
        return;
    }
    let text = {
        let binding = session.parser();
        let mut parser = binding.lock().unwrap();
        parser.screen_mut().set_scrollback(scroll);
        extract(parser.screen(), selection)
    };
    if !text.is_empty() {
        ui.ctx().copy_text(text);
    }
}

/// Returns the grid cell under the pointer, clamped to non-negative indices.
///
/// # Arguments
///
/// * `ui` - The egui ui whose pointer is read.
/// * `rect` - The grid rectangle.
/// * `char_w` - Cell width in points.
/// * `line_h` - Cell height in points.
///
/// # Returns
///
/// The `(row, col)` cell, or `None` when the pointer position is unknown.
fn cell_at(ui: &egui::Ui, rect: Rect, char_w: f32, line_h: f32) -> Option<(usize, usize)> {
    let pos = ui.input(|i| i.pointer.interact_pos())?;
    let col = ((pos.x - rect.min.x) / char_w).floor().max(0.0) as usize;
    let row = ((pos.y - rect.min.y) / line_h).floor().max(0.0) as usize;
    Some((row, col))
}

/// Extracts the selected text from `screen`, trimming trailing spaces.
///
/// # Arguments
///
/// * `screen` - The vt100 screen to read cells from.
/// * `selection` - The selection to extract.
///
/// # Returns
///
/// The selected text, rows joined by newlines.
pub(super) fn extract(screen: &Screen, selection: Selection) -> String {
    let (rows, cols) = screen.size();
    let (start, end) = selection.bounds();
    let last_row = (rows as usize).saturating_sub(1);
    let last_col = (cols as usize).saturating_sub(1);
    let end_row = end.0.min(last_row);
    let mut out = String::new();
    for row in start.0..=end_row {
        let lo = if row == start.0 { start.1 } else { 0 };
        let hi = (if row == end.0 { end.1 } else { last_col }).min(last_col);
        let mut line = String::new();
        for col in lo..=hi {
            let glyph = screen
                .cell(row as u16, col as u16)
                .map(|c| c.contents())
                .filter(|s| !s.is_empty())
                .unwrap_or(" ");
            line.push_str(glyph);
        }
        out.push_str(line.trim_end());
        if row != end_row {
            out.push('\n');
        }
    }
    out
}
