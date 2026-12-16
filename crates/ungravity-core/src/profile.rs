use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::error::{Result, UngravityError};
use crate::fs_utils;
use crate::keychain;
use crate::metadata::{self, ProfileKind, ProfileMetadata};
use crate::paths;
use crate::process::{self, RunningInstance};
use crate::shortcut;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileInfo {
    pub metadata: ProfileMetadata,
    pub path: PathBuf,
    pub size_bytes: u64,
    pub size_human: String,
    pub running: Option<RunningInstance>,
}

#[derive(Debug, Clone, Default)]
pub struct CreateProfileOptions {
    pub auth_only: bool,
    pub from_template: Option<String>,
    pub color: Option<String>,
    pub emoji: Option<String>,
    pub description: Option<String>,
    pub create_shortcut: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UpdateMetadataOptions {
    pub color: Option<String>,
    pub emoji: Option<String>,
    pub description: Option<String>,
    pub email: Option<String>,
}

/// Lists all profiles in `ungravity_home()`, sorted alphabetically.
pub fn list_profiles() -> Result<Vec<ProfileInfo>> {
    let base = paths::ungravity_home();
    if !base.exists() {
        return Ok(Vec::new());
    }

    let running_map = process::running_profiles();
    let mut profiles = Vec::new();

    for entry in fs::read_dir(&base)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(name) = entry.file_name().to_str().map(|s| s.to_string()) else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }

        let meta = metadata::load_metadata(&name, &path);
        let size_bytes = cached_dir_size(&path);
        let running = running_map.get(&name).cloned();

        profiles.push(ProfileInfo {
            metadata: meta,
            path,
            size_bytes,
            size_human: fs_utils::format_bytes(size_bytes),
            running,
        });
    }

    profiles.sort_by(|a, b| a.metadata.name.cmp(&b.metadata.name));
    Ok(profiles)
}

pub fn get_profile(name: &str) -> Result<ProfileInfo> {
    paths::validate_name(name)?;
    let path = paths::profile_dir(name);
    if !path.is_dir() {
        return Err(UngravityError::ProfileNotFound(name.to_string()));
    }

    let meta = metadata::load_metadata(name, &path);
    let size_bytes = cached_dir_size(&path);
    let running = process::running_profiles().get(name).cloned();

    Ok(ProfileInfo {
        metadata: meta,
        path,
        size_bytes,
        size_human: fs_utils::format_bytes(size_bytes),
        running,
    })
}

pub fn create_profile(name: &str, opts: CreateProfileOptions) -> Result<ProfileInfo> {
    paths::validate_name(name)?;
    let profile_path = paths::profile_dir(name);
    if profile_path.exists() {
        return Err(UngravityError::ProfileAlreadyExists(name.to_string()));
    }

    if let Some(ref tpl_name) = opts.from_template {
        paths::validate_name(tpl_name)?;
        let tpl_path = paths::template_dir(tpl_name);
        if !tpl_path.is_dir() {
            return Err(UngravityError::TemplateNotFound(tpl_name.to_string()));
        }
        fs_utils::copy_dir_recursive(&tpl_path, &profile_path)?;
        create_profile_layout(&profile_path)?;
    } else if opts.auth_only {
        create_auth_only_layout(&profile_path)?;
    } else {
        create_profile_layout(&profile_path)?;
    }

    let kind = if opts.auth_only && opts.from_template.is_none() {
        ProfileKind::AuthOnly
    } else {
        ProfileKind::Full
    };

    let mut meta = ProfileMetadata::new(name, kind);
    if let Some(color) = opts.color {
        meta.color = color;
    }
    if let Some(emoji) = opts.emoji {
        meta.emoji = emoji;
    }
    if let Some(desc) = opts.description {
        meta.description = Some(desc);
    }
    metadata::save_metadata(&profile_path, &meta)?;

    if opts.create_shortcut {
        let _ = shortcut::create_shortcut(name);
    }

    get_profile(name)
}

