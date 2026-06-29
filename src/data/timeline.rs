use std::fs;
use std::path::Path;

use serde_json::Value;

/// Reads the last `n` human-readable lines of a job's timeline.
///
/// Each line of `~/.claude/jobs/<id>/timeline.jsonl` is a JSON object;
/// the display string is built from its `at` timestamp (clock time) and
/// `detail` field, falling back to the first line of `text`. Corrupt or
/// unusable lines are skipped; a missing file yields an empty list. Order
/// is preserved (oldest first within the tail).
///
/// # Arguments
///
/// * `path` - Path to the `timeline.jsonl` file.
/// * `n` - Maximum number of entries to return.
///
/// # Returns
///
/// Up to `n` display strings, empty when the file is missing or unusable.
pub fn tail(path: &Path, n: usize) -> Vec<String> {
    let Ok(content) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let lines: Vec<String> = content.lines().filter_map(display_line).collect();
    let skip = lines.len().saturating_sub(n);
    lines.into_iter().skip(skip).collect()
}

/// Formats one timeline JSONL line as `HH:MM  <narration>`.
///
/// The clock time is sliced from the RFC3339 `at` string (characters
/// 11..16); a missing or malformed timestamp renders as `--:--`.
///
/// # Arguments
///
/// * `line` - One raw line of the JSONL file.
///
/// # Returns
///
/// The display string, or `None` when the line is not JSON or carries no
/// usable narration.
fn display_line(line: &str) -> Option<String> {
    let value: Value = serde_json::from_str(line).ok()?;
    let body = narration(&value)?;
    let clock = value
        .get("at")
        .and_then(Value::as_str)
        .and_then(|at| at.get(11..16))
        .unwrap_or("--:--");
    Some(format!("{clock}  {body}"))
}

/// Picks the narration of an entry: `detail`, else the first `text` line.
///
/// The `text` fallback is truncated to at most 80 characters with an
/// ellipsis.
///
/// # Arguments
///
/// * `value` - The parsed JSON object of one timeline entry.
///
/// # Returns
///
/// The narration string, or `None` when the entry has neither a non-empty
/// `detail` nor a non-empty `text`.
fn narration(value: &Value) -> Option<String> {
    let detail = value
        .get("detail")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|d| !d.is_empty());
    if let Some(detail) = detail {
        return Some(detail.to_string());
    }
    let text = value.get("text").and_then(Value::as_str)?;
    let first = text.lines().next()?.trim();
    if first.is_empty() {
        return None;
    }
    Some(truncate(first, 80))
}

/// Truncates a string to at most `max` characters, appending an ellipsis.
///
/// # Arguments
///
/// * `s` - The string to truncate.
/// * `max` - Maximum number of characters to keep.
///
/// # Returns
///
/// The original string when it fits, otherwise the first `max` characters
/// followed by `…`.
fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let cut: String = s.chars().take(max).collect();
        format!("{cut}…")
    }
}
