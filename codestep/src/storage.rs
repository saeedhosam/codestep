use crate::curriculum::DEFAULT_GPUI_COURSE_SLUG;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CourseProgress {
    pub selected_season: usize,
    pub selected_episode: usize,
    #[serde(default)]
    pub typed_by_ep: HashMap<String, String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SavedProgress {
    #[serde(default)]
    pub last_course: Option<String>,
    #[serde(default)]
    pub code_font_px: f32,
    #[serde(default)]
    pub muted_docs: Vec<String>,
    #[serde(default)]
    pub courses: HashMap<String, CourseProgress>,
}

/// Legacy single-course schema from `learn-gpui/progress.json` for seamless migration.
#[derive(Clone, Debug, Default, Deserialize)]
struct LegacySavedProgress {
    #[serde(default)]
    selected_season: usize,
    #[serde(default)]
    selected_episode: usize,
    #[serde(default)]
    code_font_px: f32,
    #[serde(default)]
    typed_by_ep: HashMap<String, String>,
    #[serde(default)]
    muted_docs: Vec<String>,
}

fn app_data_root(app_folder: &str) -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME").map(|home| {
            PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join(app_folder)
        })
    }
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA").map(|appdata| PathBuf::from(appdata).join(app_folder))
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        if let Some(xdg) = std::env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
            return Some(PathBuf::from(xdg).join(app_folder));
        }
        std::env::var_os("HOME").map(|home| {
            PathBuf::from(home)
                .join(".local")
                .join("share")
                .join(app_folder)
        })
    }
}

/// Standard OS user-data directory for CodeStep:
/// - Linux: `$XDG_DATA_HOME/codestep` or `~/.local/share/codestep`
/// - macOS: `~/Library/Application Support/codestep`
/// - Windows: `%APPDATA%\codestep`
pub fn data_dir() -> Option<PathBuf> {
    app_data_root("codestep")
}

pub fn courses_dir() -> Option<PathBuf> {
    data_dir().map(|d| d.join("courses"))
}

pub fn sandbox_root_dir() -> Option<PathBuf> {
    data_dir().map(|d| d.join("sandbox"))
}

pub fn progress_path() -> Option<PathBuf> {
    data_dir().map(|d| d.join("progress.json"))
}

fn legacy_progress_path() -> Option<PathBuf> {
    app_data_root("learn-gpui").map(|d| d.join("progress.json"))
}

pub fn parse_progress_json(raw: &str) -> SavedProgress {
    if let Ok(parsed) = serde_json::from_str::<SavedProgress>(raw)
        && (!parsed.courses.is_empty() || parsed.last_course.is_some())
    {
        return parsed;
    }
    if let Ok(legacy) = serde_json::from_str::<LegacySavedProgress>(raw) {
        let mut courses = HashMap::new();
        if !legacy.typed_by_ep.is_empty()
            || legacy.selected_season > 0
            || legacy.selected_episode > 0
        {
            courses.insert(
                DEFAULT_GPUI_COURSE_SLUG.to_string(),
                CourseProgress {
                    selected_season: legacy.selected_season,
                    selected_episode: legacy.selected_episode,
                    typed_by_ep: legacy.typed_by_ep,
                },
            );
        }
        return SavedProgress {
            last_course: if courses.is_empty() {
                None
            } else {
                Some(DEFAULT_GPUI_COURSE_SLUG.to_string())
            },
            code_font_px: legacy.code_font_px,
            muted_docs: legacy.muted_docs,
            courses,
        };
    }
    SavedProgress::default()
}

pub fn load_progress() -> SavedProgress {
    if let Some(path) = progress_path()
        && let Ok(raw) = std::fs::read_to_string(&path)
    {
        return parse_progress_json(&raw);
    }
    // One-time migration from legacy learn-gpui/progress.json
    if let Some(legacy_path) = legacy_progress_path()
        && let Ok(raw) = std::fs::read_to_string(&legacy_path)
    {
        let migrated = parse_progress_json(&raw);
        save_progress(&migrated);
        return migrated;
    }
    SavedProgress::default()
}

pub fn save_progress(progress: &SavedProgress) {
    use std::io::Write;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    let Some(path) = progress_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let Ok(json) = serde_json::to_string_pretty(progress) else {
        return;
    };
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp_path = path.with_extension(format!("json.{}.{}.tmp", std::process::id(), seq));
    let write_res = std::fs::File::create(&tmp_path).and_then(|mut f| {
        f.write_all(json.as_bytes())?;
        f.sync_all()
    });
    if write_res.is_ok() {
        if std::fs::rename(&tmp_path, &path).is_err() {
            let _ = std::fs::remove_file(&tmp_path);
        }
    } else {
        let _ = std::fs::remove_file(&tmp_path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_legacy_flat_progress_into_gpui_course() {
        let legacy_json = r#"{
            "selected_season": 1,
            "selected_episode": 2,
            "code_font_px": 16.0,
            "typed_by_ep": { "s1e01": "fn main() {}" },
            "muted_docs": ["div"]
        }"#;
        let parsed = parse_progress_json(legacy_json);
        assert_eq!(parsed.last_course.as_deref(), Some(DEFAULT_GPUI_COURSE_SLUG));
        assert_eq!(parsed.code_font_px, 16.0);
        assert_eq!(parsed.muted_docs, vec!["div"]);
        let gpui = parsed.courses.get(DEFAULT_GPUI_COURSE_SLUG).unwrap();
        assert_eq!(gpui.selected_season, 1);
        assert_eq!(gpui.selected_episode, 2);
        assert_eq!(
            gpui.typed_by_ep.get("s1e01").map(String::as_str),
            Some("fn main() {}")
        );
    }

    #[test]
    fn preserves_multi_course_progress() {
        let mut courses = HashMap::new();
        courses.insert(
            "rust-cli".to_string(),
            CourseProgress {
                selected_season: 0,
                selected_episode: 3,
                typed_by_ep: HashMap::from([("e1".to_string(), "println!(\"hi\");".to_string())]),
            },
        );
        let saved = SavedProgress {
            last_course: Some("rust-cli".to_string()),
            code_font_px: 15.0,
            muted_docs: vec![],
            courses,
        };
        let raw = serde_json::to_string(&saved).unwrap();
        let round_trip = parse_progress_json(&raw);
        assert_eq!(round_trip.last_course.as_deref(), Some("rust-cli"));
        assert_eq!(round_trip.courses["rust-cli"].selected_episode, 3);
    }
}
