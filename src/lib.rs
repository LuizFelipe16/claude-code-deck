#![allow(dead_code)]

//! claude-deck core: read-only access to Claude Code's session data plus the
//! user's own sections, renames and notification preferences.
//!
//! The modules here are UI-agnostic and shared by both front-ends: the
//! terminal app (`src/main.rs`) and the desktop GUI (`src/bin/gui.rs`).

pub mod actions;
pub mod alert;
pub mod app;
pub mod config;
pub mod data;
pub mod embed;
pub mod gui;
pub mod listing;
pub mod runtime;
pub mod ui;
pub mod watch;

use std::path::PathBuf;

/// Returns the user's home directory from `$HOME`.
///
/// # Returns
///
/// The home directory, or an empty path when `$HOME` is unset.
pub fn home_dir() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_default())
}