pub fn delete_profile(name: &str) -> Result<()> {
    paths::validate_name(name)?;
    let profile_path = paths::profile_dir(name);
    if !profile_path.is_dir() {
        return Err(UngravityError::ProfileNotFound(name.to_string()));
    }
    let _ = shortcut::remove_shortcut(name);
    crate::icon::remove_profile_app_bundle(name);
    fs::remove_dir_all(&profile_path)?;
    Ok(())
}

pub fn rename_profile(old_name: &str, new_name: &str) -> Result<ProfileInfo> {
    paths::validate_name(old_name)?;
    paths::validate_name(new_name)?;

    let old_path = paths::profile_dir(old_name);
    let new_path = paths::profile_dir(new_name);
    if !old_path.is_dir() {
        return Err(UngravityError::ProfileNotFound(old_name.to_string()));
    }
    if new_path.exists() {
        return Err(UngravityError::ProfileAlreadyExists(new_name.to_string()));
    }

    let _ = shortcut::remove_shortcut(old_name);
    crate::icon::remove_profile_app_bundle(old_name);
    fs::rename(&old_path, &new_path)?;

    let mut meta = metadata::load_metadata(new_name, &new_path);
    meta.name = new_name.to_string();
    metadata::save_metadata(&new_path, &meta)?;

    let _ = shortcut::create_shortcut(new_name);
    get_profile(new_name)
}

pub fn clone_profile(source: &str, target: &str) -> Result<ProfileInfo> {
    paths::validate_name(source)?;
    paths::validate_name(target)?;

    let src_path = paths::profile_dir(source);
    let dst_path = paths::profile_dir(target);
    if !src_path.is_dir() {
        return Err(UngravityError::ProfileNotFound(source.to_string()));
    }
    if dst_path.exists() {
        return Err(UngravityError::ProfileAlreadyExists(target.to_string()));
    }

    fs_utils::copy_dir_recursive(&src_path, &dst_path)?;
    create_profile_layout(&dst_path)?;

    let mut meta = metadata::load_metadata(target, &dst_path);
    meta.name = target.to_string();
    metadata::save_metadata(&dst_path, &meta)?;

    get_profile(target)
}

pub fn update_metadata(name: &str, opts: UpdateMetadataOptions) -> Result<ProfileInfo> {
    paths::validate_name(name)?;
    let path = paths::profile_dir(name);
    if !path.is_dir() {
        return Err(UngravityError::ProfileNotFound(name.to_string()));
    }

    let mut meta = metadata::load_metadata(name, &path);
    let color_changed = opts.color.is_some();
    if let Some(color) = opts.color {
        meta.color = color;
    }
    if let Some(emoji) = opts.emoji {
        meta.emoji = emoji;
    }
    if let Some(desc) = opts.description {
        meta.description = if desc.trim().is_empty() {
            None
        } else {
            Some(desc)
        };
    }
    if let Some(email) = opts.email {
        meta.email = if email.trim().is_empty() {
            None
        } else {
            Some(email)
        };
    }
    metadata::save_metadata(&path, &meta)?;
    if color_changed {
        let _ = shortcut::create_shortcut(name);
        #[cfg(target_os = "macos")]
        if let Some(app) = crate::launcher::find_antigravity_app() {
            let _ = crate::icon::ensure_profile_app_bundle(name, &app, &meta.color);
        }
    }
    get_profile(name)
}

/// Ensures standard directories, GEMINI.md/MCP symlinks, binary PATH symlinks, and isolated keychain exist.
pub fn create_profile_layout(profile_path: &Path) -> Result<()> {
    fs::create_dir_all(profile_path)?;
    fs::create_dir_all(paths::extensions_dir(profile_path))?;

    link_gemini_and_mcp(profile_path)?;
    link_local_bins(profile_path)?;

    if cfg!(target_os = "macos") {
        fs::create_dir_all(profile_path.join("Library").join("Application Support"))?;
        keychain::ensure_isolated_keychain(profile_path)?;
    } else if cfg!(target_os = "linux") {
        fs::create_dir_all(paths::user_data_dir(profile_path))?;
        fs::create_dir_all(profile_path.join(".cache"))?;
        fs::create_dir_all(profile_path.join(".local").join("share"))?;
        fs::create_dir_all(profile_path.join(".local").join("state"))?;
    } else if cfg!(target_os = "windows") {
        fs::create_dir_all(paths::user_data_dir(profile_path))?;
    }

    Ok(())
}

