use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Global shortcut for Quick Search, in Tauri accelerator syntax.
    pub shortcut: String,
    /// Maximum number of unprotected history entries. 0 = unlimited.
    pub max_items: u32,
    /// Remove unprotected entries not used for this many days. 0 = never.
    pub max_age_days: u32,
    pub capture_paused: bool,
    pub capture_images: bool,
    pub capture_files: bool,
    /// Text clips larger than this many megabytes are ignored.
    pub max_text_mb: u32,
    pub close_to_tray: bool,
    pub theme: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            shortcut: "Alt+Shift+V".into(),
            max_items: 5000,
            max_age_days: 0,
            capture_paused: false,
            capture_images: true,
            capture_files: true,
            max_text_mb: 5,
            close_to_tray: true,
            theme: "dark".into(),
        }
    }
}
