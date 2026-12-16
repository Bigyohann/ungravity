use std::env;
use std::path::{Path, PathBuf};

use crate::error::{Result, UngravityError};

/// Returns the root directory storing all profiles and templates.
/// Priority: `UNGRAVITY_HOME` -> `MULTIGRAVITY_HOME` -> `~/AntigravityProfiles`.
pub fn ungravity_home() -> PathBuf {
    if let Ok(val) = env::var("UNGRAVITY_HOME") {
        if !val.trim().is_empty() {
            return PathBuf::from(val);
        }
    }
    if let Ok(val) = env::var("MULTIGRAVITY_HOME") {
        if !val.trim().is_empty() {
            return PathBuf::from(val);
        }
    }
    home_dir().join("AntigravityProfiles")
}

/// Returns the user's real home directory.
/// If `HOME` was overridden to a profile directory (`.../AntigravityProfiles/<profile>`),
/// resolves back to the real home directory so Ungravity never nests inside a profile.
pub fn home_dir() -> PathBuf {
    let raw = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    if let Some(parent) = raw.parent() {
        if parent.file_name().and_then(|n| n.to_str()) == Some("AntigravityProfiles") {
            if let Some(real_home) = parent.parent() {
                return real_home.to_path_buf();
            }
        }
    }
    raw
}

pub fn profile_dir(name: &str) -> PathBuf {
    ungravity_home().join(name)
}

pub fn templates_dir() -> PathBuf {
    ungravity_home().join(".templates")
}

pub fn template_dir(name: &str) -> PathBuf {
    templates_dir().join(name)
}

pub fn user_data_dir(profile_path: &Path) -> PathBuf {
    if cfg!(target_os = "macos") {
        profile_path
            .join("Library")
            .join("Application Support")
            .join("Antigravity")
    } else if cfg!(target_os = "windows") {
        profile_path
            .join("AppData")
            .join("Roaming")
            .join("Antigravity")
    } else {
        profile_path.join(".config").join("Antigravity")
    }
}

pub fn extensions_dir(profile_path: &Path) -> PathBuf {
    profile_path.join(".antigravity").join("extensions")
}

pub fn default_user_data_dir() -> PathBuf {
    user_data_dir(&home_dir())
}

pub fn default_extensions_dir() -> PathBuf {
    extensions_dir(&home_dir())
}

pub fn mac_shortcut_path(name: &str) -> PathBuf {
    home_dir()
        .join("Applications")
        .join(format!("Multigravity {name}.app"))
}

pub fn linux_launcher_dir() -> PathBuf {
    home_dir()
        .join(".local")
        .join("share")
        .join("multigravity")
        .join("launchers")
}

pub fn linux_launcher_path(name: &str) -> PathBuf {
    linux_launcher_dir().join(format!("{name}.sh"))
}

pub fn linux_desktop_path(name: &str) -> PathBuf {
    home_dir()
        .join(".local")
        .join("share")
        .join("applications")
        .join(format!("multigravity-{name}.desktop"))
}

pub fn windows_shortcut_path(name: &str) -> PathBuf {
    let appdata = env::var("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| home_dir().join("AppData").join("Roaming"));
    appdata
        .join("Microsoft")
        .join("Windows")
        .join("Start Menu")
        .join("Programs")
        .join(format!("Multigravity {name}.lnk"))
}

/// Validates a profile or template name (no path traversal, no spaces, safe across OSes).
pub fn validate_name(name: &str) -> Result<()> {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.starts_with('.') || trimmed.contains("..") {
        return Err(UngravityError::InvalidName(name.to_string()));
    }
    let valid = trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'));
    if !valid {
        return Err(UngravityError::InvalidName(name.to_string()));
    }
    Ok(())
}
