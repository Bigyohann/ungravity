use std::fs;
use std::path::PathBuf;

use crate::error::{Result, UngravityError};
use crate::paths;

/// Creates an OS launcher shortcut for `profile_name` and returns its path.
pub fn create_shortcut(profile_name: &str) -> Result<PathBuf> {
    paths::validate_name(profile_name)?;
    let profile_path = paths::profile_dir(profile_name);
    if !profile_path.is_dir() {
        return Err(UngravityError::ProfileNotFound(profile_name.to_string()));
    }

    #[cfg(target_os = "macos")]
    {
        create_shortcut_darwin(profile_name)
    }

    #[cfg(target_os = "linux")]
    {
        create_shortcut_linux(profile_name)
    }

    #[cfg(target_os = "windows")]
    {
        create_shortcut_windows(profile_name)
    }
}

/// Removes the OS launcher shortcut for `profile_name` if it exists.
pub fn remove_shortcut(profile_name: &str) -> Result<()> {
    #[cfg(target_os = "macos")]
    {
        let app_path = paths::mac_shortcut_path(profile_name);
        if app_path.exists() {
            fs::remove_dir_all(app_path)?;
        }
    }

    #[cfg(target_os = "linux")]
    {
        let desktop = paths::linux_desktop_path(profile_name);
        if desktop.exists() {
            fs::remove_file(desktop)?;
        }
        let launcher = paths::linux_launcher_path(profile_name);
        if launcher.exists() {
            fs::remove_file(launcher)?;
        }
    }

    #[cfg(target_os = "windows")]
    {
        let lnk = paths::windows_shortcut_path(profile_name);
        if lnk.exists() {
            fs::remove_file(lnk)?;
        }
    }

    Ok(())
}

#[cfg(target_os = "macos")]
fn create_shortcut_darwin(profile_name: &str) -> Result<PathBuf> {
    use std::os::unix::fs::PermissionsExt;

    let app_path = paths::mac_shortcut_path(profile_name);
    let contents = app_path.join("Contents");
    let macos_dir = contents.join("MacOS");
    let resources_dir = contents.join("Resources");

    fs::create_dir_all(&macos_dir)?;
    fs::create_dir_all(&resources_dir)?;

    let exe = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("ungravity")))
        .filter(|p| p.is_file())
        .unwrap_or_else(|| PathBuf::from("ungravity"));

    let launcher = macos_dir.join("launcher");
    let script = format!(
        "#!/usr/bin/env bash\nexec \"{}\" launch \"{}\" \"$@\"\n",
        exe.display(),
        profile_name
    );
    fs::write(&launcher, script)?;
    let mut perms = fs::metadata(&launcher)?.permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&launcher, perms)?;

    let plist = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleExecutable</key>
  <string>launcher</string>
  <key>CFBundleIconFile</key>
  <string>icon</string>
  <key>CFBundleIdentifier</key>
  <string>com.ungravity.profile.{name}</string>
  <key>CFBundleName</key>
  <string>Multigravity {name}</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleShortVersionString</key>
  <string>1.0</string>
</dict>
</plist>
"#,
        name = profile_name
    );
    fs::write(contents.join("Info.plist"), plist)?;

    let profile_path = paths::profile_dir(profile_name);
    let meta = crate::metadata::load_metadata(profile_name, &profile_path);
    if let Some(app) = crate::launcher::find_antigravity_app() {
        let source_icns = app.join("Contents").join("Resources").join("icon.icns");
        if source_icns.is_file() {
            let _ = crate::icon::generate_tinted_icns(
                &source_icns,
                &meta.color,
                &resources_dir.join("icon.icns"),
            );
        }
    }

    Ok(app_path)
}

#[cfg(target_os = "linux")]
fn create_shortcut_linux(profile_name: &str) -> Result<PathBuf> {
    use std::os::unix::fs::PermissionsExt;

    let launcher_dir = paths::linux_launcher_dir();
    fs::create_dir_all(&launcher_dir)?;
    let launcher = paths::linux_launcher_path(profile_name);
    let script = format!("#!/usr/bin/env bash\nexec ungravity launch \"{profile_name}\" \"$@\"\n");
    fs::write(&launcher, script)?;
    let mut perms = fs::metadata(&launcher)?.permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&launcher, perms)?;

    let desktop = paths::linux_desktop_path(profile_name);
    if let Some(parent) = desktop.parent() {
        fs::create_dir_all(parent)?;
    }
    let content = format!(
        "[Desktop Entry]\nType=Application\nName=Multigravity {profile_name}\nExec=\"{}\" %F\nTerminal=false\nCategories=Development;IDE;\n",
        launcher.display()
    );
    fs::write(&desktop, content)?;
    Ok(desktop)
}

#[cfg(target_os = "windows")]
fn create_shortcut_windows(profile_name: &str) -> Result<PathBuf> {
    use std::process::Command;

    let lnk = paths::windows_shortcut_path(profile_name);
    if let Some(parent) = lnk.parent() {
        fs::create_dir_all(parent)?;
    }

    let ps = format!(
        "$ws = New-Object -ComObject WScript.Shell; $s = $ws.CreateShortcut('{}'); $s.TargetPath = 'ungravity.exe'; $s.Arguments = 'launch {}'; $s.Save()",
        lnk.display(),
        profile_name
    );
    let out = Command::new("powershell")
        .args(["-NoProfile", "-Command", &ps])
        .output()?;
    if !out.status.success() {
        return Err(UngravityError::CommandFailed(
            String::from_utf8_lossy(&out.stderr).to_string(),
        ));
    }
    Ok(lnk)
}
