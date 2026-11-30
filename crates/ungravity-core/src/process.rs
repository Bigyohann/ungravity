use std::collections::HashMap;
use std::path::Path;

use serde::{Deserialize, Serialize};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, Signal, System, UpdateKind};

use crate::error::{Result, UngravityError};
use crate::paths;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InstanceKind {
    Ide,
    Cli,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunningInstance {
    pub pid: u32,
    pub kind: InstanceKind,
    pub memory_bytes: u64,
    pub cpu_percent: f32,
}

/// Scans running processes and returns a map of `profile_name -> RunningInstance`.
pub fn running_profiles() -> HashMap<String, RunningInstance> {
    let mut sys = System::new();
    sys.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing()
            .with_cmd(UpdateKind::Always)
            .with_environ(UpdateKind::Always)
            .with_memory()
            .with_cpu(),
    );

    let base = paths::ungravity_home();
    let base_str = base.to_string_lossy();
    let mut result: HashMap<String, RunningInstance> = HashMap::new();

    for (pid, proc_info) in sys.processes() {
        let name = proc_info.name().to_string_lossy().to_lowercase();
        let is_ide = name.contains("antigravity");
        let is_cli = name == "agy" || name == "agy.exe";

        if !is_ide && !is_cli {
            continue;
        }

        let profile_name = detect_profile_from_process(
            proc_info.cmd(),
            proc_info.environ(),
            &base,
            &base_str,
        );

        let Some(profile_name) = profile_name else {
            continue;
        };

        let instance = RunningInstance {
            pid: pid.as_u32(),
            kind: if is_cli {
                InstanceKind::Cli
            } else {
                InstanceKind::Ide
            },
            memory_bytes: proc_info.memory(),
            cpu_percent: proc_info.cpu_usage(),
        };

        // Keep the highest-memory process (main renderer/host) per profile.
        result
            .entry(profile_name)
            .and_modify(|existing| {
                if instance.memory_bytes > existing.memory_bytes {
                    *existing = instance.clone();
                }
            })
            .or_insert(instance);
    }

    result
}

fn detect_profile_from_process(
    cmd: &[std::ffi::OsString],
    environ: &[std::ffi::OsString],
    base: &Path,
    base_str: &str,
) -> Option<String> {
    for arg in cmd {
        let s = arg.to_string_lossy();
        if let Some(rest) = s.split(base_str).nth(1) {
            let trimmed = rest.trim_start_matches(['/', '\\']);
            if let Some(first) = trimmed.split(['/', '\\']).next() {
                if !first.is_empty() && !first.starts_with('.') {
                    return Some(first.to_string());
                }
            }
        }
    }

    for env_var in environ {
        let s = env_var.to_string_lossy();
        if let Some(home_val) = s.strip_prefix("HOME=") {
            let p = Path::new(home_val);
            if let Ok(rel) = p.strip_prefix(base) {
                if let Some(first) = rel.components().next() {
                    let name = first.as_os_str().to_string_lossy().to_string();
                    if !name.is_empty() && !name.starts_with('.') {
                        return Some(name);
                    }
                }
            }
        }
    }

    None
}

/// Stops all running Antigravity / agy processes belonging to `profile_name`.
pub fn stop_profile(profile_name: &str) -> Result<usize> {
    paths::validate_name(profile_name)?;
    let profile_path = paths::profile_dir(profile_name);
    if !profile_path.is_dir() {
        return Err(UngravityError::ProfileNotFound(profile_name.to_string()));
    }

    let mut sys = System::new();
    sys.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing()
            .with_cmd(UpdateKind::Always)
            .with_environ(UpdateKind::Always),
    );

    let base = paths::ungravity_home();
    let base_str = base.to_string_lossy();
    let mut killed = 0usize;

    for (pid, proc_info) in sys.processes() {
        let name = proc_info.name().to_string_lossy().to_lowercase();
        if !name.contains("antigravity") && name != "agy" && name != "agy.exe" {
            continue;
        }
        if detect_profile_from_process(proc_info.cmd(), proc_info.environ(), &base, &base_str)
            .as_deref()
            == Some(profile_name)
        {
            if send_terminate(*pid, proc_info) {
                killed += 1;
            }
        }
    }

    Ok(killed)
}

fn send_terminate(_pid: Pid, proc_info: &sysinfo::Process) -> bool {
    proc_info
        .kill_with(Signal::Term)
        .unwrap_or_else(|| proc_info.kill())
}
