use std::io::{Read, Write};
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result};
use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};
use vt100::Parser;

/// Lines of scrollback history retained for the embedded terminal.
const SCROLLBACK_LINES: usize = 5000;

/// A child process running inside an embedded pseudo-terminal.
///
/// Owns the pty master, the child handle and a [`vt100::Parser`] fed by a
/// background reader thread, so callers can render the live screen, forward
/// keystrokes and resize. Dropping kills the child.
pub struct EmbeddedSession {
    master: Box<dyn MasterPty + Send>,
    child: Box<dyn Child + Send + Sync>,
    writer: Box<dyn Write + Send>,
    parser: Arc<Mutex<Parser>>,
    rows: u16,
    cols: u16,
}

impl EmbeddedSession {
    /// Spawns a command in a new pty of the given size.
    ///
    /// A reader thread drains the pty into the shared parser until EOF.
    ///
    /// # Arguments
    ///
    /// * `program` - Executable to run (e.g. "claude").
    /// * `args` - Arguments to the executable.
    /// * `cwd` - Working directory; empty means inherit the parent's.
    /// * `rows` - Initial pty height in cells.
    /// * `cols` - Initial pty width in cells.
    ///
    /// # Returns
    ///
    /// The running [`EmbeddedSession`].
    ///
    /// # Errors
    ///
    /// When the pty cannot be opened or the command cannot be spawned.
    pub fn spawn(program: &str, args: &[String], cwd: &str, rows: u16, cols: u16) -> Result<Self> {
        Self::spawn_with_waker(program, args, cwd, rows, cols, Box::new(|| {}))
    }

    /// Spawns a command like [`spawn`](Self::spawn), waking the UI on output.
    ///
    /// `wake` is invoked by the reader thread whenever new output arrives (and
    /// once at EOF), so a GUI can repaint only when the screen actually changes
    /// instead of polling every frame.
    ///
    /// # Arguments
    ///
    /// * `program` - Executable to run (e.g. "claude").
    /// * `args` - Arguments to the executable.
    /// * `cwd` - Working directory; empty means inherit the parent's.
    /// * `rows` - Initial pty height in cells.
    /// * `cols` - Initial pty width in cells.
    /// * `wake` - Called on each chunk of output and at EOF.
    ///
    /// # Returns
    ///
    /// The running [`EmbeddedSession`].
    ///
    /// # Errors
    ///
    /// When the pty cannot be opened or the command cannot be spawned.
    pub fn spawn_with_waker(
        program: &str,
        args: &[String],
        cwd: &str,
        rows: u16,
        cols: u16,
        wake: Box<dyn Fn() + Send>,
    ) -> Result<Self> {
        let pair = native_pty_system()
            .openpty(PtySize {
                rows,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            })
            .context("opening pty")?;
        let mut cmd = CommandBuilder::new(super::env::resolve(program));
        cmd.args(args);
        cmd.env("PATH", super::env::shell_path());
        cmd.env("TERM", "xterm-256color");
        cmd.env("COLORTERM", "truecolor");
        if !cwd.is_empty() {
            cmd.cwd(cwd);
        }
        let child = pair.slave.spawn_command(cmd).context("spawning command")?;
        drop(pair.slave);
        let writer = pair.master.take_writer().context("taking pty writer")?;
        let parser = Arc::new(Mutex::new(Parser::new(rows, cols, SCROLLBACK_LINES)));
        spawn_reader(
            pair.master.try_clone_reader().context("cloning reader")?,
            parser.clone(),
            wake,
        );
        Ok(Self {
            master: pair.master,
            child,
            writer,
            parser,
            rows,
            cols,
        })
    }

    /// Returns the shared parser for rendering the current screen.
    ///
    /// # Returns
    ///
    /// A clone of the `Arc` guarding the [`vt100::Parser`].
    pub fn parser(&self) -> Arc<Mutex<Parser>> {
        self.parser.clone()
    }

    /// Writes input bytes to the pty (forwarded keystrokes).
    ///
    /// # Arguments
    ///
    /// * `bytes` - Raw bytes to send to the child.
    ///
    /// # Errors
    ///
    /// When the write to the pty fails.
    pub fn send(&mut self, bytes: &[u8]) -> Result<()> {
        self.writer.write_all(bytes).context("writing to pty")?;
        self.writer.flush().context("flushing pty")
    }

    /// Resizes the pty and the parser to a new cell grid.
    ///
    /// No-op when the size is unchanged.
    ///
    /// # Arguments
    ///
    /// * `rows` - New height in cells.
    /// * `cols` - New width in cells.
    ///
    /// # Errors
    ///
    /// When the pty resize call fails.
    pub fn resize(&mut self, rows: u16, cols: u16) -> Result<()> {
        if (rows, cols) == (self.rows, self.cols) {
            return Ok(());
        }
        self.master
            .resize(PtySize {
                rows,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            })
            .context("resizing pty")?;
        self.parser
            .lock()
            .unwrap()
            .screen_mut()
            .set_size(rows, cols);
        self.rows = rows;
        self.cols = cols;
        Ok(())
    }

    /// Reports whether the child process is still running.
    ///
    /// # Returns
    ///
    /// `true` while the child has not exited.
    pub fn is_running(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }
}

impl Drop for EmbeddedSession {
    /// Kills the child so no orphaned process outlives the embed.
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Drains a pty reader into the shared parser until EOF.
///
/// `wake` is called after each chunk is processed and once at EOF, so the UI
/// can repaint exactly when the screen changes (and when the child exits).
///
/// # Arguments
///
/// * `reader` - Pty output stream.
/// * `parser` - Shared parser to feed.
/// * `wake` - Signals the UI that the screen advanced.
fn spawn_reader(
    mut reader: Box<dyn Read + Send>,
    parser: Arc<Mutex<Parser>>,
    wake: Box<dyn Fn() + Send>,
) {
    std::thread::spawn(move || {
        let mut buf = [0u8; 8192];
        loop {
            match reader.read(&mut buf) {
                Ok(0) | Err(_) => {
                    wake();
                    break;
                }
                Ok(n) => {
                    parser.lock().unwrap().process(&buf[..n]);
                    wake();
                }
            }
        }
    });
}
