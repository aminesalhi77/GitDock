//! OS-specific scan roots, launching helpers, and “pin to desktop” implementations.

pub mod linux;
pub mod macos;
pub mod windows;

use std::path::PathBuf;

use crate::error::Result;
use crate::tool::Tool;

#[cfg(target_os = "linux")]
pub use linux as current;
#[cfg(target_os = "macos")]
pub use macos as current;
#[cfg(target_os = "windows")]
pub use windows as current;
#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
pub use linux as current;

pub fn default_scan_roots() -> Vec<PathBuf> {
    current::default_scan_roots()
}

pub fn hidden_scan_roots() -> Vec<PathBuf> {
    current::hidden_scan_roots()
}

pub fn pin_tool(tool: &Tool, also_desktop: bool) -> Result<PathBuf> {
    current::pin_tool(tool, also_desktop)
}

pub fn resolve_terminal() -> Option<(String, Vec<String>)> {
    current::resolve_terminal()
}

pub fn open_target(target: &str) -> Result<()> {
    current::open_target(target)
}

pub fn desktop_dir() -> Option<PathBuf> {
    current::desktop_dir()
}
