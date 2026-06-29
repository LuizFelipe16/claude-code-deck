use std::path::{Path, PathBuf};

use anyhow::Context;

use crate::config::model::Config;

/// Loads and saves the persisted [`Config`] at a fixed path.
pub struct Store {
    path: PathBuf,
}

impl Store {
    /// Creates a store reading and writing the config file at `path`.
    ///
    /// # Arguments
    ///
    /// * `path` - Location of the config file.
    ///
    /// # Returns
    ///
    /// A store bound to `path`.
    pub fn new(path: PathBuf) -> Store {
        Store { path }
    }

    /// Computes the default config file location from the real environment.
    ///
    /// XDG-first even on macOS: `$XDG_CONFIG_HOME/claude-deck/config.json`
    /// when set and non-empty, else `$HOME/.config/claude-deck/config.json`.
    ///
    /// # Returns
    ///
    /// The default path for claude-deck's config file.
    pub fn default_path() -> PathBuf {
        let xdg = std::env::var("XDG_CONFIG_HOME").ok();
        let home = std::env::var("HOME")
            .map(PathBuf::from)
            .ok()
            .or_else(|| directories::BaseDirs::new().map(|b| b.home_dir().to_path_buf()))
            .unwrap_or_default();
        path_from(xdg.as_deref(), &home.to_string_lossy())
    }

    /// Loads the config, tolerating a missing or corrupt file.
    ///
    /// A missing file yields the default config. A file that cannot be read
    /// or parsed is moved aside to `<path>.bak` (best-effort) and the default
    /// is returned together with a warning mentioning the backup.
    ///
    /// # Returns
    ///
    /// The loaded (or default) config and an optional warning message.
    pub fn load(&self) -> (Config, Option<String>) {
        let bytes = match std::fs::read(&self.path) {
            Ok(bytes) => bytes,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                return (Config::default(), None);
            }
            Err(err) => return (Config::default(), Some(self.move_aside(&err.to_string()))),
        };
        match serde_json::from_slice(&bytes) {
            Ok(config) => (config, None),
            Err(err) => (Config::default(), Some(self.move_aside(&err.to_string()))),
        }
    }

    /// Moves the bad config file aside and builds the warning message.
    ///
    /// The rename is best-effort: a failure to move still yields a warning.
    ///
    /// # Arguments
    ///
    /// * `reason` - Why the file could not be used.
    ///
    /// # Returns
    ///
    /// A warning mentioning the `.bak` path the file was moved to.
    fn move_aside(&self, reason: &str) -> String {
        let bak = PathBuf::from(format!("{}.bak", self.path.display()));
        let _ = std::fs::rename(&self.path, &bak);
        format!(
            "config at {} could not be used ({reason}); moved aside to {} and defaults loaded",
            self.path.display(),
            bak.display()
        )
    }

    /// Saves the config atomically as pretty-printed JSON.
    ///
    /// Parent directories are created as needed. The bytes are written to a
    /// temp file in the same directory, fsynced, then renamed over the
    /// target; the target is never written in place.
    ///
    /// # Arguments
    ///
    /// * `config` - The config to persist.
    ///
    /// # Errors
    ///
    /// Any I/O or serialization failure along the way.
    pub fn save(&self, config: &Config) -> anyhow::Result<()> {
        let parent = self
            .path
            .parent()
            .context("config path has no parent directory")?;
        std::fs::create_dir_all(parent)?;
        let tmp = tempfile::NamedTempFile::new_in(parent)?;
        serde_json::to_writer_pretty(tmp.as_file(), config)?;
        tmp.as_file().sync_all()?;
        tmp.persist(&self.path)?;
        Ok(())
    }
}

/// Resolves the config path from explicit environment values.
///
/// # Arguments
///
/// * `xdg` - Value of `XDG_CONFIG_HOME`, if set.
/// * `home` - Value of `HOME`.
///
/// # Returns
///
/// `<xdg>/claude-deck/config.json` when `xdg` is set and non-empty, else
/// `<home>/.config/claude-deck/config.json`.
pub fn path_from(xdg: Option<&str>, home: &str) -> PathBuf {
    let base = match xdg {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => Path::new(home).join(".config"),
    };
    base.join("claude-deck").join("config.json")
}