/// Creates an auth-only profile sharing settings and extensions via symlinks.
pub fn create_auth_only_layout(profile_path: &Path) -> Result<()> {
    fs::create_dir_all(profile_path)?;
    fs::write(profile_path.join(".auth-only"), b"")?;

    link_gemini_and_mcp(profile_path)?;
    link_local_bins(profile_path)?;

    let data_dir = paths::user_data_dir(profile_path);
    let user_dir = data_dir.join("User");
    fs::create_dir_all(&user_dir)?;

    let default_user_dir = paths::default_user_data_dir().join("User");
    if default_user_dir.is_dir() {
        for item in ["settings.json", "keybindings.json", "snippets"] {
            let src = default_user_dir.join(item);
            let dst = user_dir.join(item);
            if src.exists() && !dst.exists() {
                let _ = fs_utils::create_symlink(&src, &dst);
            }
        }
    }

    let ext_dir = paths::extensions_dir(profile_path);
    let default_ext = paths::default_extensions_dir();
    if default_ext.is_dir() {
        let _ = fs::remove_dir(&ext_dir);
        let _ = fs_utils::create_symlink(&default_ext, &ext_dir);
    } else {
        fs::create_dir_all(&ext_dir)?;
    }

    if cfg!(target_os = "macos") {
        fs::create_dir_all(profile_path.join("Library").join("Application Support"))?;
        keychain::ensure_isolated_keychain(profile_path)?;
    } else if cfg!(target_os = "linux") {
        fs::create_dir_all(profile_path.join(".cache"))?;
        fs::create_dir_all(profile_path.join(".local").join("share"))?;
        fs::create_dir_all(profile_path.join(".local").join("state"))?;
    }

    Ok(())
}

fn cached_dir_size(path: &Path) -> u64 {
    static CACHE: OnceLock<Mutex<HashMap<PathBuf, (Instant, u64)>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = cache.lock() {
        if let Some((ts, size)) = guard.get(path) {
            if ts.elapsed() < Duration::from_secs(30) {
                return *size;
            }
        }
    }
    let size = fs_utils::dir_size_bytes(path);
    if let Ok(mut guard) = cache.lock() {
        guard.insert(path.to_path_buf(), (Instant::now(), size));
    }
    size
}

fn link_gemini_and_mcp(profile_path: &Path) -> Result<()> {
    let real_home = paths::home_dir();
    if real_home == profile_path {
        return Ok(());
    }

    let shared_gemini_paths = [
        ".gemini/GEMINI.md",
        ".gemini/extensions",
        ".gemini/config/mcp_config.json",
        ".gemini/antigravity/mcp_config.json",
        ".gemini/antigravity/mcp",
        ".gemini/antigravity-ide/mcp_config.json",
        ".gemini/antigravity-ide/mcp",
        ".gemini/antigravity-cli/mcp",
    ];

    for rel in shared_gemini_paths {
        let src = real_home.join(rel);
        let dst = profile_path.join(rel);
        if src.exists() && dst.symlink_metadata().is_err() {
            let _ = fs_utils::create_symlink(&src, &dst);
        }
    }
    Ok(())
}

fn link_local_bins(profile_path: &Path) -> Result<()> {
    let real_home = paths::home_dir();
    if real_home == profile_path {
        return Ok(());
    }

    for rel in [".local/bin", ".cargo/bin", ".bun/bin"] {
        let src = real_home.join(rel);
        let dst = profile_path.join(rel);
        if src.is_dir() && dst.symlink_metadata().is_err() {
            let _ = fs_utils::create_symlink(&src, &dst);
        }
    }
    Ok(())
}
