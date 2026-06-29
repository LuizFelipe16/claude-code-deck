use std::io::Write;
use std::process::{Command, Stdio};

use anyhow::Context;

/// Copies text to the system clipboard; mocked in tests.
pub trait Clipboard {
    /// Places `text` on the clipboard.
    ///
    /// # Arguments
    ///
    /// * `text` - The text to copy.
    ///
    /// # Errors
    ///
    /// When the clipboard write fails.
    fn copy(&self, text: &str) -> anyhow::Result<()>;
}

/// [`Clipboard`] backed by piping text into the macOS `pbcopy` command.
pub struct PbcopyClipboard;

impl Clipboard for PbcopyClipboard {
    /// Pipes `text` to `pbcopy` over stdin and waits for it to finish.
    ///
    /// # Arguments
    ///
    /// * `text` - The text to copy.
    ///
    /// # Errors
    ///
    /// When `pbcopy` cannot be spawned, its stdin is missing, the write
    /// fails, or it exits non-zero.
    fn copy(&self, text: &str) -> anyhow::Result<()> {
        let mut child = Command::new("pbcopy")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .context("failed to spawn pbcopy")?;
        child
            .stdin
            .take()
            .context("pbcopy stdin unavailable")?
            .write_all(text.as_bytes())
            .context("writing to pbcopy")?;
        let status = child.wait().context("waiting for pbcopy")?;
        anyhow::ensure!(status.success(), "pbcopy exited with {status}");
        Ok(())
    }
}
