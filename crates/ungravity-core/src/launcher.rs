use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::error::{Result, UngravityError};
use crate::fs_utils;
use crate::metadata;
use crate::paths;
use crate::profile;

/// Locates the Antigravity IDE application / binary on the current OS.
pub fn find_antigravity_app() -> Option<PathBuf> {
    if let Ok(custom) = std::env::var("ANTIGRAVITY_APP") {
        let p = PathBuf::from(custom);
        if p.exists() {
            return Some(p);
        }
    }

    #[cfg(target_os = "macos")]
    {
        let candidates = [
            PathBuf::from("/Applications/Antigravity.app"),
            paths::home_dir().join("Applications/Antigravity.app"),
        ];
        for c in candidates {
            if c.exists() {
                return Some(c);
            }
        }
    }

    #[cfg(target_os = "linux")]
    {
        for bin in ["antigravity", "/usr/bin/antigravity", "/usr/local/bin/antigravity"] {
            if let Some(found) = which_in_path(bin) {
                return Some(found);
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            let p = PathBuf::from(local)
                .join("Programs")
                .join("Antigravity")
                .join("Antigravity.exe");
            if p.exists() {
                return Some(p);
            }
        }
        if let Ok(pf) = std::env::var("ProgramFiles") {
            let p = PathBuf::from(pf).join("Antigravity").join("Antigravity.exe");
            if p.exists() {
                return Some(p);
            }
        }
    }

    which_in_path("antigravity")
}

/// Locates the `agy` CLI executable in `PATH`.
pub fn find_agy_cli() -> Option<PathBuf> {
    which_in_path("agy").or_else(|| which_in_path("agy.exe"))
}

fn which_in_path(name: &str) -> Option<PathBuf> {
    let p = Path::new(name);
    if p.is_absolute() && p.exists() {
        return Some(p.to_path_buf());
    }
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// Launches Antigravity IDE detached for `profile_name`, forwarding `extra_args`.
pub fn launch_ide(profile_name: &str, extra_args: &[String]) -> Result<()> {
    paths::validate_name(profile_name)?;
    let profile_path = paths::profile_dir(profile_name);
    if !profile_path.is_dir() {
        return Err(UngravityError::ProfileNotFound(profile_name.to_string()));
    }

    profile::create_profile_layout(&profile_path)?;
    let app = find_antigravity_app().ok_or(UngravityError::AppNotFound)?;
    let data_dir = paths::user_data_dir(&profile_path);
    let ext_dir = paths::extensions_dir(&profile_path);
    let enriched_path = build_enriched_path();

    let _ = metadata::touch_last_used(profile_name, &profile_path);

    #[cfg(target_os = "macos")]
    {
        let meta = metadata::load_metadata(profile_name, &profile_path);
        let effective_app =
            crate::icon::ensure_profile_app_bundle(profile_name, &app, &meta.color)
                .unwrap_or(app);
        let bin = effective_app.join("Contents").join("MacOS").join("Antigravity");
        let tmp_dir = profile_path.join("tmp");
        fs::create_dir_all(&tmp_dir)?;

        let mut cmd = if bin.is_file() {
            use std::os::unix::process::CommandExt;
            let mut c = Command::new(&bin);
            c.env("HOME", &profile_path)
                .env("TMPDIR", &tmp_dir)
                .env("PATH", &enriched_path)
                .arg("--new-window")
                .arg(format!("--user-data-dir={}", data_dir.display()))
                .arg(format!("--extensions-dir={}", ext_dir.display()))
                .args(extra_args)
                .process_group(0);
            c
        } else {
            let mut c = Command::new("open");
            c.arg("-n")
                .arg("--env")
                .arg(format!("HOME={}", profile_path.display()))
                .arg("--env")
                .arg(format!("TMPDIR={}", tmp_dir.display()))
                .arg("--env")
                .arg(format!("PATH={}", enriched_path.to_string_lossy()))
                .arg(&effective_app)
                .arg("--args")
                .arg("--new-window")
                .arg(format!("--user-data-dir={}", data_dir.display()))
                .arg(format!("--extensions-dir={}", ext_dir.display()))
                .args(extra_args);
            c
        };

        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
    }

    #[cfg(target_os = "linux")]
    {
        Command::new(&app)
            .env("HOME", &profile_path)
            .env("PATH", &enriched_path)
            .env("XDG_CONFIG_HOME", profile_path.join(".config"))
            .env("XDG_CACHE_HOME", profile_path.join(".cache"))
            .env("XDG_DATA_HOME", profile_path.join(".local").join("share"))
            .env("XDG_STATE_HOME", profile_path.join(".local").join("state"))
            .arg("--user-data-dir")
            .arg(&data_dir)
            .arg("--extensions-dir")
            .arg(&ext_dir)
            .args(extra_args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
    }

    #[cfg(target_os = "windows")]
    {
        Command::new(&app)
            .env("USERPROFILE", &profile_path)
            .env("HOME", &profile_path)
            .arg("--new-window")
            .arg("--user-data-dir")
            .arg(&data_dir)
            .arg("--extensions-dir")
            .arg(&ext_dir)
            .args(extra_args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
    }

    Ok(())
}

/// Prepares dotfiles symlinks and executes `agy` CLI interactively for `profile_name`.
pub fn launch_cli(profile_name: &str, extra_args: &[String]) -> Result<i32> {
    paths::validate_name(profile_name)?;
    let profile_path = paths::profile_dir(profile_name);
    if !profile_path.is_dir() {
        return Err(UngravityError::ProfileNotFound(profile_name.to_string()));
    }

    profile::create_profile_layout(&profile_path)?;
    share_dev_dotfiles(&profile_path)?;

    let agy = find_agy_cli().ok_or(UngravityError::AgyCliNotFound)?;
    let _ = metadata::touch_last_used(profile_name, &profile_path);

    let status = Command::new(agy)
        .env("HOME", &profile_path)
        .env("PATH", build_enriched_path())
        .args(extra_args)
        .status()?;

    Ok(status.code().unwrap_or(1))
}

/// Opens an OS terminal window pre-configured with `HOME=<profile_path>` for `agy` CLI usage.
pub fn open_in_terminal(profile_name: &str) -> Result<()> {
    paths::validate_name(profile_name)?;
    let profile_path = paths::profile_dir(profile_name);
    if !profile_path.is_dir() {
        return Err(UngravityError::ProfileNotFound(profile_name.to_string()));
    }

    profile::create_profile_layout(&profile_path)?;
    share_dev_dotfiles(&profile_path)?;
    let _ = metadata::touch_last_used(profile_name, &profile_path);

    #[cfg(target_os = "macos")]
    {
        let script = format!(
            "tell application \"Terminal\" to do script \"export HOME='{}' && clear && echo 'Ungravity CLI profile: {}'\"",
            profile_path.display().to_string().replace('\'', "'\\''"),
            profile_name
        );
        Command::new("osascript")
            .arg("-e")
            .arg(&script)
            .arg("-e")
            .arg("tell application \"Terminal\" to activate")
            .spawn()?;
    }

    #[cfg(target_os = "linux")]
    {
        let cmd_str = format!("HOME='{}' exec $SHELL", profile_path.display());
        for term in ["x-terminal-emulator", "gnome-terminal", "konsole", "xterm"] {
            if which_in_path(term).is_some() {
                Command::new(term)
                    .args(["-e", "sh", "-c", &cmd_str])
                    .spawn()?;
                return Ok(());
            }
        }
        return Err(UngravityError::CommandFailed(
            "no terminal emulator found in PATH".to_string(),
        ));
    }

    #[cfg(target_os = "windows")]
    {
        Command::new("cmd")
            .args(["/C", "start", "cmd", "/K"])
            .env("HOME", &profile_path)
            .env("USERPROFILE", &profile_path)
            .spawn()?;
    }

    Ok(())
}

fn share_dev_dotfiles(profile_path: &Path) -> Result<()> {
    let real_home = paths::home_dir();
    for item in [".ssh", ".gitconfig", ".gitconfig.local"] {
        let src = real_home.join(item);
        let dst = profile_path.join(item);
        if src.exists() && !dst.exists() {
            let _ = fs_utils::create_symlink(&src, &dst);
        }
    }
    Ok(())
}

/// Builds a PATH string that preserves user/Homebrew binary directories (like `codegraph` and `rtk`)
/// even when launched from a GUI app bundle or with an overridden `HOME`.
fn build_enriched_path() -> std::ffi::OsString {
    let real_home = paths::home_dir();
    let mut dirs_list: Vec<PathBuf> = vec![
        real_home.join(".local").join("bin"),
        real_home.join(".cargo").join("bin"),
        real_home.join(".bun").join("bin"),
    ];

    #[cfg(target_os = "macos")]
    {
        dirs_list.push(PathBuf::from("/opt/homebrew/bin"));
        dirs_list.push(PathBuf::from("/opt/homebrew/sbin"));
        dirs_list.push(PathBuf::from("/usr/local/bin"));
    }

    #[cfg(target_os = "linux")]
    {
        dirs_list.push(PathBuf::from("/usr/local/bin"));
    }

    if let Some(existing) = std::env::var_os("PATH") {
        for p in std::env::split_paths(&existing) {
            if !dirs_list.contains(&p) {
                dirs_list.push(p);
            }
        }
    }

    std::env::join_paths(dirs_list).unwrap_or_else(|_| std::env::var_os("PATH").unwrap_or_default())
}
