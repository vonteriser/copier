mod clipboard;
mod commands;

use copier_core::Store;
use std::path::PathBuf;
use std::sync::atomic::AtomicU32;
use std::sync::{Mutex, MutexGuard};
use tauri::menu::{CheckMenuItem, Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, WindowEvent, Wry};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

pub struct AppState {
    store: Mutex<Store>,
    /// Kept alive because some platforms serve clipboard data from the owner.
    pub writer: Mutex<Option<arboard::Clipboard>>,
    pub own_write: AtomicU32,
    pub shortcut_error: Mutex<Option<String>>,
}

impl AppState {
    pub fn store(&self) -> MutexGuard<'_, Store> {
        self.store.lock().unwrap_or_else(|p| p.into_inner())
    }
}

struct PauseItem(CheckMenuItem<Wry>);

pub fn show_main(app: &AppHandle) {
    hide_window(app, "quick");
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

fn hide_window(app: &AppHandle, label: &str) {
    if let Some(w) = app.get_webview_window(label) {
        let _ = w.hide();
    }
}

fn toggle_quick(app: &AppHandle) {
    let Some(w) = app.get_webview_window("quick") else { return };
    if w.is_visible().unwrap_or(false) && w.is_focused().unwrap_or(false) {
        let _ = w.hide();
        return;
    }
    let _ = w.center();
    let _ = w.show();
    let _ = w.set_focus();
    let _ = app.emit_to("quick", "quick-shown", ());
}

/// Registers the new shortcut; on failure the previous one is restored.
pub fn change_shortcut(app: &AppHandle, old: &str, new: &str) -> Result<(), String> {
    let shortcuts = app.global_shortcut();
    let _ = shortcuts.unregister_all();
    let state = app.state::<AppState>();
    let mut error = state.shortcut_error.lock().unwrap_or_else(|p| p.into_inner());
    match shortcuts.register(new) {
        Ok(()) => {
            *error = None;
            Ok(())
        }
        Err(e) => {
            if old != new && shortcuts.register(old).is_ok() {
                *error = None;
            }
            Err(format!("Could not register {new}. Another application may be using it. ({e})"))
        }
    }
}

pub fn sync_tray(app: &AppHandle, paused: bool) {
    if let Some(item) = app.try_state::<PauseItem>() {
        let _ = item.0.set_checked(paused);
    }
}

/// `portable.txt` next to the executable keeps history beside the program.
fn data_dir(app: &AppHandle) -> Result<PathBuf, Box<dyn std::error::Error>> {
    if let Some(dir) = std::env::current_exe()?.parent() {
        if dir.join("portable.txt").exists() {
            return Ok(dir.join("data"));
        }
    }
    Ok(app.path().app_local_data_dir()?)
}

fn build_tray(app: &AppHandle, paused: bool) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Open Library", true, None::<&str>)?;
    let quick = MenuItem::with_id(app, "quick", "Quick Search", true, None::<&str>)?;
    let pause = CheckMenuItem::with_id(app, "pause", "Pause capture", true, paused, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit COPIER", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &quick, &pause, &quit])?;
    app.manage(PauseItem(pause));
    let mut tray = TrayIconBuilder::with_id("main")
        .tooltip("COPIER")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show_main(app),
            "quick" => toggle_quick(app),
            "pause" => {
                let state = app.state::<AppState>();
                let store = state.store();
                if let Ok(mut settings) = store.settings() {
                    settings.capture_paused = !settings.capture_paused;
                    let _ = store.save_settings(&settings);
                    drop(store);
                    sync_tray(app, settings.capture_paused);
                    let _ = app.emit("settings-changed", &settings);
                }
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                show_main(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

pub fn run() {
    tauri::Builder::default()
        // Must be first: a second launch just reveals the running instance.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show_main(app)))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--hidden"]),
        ))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _, event| {
                    if event.state() == ShortcutState::Pressed {
                        toggle_quick(app);
                    }
                })
                .build(),
        )
        .setup(|app| {
            let handle = app.handle().clone();
            let store = Store::open(data_dir(&handle)?)?;
            let settings = store.settings()?;
            store.apply_retention(&settings)?;
            store.cleanup_orphans()?;
            app.manage(AppState {
                store: Mutex::new(store),
                writer: Mutex::new(None),
                own_write: AtomicU32::new(0),
                shortcut_error: Mutex::new(None),
            });
            if let Err(e) = handle.global_shortcut().register(settings.shortcut.as_str()) {
                let message = format!("{} is unavailable: {e}", settings.shortcut);
                *handle.state::<AppState>().shortcut_error.lock().unwrap_or_else(|p| p.into_inner()) = Some(message);
            }
            // A missing tray must not stop the app; without one, closing quits.
            if let Err(e) = build_tray(&handle, settings.capture_paused) {
                eprintln!("tray unavailable: {e}");
            }
            clipboard::monitor::start(handle.clone());
            if !std::env::args().any(|a| a == "--hidden") {
                show_main(&handle);
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            let app = window.app_handle();
            match event {
                WindowEvent::CloseRequested { api, .. } => {
                    let to_tray = window.label() == "quick"
                        || (app.tray_by_id("main").is_some()
                            && app.state::<AppState>().store().settings().map(|s| s.close_to_tray).unwrap_or(true));
                    if to_tray {
                        api.prevent_close();
                        let _ = window.hide();
                    } else {
                        app.exit(0);
                    }
                }
                WindowEvent::Focused(false) if window.label() == "quick" => {
                    let _ = window.hide();
                }
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_items,
            commands::get_item,
            commands::image_data,
            commands::copy_item,
            commands::delete_items,
            commands::set_pinned,
            commands::set_kind,
            commands::list_collections,
            commands::create_collection,
            commands::delete_collection,
            commands::set_collection,
            commands::diff_items,
            commands::export_image,
            commands::open_link,
            commands::app_status,
            commands::set_autostart,
            commands::get_settings,
            commands::save_settings,
            commands::clear_history,
            commands::hide_quick,
            commands::show_library,
        ])
        .run(tauri::generate_context!())
        .expect("error while running COPIER");
}
