use std::path::Path;
use std::sync::OnceLock;

/// The PATH used to find and run embedded commands, computed once.
static PATH: OnceLock<String> = OnceLock::new();

/// Returns a PATH that finds user-installed CLIs from any launch context.
///
/// A GUI app launched from the Dock inherits a minimal PATH
/// (`/usr/bin:/bin:…`) that omits where tools like `claude` are installed.
/// This prepends the common install directories to the inherited PATH so
/// commands resolve whether the app was opened from the Dock or a shell.
///
/// # Returns
///
/// The colon-separated PATH string.
pub(crate) fn shell_path() -> &'static str {
    PATH.get_or_init(build_path)
}

/// Builds the augmented PATH: common install dirs then the inherited PATH.
///
/// # Returns
///
/// The colon-separated PATH string.
fn build_path() -> String {
    let home = std::env::var("HOME").unwrap_or_default();
    let mut dirs: Vec<String> = [
        ".local/bin",
        ".claude/local",
        ".bun/bin",
        ".npm-global/bin",
        ".cargo/bin",
    ]
    .iter()
    .map(|d| format!("{home}/{d}"))
    .collect();
    dirs.push("/opt/homebrew/bin".to_string());
    dirs.push("/usr/local/bin".to_string());
    if let Ok(inherited) = std::env::var("PATH") {
        dirs.push(inherited);
    }
    dirs.join(":")
}

/// Resolves a bare program name to an absolute path via [`shell_path`].
///
/// A program that already contains a `/` is returned unchanged. A bare name
/// that resolves nowhere is returned as-is, leaving the spawn to fail
/// visibly rather than silently rewriting it.
///
/// # Arguments
///
/// * `program` - The command to resolve.
///
/// # Returns
///
/// The absolute path when found, else the input unchanged.
pub(crate) fn resolve(program: &str) -> String {
    if program.contains('/') {
        return program.to_string();
    }
    for dir in shell_path().split(':') {
        let candidate = Path::new(dir).join(program);
        if is_executable(&candidate) {
            return candidate.to_string_lossy().into_owned();
        }
    }
    program.to_string()
}

/// Reports whether `path` is an executable regular file.
///
/// # Arguments
///
/// * `path` - Candidate file path.
///
/// # Returns
///
/// `true` for an existing regular file with any execute bit set.
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path)
        .map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}
