use std::path::Path;

#[cfg(target_os = "macos")]
use std::fs;
#[cfg(target_os = "macos")]
use std::process::Command;

use crate::error::Result;
#[cfg(target_os = "macos")]
use crate::error::UngravityError;

/// Ensures an isolated macOS Keychain exists and is unlocked for the given profile.
/// No-op on Linux and Windows.
pub fn ensure_isolated_keychain(profile_path: &Path) -> Result<()> {
    #[cfg(target_os = "macos")]
    {
        let kc_dir = profile_path.join("Library").join("Keychains");
        let prefs_dir = profile_path.join("Library").join("Preferences");
        let kc_path = kc_dir.join("multigravity.keychain-db");

        if kc_dir
            .symlink_metadata()
            .map(|m| m.file_type().is_symlink())
            .unwrap_or(false)
        {
            return Ok(());
        }

        fs::create_dir_all(&kc_dir)?;
        fs::create_dir_all(&prefs_dir)?;

        if !kc_path.exists() {
            let run_sec = |args: &[&str]| -> Result<()> {
                let out = Command::new("security")
                    .env("HOME", profile_path)
                    .args(args)
                    .output()?;
                if !out.status.success() {
                    let stderr = String::from_utf8_lossy(&out.stderr);
                    return Err(UngravityError::KeychainError(stderr.trim().to_string()));
                }
                Ok(())
            };

            let kc_str = kc_path.to_string_lossy().to_string();
            run_sec(&["create-keychain", "-p", "", &kc_str])?;
            run_sec(&["set-keychain-settings", &kc_str])?;
            run_sec(&["list-keychains", "-d", "user", "-s", &kc_str])?;
            run_sec(&["default-keychain", "-d", "user", "-s", &kc_str])?;
        }

        let kc_str = kc_path.to_string_lossy().to_string();
        let _ = Command::new("security")
            .env("HOME", profile_path)
            .args(["unlock-keychain", "-p", "", &kc_str])
            .output();
    }

    #[cfg(not(target_os = "macos"))]
    {
        let _ = profile_path;
    }

    Ok(())
}
