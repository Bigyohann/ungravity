mod commands;
mod tray;

use std::collections::HashMap;
use std::time::Duration;

use tauri::Emitter;
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let shortcut = Shortcut::new(Some(Modifiers::SUPER | Modifiers::SHIFT), Code::KeyM);

    let mut builder = tauri::Builder::default()
        .plugin(tauri_plugin_positioner::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(move |app, sc, event| {
                    if sc == &shortcut && event.state() == ShortcutState::Pressed {
                        tray::toggle_popover(app);
                    }
                })
                .build(),
        );

    #[cfg(target_os = "macos")]
    {
        builder = builder.plugin(tauri_nspanel::init());
    }

    builder
        .setup(move |app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            tray::setup_tray(app.handle())?;

            let _ = app.global_shortcut().register(shortcut);

            // Background process monitor emitting updates when running profiles change
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let mut prev: HashMap<String, u32> = HashMap::new();
                loop {
                    tokio::time::sleep(Duration::from_millis(2500)).await;
                    let current = tauri::async_runtime::spawn_blocking(|| {
                        ungravity_core::process::running_profiles()
                            .into_iter()
                            .map(|(k, v)| (k, v.pid))
                            .collect::<HashMap<String, u32>>()
                    })
                    .await
                    .unwrap_or_default();
                    if current != prev {
                        prev = current;
                        let _ = handle.emit("profiles-updated", ());
                    }
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_profiles,
            commands::create_profile,
            commands::delete_profile,
            commands::rename_profile,
            commands::clone_profile,
            commands::update_metadata,
            commands::launch_ide,
            commands::open_in_terminal,
            commands::stop_profile,
            commands::sync_profiles,
            commands::list_templates,
            commands::save_template,
            commands::delete_template,
            commands::rebuild_shortcut,
            commands::run_doctor,
            commands::open_dashboard,
            commands::hide_popover,
        ])
        .build(tauri::generate_context!())
        .expect("error while building ungravity-app")
        .run(|app_handle, event| {
            if let tauri::RunEvent::Reopen { .. } = event {
                tray::toggle_popover(app_handle);
            }
        });
}
