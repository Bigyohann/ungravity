use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::{Result, UngravityError};
use crate::fs_utils;
use crate::paths;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SyncTarget {
    Settings,
    Keybindings,
    Snippets,
    Gemini,
    Extensions,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SyncOptions {
    pub settings: bool,
    pub keybindings: bool,
    pub snippets: bool,
    pub gemini: bool,
    pub extensions: bool,
    pub dry_run: bool,
}

impl SyncOptions {
    pub fn all(dry_run: bool) -> Self {
        Self {
            settings: true,
            keybindings: true,
            snippets: true,
            gemini: true,
            extensions: true,
            dry_run,
        }
    }

    pub fn any_selected(&self) -> bool {
        self.settings || self.keybindings || self.snippets || self.gemini || self.extensions
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncItemReport {
    pub item: String,
    pub status: String,
    pub changed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncReport {
    pub source: String,
    pub target: String,
    pub dry_run: bool,
    pub items: Vec<SyncItemReport>,
}

/// Synchronizes selected config/extensions from `source` profile to `target` profile.
pub fn sync_profiles(source: &str, target: &str, opts: SyncOptions) -> Result<SyncReport> {
    paths::validate_name(source)?;
    paths::validate_name(target)?;

    let src_dir = paths::profile_dir(source);
    let dst_dir = paths::profile_dir(target);
    if !src_dir.is_dir() {
        return Err(UngravityError::ProfileNotFound(source.to_string()));
    }
    if !dst_dir.is_dir() {
        return Err(UngravityError::ProfileNotFound(target.to_string()));
    }

    let opts = if !opts.any_selected() {
        SyncOptions::all(opts.dry_run)
    } else {
        opts
    };

    let src_user = paths::user_data_dir(&src_dir).join("User");
    let dst_user = paths::user_data_dir(&dst_dir).join("User");
    let mut items = Vec::new();

    if opts.settings {
        items.push(sync_file(
            "settings.json",
            &src_user.join("settings.json"),
            &dst_user.join("settings.json"),
            opts.dry_run,
        )?);
    }

    if opts.keybindings {
        items.push(sync_file(
            "keybindings.json",
            &src_user.join("keybindings.json"),
            &dst_user.join("keybindings.json"),
            opts.dry_run,
        )?);
    }

    if opts.snippets {
        items.push(sync_dir(
            "snippets",
            &src_user.join("snippets"),
            &dst_user.join("snippets"),
            opts.dry_run,
        )?);
    }

    if opts.gemini {
        items.push(sync_file(
            "GEMINI.md",
            &src_dir.join(".gemini").join("GEMINI.md"),
            &dst_dir.join(".gemini").join("GEMINI.md"),
            opts.dry_run,
        )?);
    }

    if opts.extensions {
        items.push(sync_dir(
            "extensions",
            &paths::extensions_dir(&src_dir),
            &paths::extensions_dir(&dst_dir),
            opts.dry_run,
        )?);
    }

    Ok(SyncReport {
        source: source.to_string(),
        target: target.to_string(),
        dry_run: opts.dry_run,
        items,
    })
}

fn sync_file(label: &str, src: &Path, dst: &Path, dry_run: bool) -> Result<SyncItemReport> {
    if !src.exists() {
        return Ok(SyncItemReport {
            item: label.to_string(),
            status: "skipped (not in source)".to_string(),
            changed: false,
        });
    }

    if dst.exists() {
        if let (Ok(a), Ok(b)) = (fs::read(src), fs::read(dst)) {
            if a == b {
                return Ok(SyncItemReport {
                    item: label.to_string(),
                    status: "up-to-date".to_string(),
                    changed: false,
                });
            }
        }
    }

    let status = if dst.exists() {
        if dry_run {
            "would overwrite (backup .bak)".to_string()
        } else {
            backup_path(dst)?;
            if let Some(parent) = dst.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(src, dst)?;
            "updated (backup .bak created)".to_string()
        }
    } else if dry_run {
        "would copy".to_string()
    } else {
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(src, dst)?;
        "copied".to_string()
    };

    Ok(SyncItemReport {
        item: label.to_string(),
        status,
        changed: true,
    })
}

fn sync_dir(label: &str, src: &Path, dst: &Path, dry_run: bool) -> Result<SyncItemReport> {
    if !src.is_dir() {
        return Ok(SyncItemReport {
            item: label.to_string(),
            status: "skipped (not in source)".to_string(),
            changed: false,
        });
    }

    let status = if dry_run {
        if dst.exists() {
            "would merge/overwrite".to_string()
        } else {
            "would copy directory".to_string()
        }
    } else {
        fs_utils::copy_dir_recursive(src, dst)?;
        "synced".to_string()
    };

    Ok(SyncItemReport {
        item: label.to_string(),
        status,
        changed: true,
    })
}

fn backup_path(path: &Path) -> Result<()> {
    if path.exists() {
        let mut bak = path.as_os_str().to_os_string();
        bak.push(".bak");
        fs::copy(path, Path::new(&bak))?;
    }
    Ok(())
}
