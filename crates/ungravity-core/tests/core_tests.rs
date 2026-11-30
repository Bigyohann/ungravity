use std::fs;
use std::sync::Mutex;

use tempfile::TempDir;
use ungravity_core::metadata::ProfileKind;
use ungravity_core::paths;
use ungravity_core::profile::{self, CreateProfileOptions, UpdateMetadataOptions};
use ungravity_core::sync::{self, SyncOptions};
use ungravity_core::template;

static ENV_LOCK: Mutex<()> = Mutex::new(());

fn with_temp_home<F: FnOnce(&TempDir)>(f: F) {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = TempDir::new().unwrap();
    let prev = std::env::var_os("UNGRAVITY_HOME");
    std::env::set_var("UNGRAVITY_HOME", dir.path());
    f(&dir);
    match prev {
        Some(v) => std::env::set_var("UNGRAVITY_HOME", v),
        None => std::env::remove_var("UNGRAVITY_HOME"),
    }
}

#[test]
fn validate_name_rejects_bad_inputs() {
    assert!(paths::validate_name("work").is_ok());
    assert!(paths::validate_name("client-a_1.2").is_ok());
    assert!(paths::validate_name("").is_err());
    assert!(paths::validate_name(".hidden").is_err());
    assert!(paths::validate_name("../escape").is_err());
    assert!(paths::validate_name("bad name").is_err());
}

#[test]
fn profile_crud_and_metadata() {
    with_temp_home(|_| {
        let created = profile::create_profile(
            "work",
            CreateProfileOptions {
                color: Some("#10b981".into()),
                emoji: Some("💼".into()),
                description: Some("Work account".into()),
                ..Default::default()
            },
        )
        .unwrap();

        assert_eq!(created.metadata.name, "work");
        assert_eq!(created.metadata.kind, ProfileKind::Full);
        assert_eq!(created.metadata.emoji, "💼");
        assert_eq!(created.metadata.color, "#10b981");

        let updated = profile::update_metadata(
            "work",
            UpdateMetadataOptions {
                emoji: Some("⚡".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(updated.metadata.emoji, "⚡");

        let cloned = profile::clone_profile("work", "work-copy").unwrap();
        assert_eq!(cloned.metadata.name, "work-copy");

        let renamed = profile::rename_profile("work-copy", "work-v2").unwrap();
        assert_eq!(renamed.metadata.name, "work-v2");
        assert!(profile::get_profile("work-copy").is_err());

        let list = profile::list_profiles().unwrap();
        assert_eq!(list.len(), 2);

        profile::delete_profile("work-v2").unwrap();
        assert_eq!(profile::list_profiles().unwrap().len(), 1);
    });
}

#[test]
fn legacy_auth_only_profile_detected() {
    with_temp_home(|dir| {
        let legacy = dir.path().join("legacy-client");
        fs::create_dir_all(&legacy).unwrap();
        fs::write(legacy.join(".auth-only"), b"").unwrap();

        let info = profile::get_profile("legacy-client").unwrap();
        assert_eq!(info.metadata.kind, ProfileKind::AuthOnly);
    });
}

#[test]
fn template_save_and_instantiate() {
    with_temp_home(|_| {
        let p = profile::create_profile("base", CreateProfileOptions::default()).unwrap();
        let user_dir = paths::user_data_dir(&p.path).join("User");
        fs::create_dir_all(&user_dir).unwrap();
        fs::write(user_dir.join("settings.json"), r#"{"editor.fontSize": 15}"#).unwrap();

        let tpl = template::save_template("base", "rust-dev").unwrap();
        assert_eq!(tpl.name, "rust-dev");
        assert_eq!(template::list_templates().unwrap().len(), 1);

        let from_tpl = profile::create_profile(
            "new-proj",
            CreateProfileOptions {
                from_template: Some("rust-dev".into()),
                ..Default::default()
            },
        )
        .unwrap();
        let copied_settings = paths::user_data_dir(&from_tpl.path)
            .join("User")
            .join("settings.json");
        assert_eq!(
            fs::read_to_string(copied_settings).unwrap(),
            r#"{"editor.fontSize": 15}"#
        );

        template::delete_template("rust-dev").unwrap();
        assert!(template::list_templates().unwrap().is_empty());
    });
}

#[test]
fn sync_settings_dry_run_and_apply_creates_backup() {
    with_temp_home(|_| {
        let src = profile::create_profile("src", CreateProfileOptions::default()).unwrap();
        let dst = profile::create_profile("dst", CreateProfileOptions::default()).unwrap();

        let src_user = paths::user_data_dir(&src.path).join("User");
        let dst_user = paths::user_data_dir(&dst.path).join("User");
        fs::create_dir_all(&src_user).unwrap();
        fs::create_dir_all(&dst_user).unwrap();
        fs::write(src_user.join("settings.json"), r#"{"theme":"dark"}"#).unwrap();
        fs::write(dst_user.join("settings.json"), r#"{"theme":"light"}"#).unwrap();

        let dry = sync::sync_profiles(
            "src",
            "dst",
            SyncOptions {
                settings: true,
                dry_run: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert!(dry.items[0].changed);
        assert_eq!(
            fs::read_to_string(dst_user.join("settings.json")).unwrap(),
            r#"{"theme":"light"}"#
        );

        let applied = sync::sync_profiles(
            "src",
            "dst",
            SyncOptions {
                settings: true,
                dry_run: false,
                ..Default::default()
            },
        )
        .unwrap();
        assert!(applied.items[0].changed);
        assert_eq!(
            fs::read_to_string(dst_user.join("settings.json")).unwrap(),
            r#"{"theme":"dark"}"#
        );
        assert_eq!(
            fs::read_to_string(dst_user.join("settings.json.bak")).unwrap(),
            r#"{"theme":"light"}"#
        );
    });
}

#[test]
fn parse_hex_color_works() {
    assert_eq!(ungravity_core::icon::parse_hex_color("#10b981"), (16, 185, 129));
    assert_eq!(ungravity_core::icon::parse_hex_color("ef4444"), (239, 68, 68));
    assert_eq!(ungravity_core::icon::parse_hex_color("invalid"), (99, 102, 241));
}
