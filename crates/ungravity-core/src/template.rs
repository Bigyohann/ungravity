use std::fs;

use serde::{Deserialize, Serialize};

use crate::error::{Result, UngravityError};
use crate::fs_utils;
use crate::paths;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateInfo {
    pub name: String,
    pub size_bytes: u64,
    pub size_human: String,
}

pub fn save_template(profile_name: &str, template_name: &str) -> Result<TemplateInfo> {
    paths::validate_name(profile_name)?;
    paths::validate_name(template_name)?;

    let src = paths::profile_dir(profile_name);
    if !src.is_dir() {
        return Err(UngravityError::ProfileNotFound(profile_name.to_string()));
    }

    let dst = paths::template_dir(template_name);
    if dst.exists() {
        return Err(UngravityError::TemplateAlreadyExists(
            template_name.to_string(),
        ));
    }

    fs::create_dir_all(paths::templates_dir())?;
    fs_utils::copy_dir_recursive(&src, &dst)?;

    // Strip runtime-only files from template
    let _ = fs::remove_file(dst.join(".ungravity.json"));
    let _ = fs::remove_file(dst.join(".auth-only"));

    let size_bytes = fs_utils::dir_size_bytes(&dst);
    Ok(TemplateInfo {
        name: template_name.to_string(),
        size_bytes,
        size_human: fs_utils::format_bytes(size_bytes),
    })
}

pub fn list_templates() -> Result<Vec<TemplateInfo>> {
    let dir = paths::templates_dir();
    if !dir.is_dir() {
        return Ok(Vec::new());
    }

    let mut list = Vec::new();
    for entry in fs::read_dir(&dir)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(name) = entry.file_name().to_str().map(|s| s.to_string()) else {
            continue;
        };
        let size_bytes = fs_utils::dir_size_bytes(&path);
        list.push(TemplateInfo {
            name,
            size_bytes,
            size_human: fs_utils::format_bytes(size_bytes),
        });
    }

    list.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(list)
}

pub fn delete_template(template_name: &str) -> Result<()> {
    paths::validate_name(template_name)?;
    let path = paths::template_dir(template_name);
    if !path.is_dir() {
        return Err(UngravityError::TemplateNotFound(template_name.to_string()));
    }
    fs::remove_dir_all(path)?;
    Ok(())
}
