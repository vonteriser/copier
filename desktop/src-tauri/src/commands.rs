//! The only interface between the frontend and the backend.
use crate::{clipboard::platform, AppState};
use base64::Engine;
use copier_core::diff::{diff_lines, DiffLine};
use copier_core::{Collection, Item, ItemDetail, Kind, Query, Settings};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

type Cmd<T> = Result<T, String>;

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

fn changed(app: &AppHandle) {
    let _ = app.emit("history-changed", ());
}

#[tauri::command(async)]
pub fn list_items(state: State<AppState>, query: Query) -> Cmd<Vec<Item>> {
    state.store().list(&query).map_err(err)
}

#[derive(Serialize)]
pub struct Detail {
    #[serde(flatten)]
    detail: ItemDetail,
    missing_files: Vec<String>,
}

#[tauri::command(async)]
pub fn get_item(state: State<AppState>, id: i64) -> Cmd<Detail> {
    let detail = state.store().get(id).map_err(err)?;
    let missing_files = if matches!(detail.item.kind, Kind::Audio | Kind::FileReference) {
        detail.text.lines().filter(|p| !PathBuf::from(p).exists()).map(String::from).collect()
    } else {
        Vec::new()
    };
    Ok(Detail { detail, missing_files })
}

#[tauri::command(async)]
pub fn image_data(state: State<AppState>, id: i64, thumbnail: bool) -> Cmd<String> {
    let bytes = state.store().image_bytes(id, thumbnail).map_err(err)?;
    Ok(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)))
}

#[tauri::command(async)]
pub fn copy_item(app: AppHandle, state: State<AppState>, id: i64) -> Cmd<()> {
    let (detail, png) = {
        let store = state.store();
        let detail = store.get(id).map_err(err)?;
        let png = match detail.item.kind {
            Kind::Image => Some(store.image_bytes(id, false).map_err(err)?),
            _ => None,
        };
        (detail, png)
    };
    let mut guard = state.writer.lock().unwrap_or_else(|p| p.into_inner());
    if guard.is_none() {
        *guard = Some(arboard::Clipboard::new().map_err(err)?);
    }
    let clipboard = guard.as_mut().ok_or("the clipboard is unavailable")?;
    match detail.item.kind {
        Kind::Image => {
            let bytes = png.ok_or("the image file is missing")?;
            let decoded = image::load_from_memory(&bytes).map_err(err)?.to_rgba8();
            clipboard
                .set_image(arboard::ImageData {
                    width: decoded.width() as usize,
                    height: decoded.height() as usize,
                    bytes: decoded.into_raw().into(),
                })
                .map_err(err)?;
        }
        Kind::Audio | Kind::FileReference => {
            let existing: Vec<PathBuf> = detail.text.lines().map(PathBuf::from).filter(|p| p.exists()).collect();
            if existing.is_empty() {
                return Err("The referenced files no longer exist.".into());
            }
            clipboard.set().file_list(&existing).map_err(err)?;
        }
        _ => clipboard.set_text(detail.text).map_err(err)?,
    }
    if let Some(sequence) = platform::sequence_number() {
        state.own_write.store(sequence, Ordering::SeqCst);
    }
    state.store().touch(id).map_err(err)?;
    changed(&app);
    Ok(())
}

#[tauri::command(async)]
pub fn delete_items(app: AppHandle, state: State<AppState>, ids: Vec<i64>) -> Cmd<()> {
    state.store().delete(&ids).map_err(err)?;
    changed(&app);
    Ok(())
}

#[tauri::command]
pub fn set_pinned(app: AppHandle, state: State<AppState>, id: i64, pinned: bool) -> Cmd<()> {
    state.store().set_pinned(id, pinned).map_err(err)?;
    changed(&app);
    Ok(())
}

#[tauri::command]
pub fn set_kind(app: AppHandle, state: State<AppState>, id: i64, kind: Kind) -> Cmd<()> {
    state.store().set_kind(id, kind).map_err(err)?;
    changed(&app);
    Ok(())
}

#[tauri::command]
pub fn list_collections(state: State<AppState>) -> Cmd<Vec<Collection>> {
    state.store().collections().map_err(err)
}

#[tauri::command]
pub fn create_collection(app: AppHandle, state: State<AppState>, name: String) -> Cmd<i64> {
    let id = state.store().create_collection(&name).map_err(err)?;
    changed(&app);
    Ok(id)
}

