use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use tauri::{
    image::Image,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, WindowEvent,
};
use tauri_plugin_positioner::{Position, WindowExt};

#[cfg(target_os = "macos")]
tauri_nspanel::tauri_panel! {
    panel!(UngravityPopoverPanel {
        config: {
            can_become_key_window: true,
            is_floating_panel: true
        }
    })
}

static LAST_BLUR_HIDE: OnceLock<Mutex<Option<Instant>>> = OnceLock::new();

fn last_blur_hide() -> &'static Mutex<Option<Instant>> {
    LAST_BLUR_HIDE.get_or_init(|| Mutex::new(None))
}

pub fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let open_dash = MenuItem::with_id(app, "dashboard", "Open Dashboard", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit Ungravity", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open_dash, &quit])?;

    let icon = Image::from_bytes(include_bytes!("../icons/tray-icon.png"))?;

    TrayIconBuilder::with_id("main-tray")
        .icon(icon)
        .icon_as_template(true)
        .tooltip("Ungravity — Antigravity Profile Switcher")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "dashboard" => {
                if let Some(dash) = app.get_webview_window("dashboard") {
                    let _ = dash.show();
                    let _ = dash.unminimize();
                    let _ = dash.set_focus();
                }
            }
            "quit" => {
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            tauri_plugin_positioner::on_tray_event(tray.app_handle(), &event);
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                toggle_popover(tray.app_handle());
            }
        })
        .build(app)?;

    if let Some(popover) = app.get_webview_window("popover") {
        configure_popover_spaces(&popover);
        let pop_clone = popover.clone();
        popover.on_window_event(move |event| match event {
            WindowEvent::Focused(false) => {
                if let Ok(mut guard) = last_blur_hide().lock() {
                    *guard = Some(Instant::now());
                }
                let _ = pop_clone.hide();
            }
            WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                let _ = pop_clone.hide();
            }
            _ => {}
        });
    }

    // Keep dashboard alive on close so tray stays running
    if let Some(dash) = app.get_webview_window("dashboard") {
        let dash_clone = dash.clone();
        dash.on_window_event(move |event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = dash_clone.hide();
            }
        });
    }

    Ok(())
}

fn was_just_hidden_by_blur() -> bool {
    // On macOS, clicking the tray icon blurs the open popover (hiding it) right before
    // the tray click event fires. Skip re-opening if it was just hidden by blur.
    if let Ok(mut guard) = last_blur_hide().lock() {
        if let Some(ts) = guard.take() {
            if ts.elapsed() < Duration::from_millis(250) {
                return true;
            }
        }
    }
    false
}

pub fn toggle_popover(app: &AppHandle) {
    let Some(popover) = app.get_webview_window("popover") else {
        return;
    };

    #[cfg(target_os = "macos")]
    {
        use tauri_nspanel::ManagerExt;
        if let Ok(panel) = app.get_webview_panel("popover") {
            if panel.is_visible() {
                panel.hide();
                return;
            }
            if was_just_hidden_by_blur() {
                return;
            }
            let _ = popover.move_window(Position::TrayCenter);
            panel.show_and_make_key();
            return;
        }
    }

    if popover.is_visible().unwrap_or(false) {
        let _ = popover.hide();
        return;
    }

    if was_just_hidden_by_blur() {
        return;
    }

    let _ = popover.move_window(Position::TrayCenter);
    let _ = popover.show();
    let _ = popover.set_focus();
}

fn configure_popover_spaces(popover: &tauri::WebviewWindow) {
    #[cfg(target_os = "macos")]
    {
        use tauri_nspanel::{CollectionBehavior, PanelLevel, StyleMask, WebviewWindowExt};
        if let Ok(panel) = popover.to_panel::<UngravityPopoverPanel>() {
            panel.set_level(PanelLevel::MainMenu.value());
            panel.set_collection_behavior(
                CollectionBehavior::new()
                    .can_join_all_spaces()
                    .full_screen_auxiliary()
                    .ignores_cycle()
                    .value(),
            );
            let _ = panel.set_style_mask(StyleMask::empty().nonactivating_panel().value());
            panel.set_floating_panel(true);
            panel.set_hides_on_deactivate(false);
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = popover.set_visible_on_all_workspaces(true);
    }
}
