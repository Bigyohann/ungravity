use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::paths;

pub const METADATA_FILENAME: &str = ".ungravity.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProfileKind {
    Full,
    AuthOnly,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileMetadata {
    pub name: String,
    pub kind: ProfileKind,
    #[serde(default = "default_color")]
    pub color: String,
    #[serde(default = "default_emoji")]
    pub emoji: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default = "Utc::now")]
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub last_used_at: Option<DateTime<Utc>>,
}

fn default_color() -> String {
    "#6366f1".to_string()
}

fn default_emoji() -> String {
    "🚀".to_string()
}

impl ProfileMetadata {
    pub fn new(name: impl Into<String>, kind: ProfileKind) -> Self {
        Self {
            name: name.into(),
            kind,
            color: default_color(),
            emoji: default_emoji(),
            description: None,
            email: None,
            created_at: Utc::now(),
            last_used_at: None,
        }
    }
}

pub fn metadata_path(profile_path: &Path) -> PathBuf {
    profile_path.join(METADATA_FILENAME)
}

/// Loads profile metadata, falling back to inferring from `.auth-only` for legacy profiles.
pub fn load_metadata(name: &str, profile_path: &Path) -> ProfileMetadata {
    let path = metadata_path(profile_path);
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(mut meta) = serde_json::from_str::<ProfileMetadata>(&raw) {
            meta.name = name.to_string();
            if meta.email.is_none() {
                meta.email = detect_account_email(profile_path);
            }
            return meta;
        }
    }

    let kind = if profile_path.join(".auth-only").exists() {
        ProfileKind::AuthOnly
    } else {
        ProfileKind::Full
    };

    let mut meta = ProfileMetadata::new(name, kind);
    meta.email = detect_account_email(profile_path);
    meta
}

pub fn save_metadata(profile_path: &Path, meta: &ProfileMetadata) -> Result<()> {
    let path = metadata_path(profile_path);
    let content = serde_json::to_string_pretty(meta)?;
    fs::write(path, content)?;
    Ok(())
}

pub fn touch_last_used(name: &str, profile_path: &Path) -> Result<()> {
    let mut meta = load_metadata(name, profile_path);
    meta.last_used_at = Some(Utc::now());
    save_metadata(profile_path, &meta)
}

/// Best-effort detection of the logged-in account email inside Antigravity's
/// `app_storage.json` (`agy.onboarding.lastLoginUsername`), `state.vscdb`, or `storage.json`.
pub fn detect_account_email(profile_path: &Path) -> Option<String> {
    let user_data = paths::user_data_dir(profile_path);

    let app_storage = user_data.join("app_storage.json");
    if let Ok(raw) = fs::read_to_string(&app_storage) {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
            if let Some(username) = val
                .get("agy.onboarding.lastLoginUsername")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                return Some(username.to_string());
            }
        }
    }

    let state_db = user_data.join("User").join("globalStorage").join("state.vscdb");

    if state_db.exists() {
        if let Ok(out) = Command::new("sqlite3")
            .arg(&state_db)
            .arg("SELECT value FROM ItemTable WHERE key LIKE '%auth%' OR key LIKE '%account%' OR key LIKE '%email%' OR key LIKE '%antigravity%' LIMIT 20;")
            .output()
        {
            if out.status.success() {
                let text = String::from_utf8_lossy(&out.stdout);
                if let Some(email) = extract_first_email(&text) {
                    return Some(email);
                }
            }
        }
    }

    let storage_json = user_data
        .join("User")
        .join("globalStorage")
        .join("storage.json");
    if let Ok(text) = fs::read_to_string(storage_json) {
        if let Some(email) = extract_first_email(&text) {
            return Some(email);
        }
    }

    None
}

fn extract_first_email(text: &str) -> Option<String> {
    for token in text.split(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | ',' | '{' | '}' | '<' | '>')) {
        if let Some((local, domain)) = token.split_once('@') {
            if !local.is_empty()
                && domain.contains('.')
                && !domain.starts_with('.')
                && !domain.ends_with('.')
                && token.len() <= 120
                && local.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '+' | '-'))
                && domain.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-'))
            {
                return Some(token.to_string());
            }
        }
    }
    None
}
