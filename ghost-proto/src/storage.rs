use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SavedProgress {
    pub selected_season: usize,
    pub selected_episode: usize,
    pub code_font_px: f32,
    pub typed_by_ep: HashMap<String, String>,
    pub muted_docs: Vec<String>,
}

/// Standard OS user-data directory (not cache, so OS cleaners won't wipe progress):
/// - Linux: `$XDG_DATA_HOME/learn-gpui/progress.json` or `~/.local/share/learn-gpui/progress.json`
/// - macOS: `~/Library/Application Support/learn-gpui/progress.json`
/// - Windows: `%APPDATA%\learn-gpui\progress.json`
pub fn progress_path() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME").map(|home| {
            PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("learn-gpui")
                .join("progress.json")
        })
    }
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA").map(|appdata| {
            PathBuf::from(appdata)
                .join("learn-gpui")
                .join("progress.json")
        })
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        if let Some(xdg) = std::env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
            return Some(PathBuf::from(xdg).join("learn-gpui").join("progress.json"));
        }
        std::env::var_os("HOME").map(|home| {
            PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("learn-gpui")
                .join("progress.json")
        })
    }
}

pub fn load_progress() -> SavedProgress {
    let Some(path) = progress_path() else {
        return SavedProgress::default();
    };
    let Ok(raw) = std::fs::read_to_string(path) else {
        return SavedProgress::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn save_progress(progress: &SavedProgress) {
    let Some(path) = progress_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let Ok(json) = serde_json::to_string_pretty(progress) else {
        return;
    };
    let tmp_path = path.with_extension("json.tmp");
    if std::fs::write(&tmp_path, json).is_ok() {
        let _ = std::fs::rename(tmp_path, path);
    }
}
