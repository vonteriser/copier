//! Background capture. A listener thread receives OS change notifications and
//! a worker thread reads and stores, so the UI thread is never involved.
use super::{capture, platform};
use crate::AppState;
use clipboard_master::{CallbackResult, ClipboardHandler, Master};
use std::sync::atomic::Ordering;
use std::sync::mpsc::{channel, Sender};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

struct Listener(Sender<()>);

impl ClipboardHandler for Listener {
    fn on_clipboard_change(&mut self) -> CallbackResult {
        match self.0.send(()) {
            Ok(()) => CallbackResult::Next,
            Err(_) => CallbackResult::Stop,
        }
    }

    fn on_clipboard_error(&mut self, error: std::io::Error) -> CallbackResult {
        eprintln!("clipboard listener error: {error}");
        std::thread::sleep(Duration::from_secs(1));
        CallbackResult::Next
    }
}

fn report(app: &AppHandle, message: String) {
    eprintln!("{message}");
    let _ = app.emit("capture-error", message);
}

pub fn start(app: AppHandle) {
    let (tx, rx) = channel();
    let listener_app = app.clone();
    std::thread::spawn(move || match Master::new(Listener(tx)) {
        Ok(mut master) => {
            if let Err(e) = master.run() {
                report(&listener_app, format!("Clipboard monitoring stopped: {e}"));
            }
        }
        Err(e) => report(&listener_app, format!("Clipboard monitoring could not start: {e}")),
    });

    std::thread::spawn(move || {
        let mut clipboard = None;
        while rx.recv().is_ok() {
            // Applications often set the clipboard several times per copy.
            std::thread::sleep(Duration::from_millis(100));
            while rx.try_recv().is_ok() {}

            let state = app.state::<AppState>();
            let Ok(settings) = state.store().settings() else { continue };
            if settings.capture_paused {
                continue;
            }
            let sequence = platform::sequence_number();
            if sequence.is_some_and(|s| s == state.own_write.load(Ordering::SeqCst)) {
                continue; // COPIER put this there itself
            }
            if platform::is_excluded() {
                continue;
            }
            if clipboard.is_none() {
                clipboard = arboard::Clipboard::new().ok();
            }
            let Some(cb) = clipboard.as_mut() else {
                report(&app, "The clipboard is unavailable.".into());
                continue;
            };
            let source = platform::source_app();
            let captured = match capture::read(cb, &settings) {
                Ok(Some(c)) => c,
                Ok(None) => continue,
                Err(e) => {
                    report(&app, format!("Could not read the clipboard: {e}"));
                    clipboard = None;
                    continue;
                }
            };
            // Hashing and PNG encoding happen without holding the database lock.
            let result = copier_core::history::prepare(captured).and_then(|prepared| {
                let Some(prepared) = prepared else { return Ok(false) };
                let store = state.store();
                store.insert(prepared, source.as_deref())?;
                store.apply_retention(&settings)?;
                Ok(true)
            });
            match result {
                Ok(true) => {
                    let _ = app.emit("history-changed", ());
                }
                Ok(false) => {}
                Err(e) => report(&app, format!("Could not save the copied item: {e}")),
            }
        }
    });
}