#[tauri::command]
pub fn delete_collection(app: AppHandle, state: State<AppState>, id: i64) -> Cmd<()> {
    state.store().delete_collection(id).map_err(err)?;
    changed(&app);
    Ok(())
}

#[tauri::command]
pub fn set_collection(app: AppHandle, state: State<AppState>, ids: Vec<i64>, collection_id: Option<i64>) -> Cmd<()> {
    state.store().set_collection(&ids, collection_id).map_err(err)?;
    changed(&app);
    Ok(())
}

#[tauri::command(async)]
pub fn diff_items(state: State<AppState>, old_id: i64, new_id: i64) -> Cmd<Vec<DiffLine>> {
    let (old, new) = {
        let store = state.store();
        (store.get(old_id).map_err(err)?.text, store.get(new_id).map_err(err)?.text)
    };
    Ok(diff_lines(&old, &new))
}

#[tauri::command]
pub async fn export_image(app: AppHandle, id: i64) -> Cmd<bool> {
    let bytes = app.state::<AppState>().store().image_bytes(id, false).map_err(err)?;
    let Some(path) = app
        .dialog()
        .file()
        .set_file_name(format!("copier-{id}.png"))
        .add_filter("PNG image", &["png"])
        .blocking_save_file()
    else {
        return Ok(false);
    };
    std::fs::write(path.into_path().map_err(err)?, bytes).map_err(err)?;
    Ok(true)
}

/// Opens a stored link, only on explicit request and only for web/mail schemes.
#[tauri::command]
pub fn open_link(app: AppHandle, state: State<AppState>, id: i64) -> Cmd<()> {
    let detail = state.store().get(id).map_err(err)?;
    let url = detail.text.trim();
    if !copier_core::content_type::is_link(url) || url.to_ascii_lowercase().starts_with("ftp://") {
        return Err("Only web and mail links can be opened.".into());
    }
    let url = if url.to_ascii_lowercase().starts_with("www.") { format!("https://{url}") } else { url.to_string() };
    app.opener().open_url(url, None::<&str>).map_err(err)
}

#[derive(Serialize)]
pub struct Status {
    count: i64,
    data_dir: String,
    version: String,
    shortcut_error: Option<String>,
    autostart: bool,
}

#[tauri::command]
pub fn app_status(app: AppHandle, state: State<AppState>) -> Cmd<Status> {
    let (count, data_dir) = {
        let store = state.store();
        (store.count().map_err(err)?, store.root().display().to_string())
    };
    Ok(Status {
        count,
        data_dir,
        version: app.package_info().version.to_string(),
        shortcut_error: state.shortcut_error.lock().unwrap_or_else(|p| p.into_inner()).clone(),
        autostart: app.autolaunch().is_enabled().unwrap_or(false),
    })
}

#[tauri::command]
pub fn set_autostart(app: AppHandle, enabled: bool) -> Cmd<()> {
    let manager = app.autolaunch();
    if enabled { manager.enable() } else { manager.disable() }.map_err(err)
}

#[tauri::command]
pub fn get_settings(state: State<AppState>) -> Cmd<Settings> {
    state.store().settings().map_err(err)
}

#[tauri::command(async)]
pub fn save_settings(app: AppHandle, state: State<AppState>, settings: Settings) -> Cmd<()> {
    let old = state.store().settings().map_err(err)?;
    if old.shortcut != settings.shortcut || state.shortcut_error.lock().unwrap_or_else(|p| p.into_inner()).is_some() {
        crate::change_shortcut(&app, &old.shortcut, &settings.shortcut)?;
    }
    {
        let store = state.store();
        store.save_settings(&settings).map_err(err)?;
        store.apply_retention(&settings).map_err(err)?;
    }
    crate::sync_tray(&app, settings.capture_paused);
    let _ = app.emit("settings-changed", &settings);
    changed(&app);
    Ok(())
}

#[tauri::command(async)]
pub fn clear_history(app: AppHandle, state: State<AppState>, keep_protected: bool) -> Cmd<usize> {
    let n = state.store().clear(keep_protected).map_err(err)?;
    changed(&app);
    Ok(n)
}

#[tauri::command]
pub fn hide_quick(app: AppHandle) {
    if let Some(w) = app.get_webview_window("quick") {
        let _ = w.hide();
    }
}

#[tauri::command]
pub fn show_library(app: AppHandle) {
    crate::show_main(&app);
}
