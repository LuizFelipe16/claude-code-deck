/// Derives the display title of a session from the available name sources.
///
/// Precedence: a non-blank user overlay (claude-deck's own rename, stored in
/// config) wins over the native `name` from state.json, which wins over the
/// first line of the original `intent` prompt truncated to 60 characters.
/// When all sources are missing or blank the title is `"(untitled)"`.
///
/// # Arguments
///
/// * `overlay` - Custom title from claude-deck config, if any.
/// * `name` - Native session name from Claude Code, if any.
/// * `intent` - Original prompt that started the session, if any.
///
/// # Returns
///
/// The title to display for the session.
pub fn derive_title(overlay: Option<&str>, name: Option<&str>, intent: Option<&str>) -> String {
    if let Some(text) = first_non_blank(&[overlay, name]) {
        return text;
    }
    if let Some(intent) = intent {
        let first_line = intent.lines().next().unwrap_or("").trim();
        if !first_line.is_empty() {
            return truncate_chars(first_line, 60);
        }
    }
    "(untitled)".to_string()
}

/// Returns the first candidate that is present and not just whitespace.
///
/// # Arguments
///
/// * `candidates` - Title sources in precedence order.
///
/// # Returns
///
/// The trimmed winning candidate, or `None` when all are blank or absent.
fn first_non_blank(candidates: &[Option<&str>]) -> Option<String> {
    candidates
        .iter()
        .filter_map(|c| c.map(str::trim))
        .find(|t| !t.is_empty())
        .map(str::to_string)
}

/// Truncates a string to a maximum number of characters, adding an ellipsis.
///
/// # Arguments
///
/// * `text` - Input string.
/// * `max` - Maximum number of characters to keep before the ellipsis.
///
/// # Returns
///
/// The original string when it fits, otherwise the first `max` characters
/// followed by `…`.
fn truncate_chars(text: &str, max: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max {
        text.to_string()
    } else {
        let kept: String = chars[..max].iter().collect();
        format!("{kept}…")
    }
}
