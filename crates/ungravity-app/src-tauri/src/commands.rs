use serde::Deserialize;
use tauri::{AppHandle, Manager};
use ungravity_core::doctor::{self, DoctorCheck};
use ungravity_core::launcher;
use ungravity_core::process;
use ungravity_core::profile::{
    self, CreateProfileOptions, ProfileInfo, UpdateMetadataOptions,
};
use ungravity_core::shortcut;
use ungravity_core::sync::{self, SyncOptions, SyncReport};
use ungravity_core::template::{self, TemplateInfo};

fn map_err(err: ungravity_core::UngravityError) -> String {
    err.to_string()
}

async fn run_blocking<F, T>(f: F) -> Result<T, String>
where
    F: FnOnce() -> Result<T, String> + Send + 'static,
    T: Send + 'static,
{
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| format!("background task failed: {e}"))?
}

#[tauri::command]
pub async fn list_profiles() -> Result<Vec<ProfileInfo>, String> {
    run_blocking(|| profile::list_profiles().map_err(map_err)).await
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProfilePayload {
    pub name: String,
    pub auth_only: bool,
    pub from_template: Option<String>,
    pub color: Option<String>,
    pub emoji: Option<String>,
    pub description: Option<String>,
}

#[tauri::command]
pub async fn create_profile(payload: CreateProfilePayload) -> Result<ProfileInfo, String> {
    run_blocking(move || {
        profile::create_profile(
            &payload.name,
            CreateProfileOptions {
                auth_only: payload.auth_only,
                from_template: payload.from_template,
                color: payload.color,
                emoji: payload.emoji,
                description: payload.description,
                create_shortcut: true,
            },
        )
        .map_err(map_err)
    })
    .await
}

#[tauri::command]
pub async fn delete_profile(name: String) -> Result<(), String> {
    run_blocking(move || profile::delete_profile(&name).map_err(map_err)).await
}

#[tauri::command]
pub async fn rename_profile(old_name: String, new_name: String) -> Result<ProfileInfo, String> {
    run_blocking(move || profile::rename_profile(&old_name, &new_name).map_err(map_err)).await
}

#[tauri::command]
pub async fn clone_profile(source: String, target: String) -> Result<ProfileInfo, String> {
    run_blocking(move || profile::clone_profile(&source, &target).map_err(map_err)).await
}

#[tauri::command]
pub async fn update_metadata(
    name: String,
    options: UpdateMetadataOptions,
) -> Result<ProfileInfo, String> {
    run_blocking(move || profile::update_metadata(&name, options).map_err(map_err)).await
}

#[tauri::command]
pub async fn launch_ide(name: String) -> Result<(), String> {
    run_blocking(move || launcher::launch_ide(&name, &[]).map_err(map_err)).await
}

#[tauri::command]
pub async fn open_in_terminal(name: String) -> Result<(), String> {
    run_blocking(move || launcher::open_in_terminal(&name).map_err(map_err)).await
}

#[tauri::command]
pub async fn stop_profile(name: String) -> Result<usize, String> {
    run_blocking(move || process::stop_profile(&name).map_err(map_err)).await
}

#[tauri::command]
pub async fn sync_profiles(
    source: String,
    target: String,
    options: SyncOptions,
) -> Result<SyncReport, String> {
    run_blocking(move || sync::sync_profiles(&source, &target, options).map_err(map_err)).await
}

#[tauri::command]
pub async fn list_templates() -> Result<Vec<TemplateInfo>, String> {
    run_blocking(|| template::list_templates().map_err(map_err)).await
}

#[tauri::command]
pub async fn save_template(profile: String, name: String) -> Result<TemplateInfo, String> {
    run_blocking(move || template::save_template(&profile, &name).map_err(map_err)).await
}

#[tauri::command]
pub async fn delete_template(name: String) -> Result<(), String> {
    run_blocking(move || template::delete_template(&name).map_err(map_err)).await
}

#[tauri::command]
pub async fn rebuild_shortcut(name: String) -> Result<String, String> {
    run_blocking(move || {
        shortcut::create_shortcut(&name)
            .map(|p| p.display().to_string())
            .map_err(map_err)
    })
    .await
}

#[tauri::command]
pub async fn run_doctor() -> Result<Vec<DoctorCheck>, String> {
    run_blocking(|| Ok(doctor::run_doctor())).await
}

#[tauri::command]
pub fn open_dashboard(app: AppHandle) -> Result<(), String> {
    if let Some(popover) = app.get_webview_window("popover") {
        let _ = popover.hide();
    }
    if let Some(dash) = app.get_webview_window("dashboard") {
        let _ = dash.show();
        let _ = dash.unminimize();
        let _ = dash.set_focus();
    }
    Ok(())
}

#[tauri::command]
pub fn hide_popover(app: AppHandle) {
    if let Some(popover) = app.get_webview_window("popover") {
        let _ = popover.hide();
    }
}
