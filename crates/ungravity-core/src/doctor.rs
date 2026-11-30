use serde::{Deserialize, Serialize};

use crate::launcher;
use crate::paths;
use crate::profile;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CheckStatus {
    Ok,
    Warn,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DoctorCheck {
    pub id: String,
    pub label: String,
    pub status: CheckStatus,
    pub detail: String,
}

pub fn run_doctor() -> Vec<DoctorCheck> {
    let mut checks = Vec::new();

    // 1. Profiles base directory
    let base = paths::ungravity_home();
    checks.push(if base.is_dir() {
        DoctorCheck {
            id: "home".into(),
            label: "Profiles Directory".into(),
            status: CheckStatus::Ok,
            detail: base.display().to_string(),
        }
    } else {
        DoctorCheck {
            id: "home".into(),
            label: "Profiles Directory".into(),
            status: CheckStatus::Warn,
            detail: format!("{} does not exist yet (will be created on first profile)", base.display()),
        }
    });

    // 2. Antigravity IDE app
    checks.push(match launcher::find_antigravity_app() {
        Some(app) => DoctorCheck {
            id: "ide".into(),
            label: "Antigravity IDE".into(),
            status: CheckStatus::Ok,
            detail: app.display().to_string(),
        },
        None => DoctorCheck {
            id: "ide".into(),
            label: "Antigravity IDE".into(),
            status: CheckStatus::Error,
            detail: "Antigravity application not found (set ANTIGRAVITY_APP if installed elsewhere)".into(),
        },
    });

    // 3. agy CLI
    checks.push(match launcher::find_agy_cli() {
        Some(agy) => DoctorCheck {
            id: "agy".into(),
            label: "agy CLI".into(),
            status: CheckStatus::Ok,
            detail: agy.display().to_string(),
        },
        None => DoctorCheck {
            id: "agy".into(),
            label: "agy CLI".into(),
            status: CheckStatus::Warn,
            detail: "'agy' CLI not found in PATH (CLI profile mode unavailable)".into(),
        },
    });

    // 4. Profile integrity & broken symlinks
    if let Ok(profiles) = profile::list_profiles() {
        let mut broken = Vec::new();
        for p in &profiles {
            let ext = paths::extensions_dir(&p.path);
            if let Ok(meta) = ext.symlink_metadata() {
                if meta.file_type().is_symlink() && !ext.exists() {
                    broken.push(format!("{} (extensions symlink)", p.metadata.name));
                }
            }
        }
        checks.push(if broken.is_empty() {
            DoctorCheck {
                id: "profiles".into(),
                label: "Profiles Integrity".into(),
                status: CheckStatus::Ok,
                detail: format!("{} profile(s) checked, all healthy", profiles.len()),
            }
        } else {
            DoctorCheck {
                id: "profiles".into(),
                label: "Profiles Integrity".into(),
                status: CheckStatus::Warn,
                detail: format!("Broken symlinks in: {}", broken.join(", ")),
            }
        });
    }

    checks
}
