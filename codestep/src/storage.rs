use crate::curriculum::{DEFAULT_GPUI_COURSE_SLUG, is_retired_gpui_slug};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StorageError {
    UnavailableDataDir,
    SerializeFailed(String),
    Io(String),
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnavailableDataDir => {
                write!(
                    f,
                    "Could not determine OS user-data directory for saving progress."
                )
            }
            Self::SerializeFailed(msg) | Self::Io(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for StorageError {}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ChallengeProgress {
    #[serde(default)]
    pub draft: String,
    #[serde(default)]
    pub passed: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CourseProgress {
    #[serde(default, alias = "selected_season")]
    pub selected_chapter: usize,
    #[serde(default, alias = "selected_episode")]
    pub selected_lesson: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bundle_version: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected_challenge: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub challenge_drafts: BTreeMap<String, ChallengeProgress>,
    #[serde(default, alias = "typed_by_ep")]
    pub typed_by_lesson: HashMap<String, String>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub typed_files_by_lesson: HashMap<String, BTreeMap<String, String>>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypingStyle {
    Vim,
    #[default]
    #[serde(other)]
    Normal,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppTheme {
    Graphite,
    #[default]
    #[serde(other)]
    Dracula,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SavedProgress {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub recalled: BTreeMap<String, std::collections::BTreeSet<String>>,
    #[serde(default)]
    pub workshop: WorkshopProgress,
    #[serde(default)]
    pub last_course: Option<String>,
    #[serde(default)]
    pub code_font_px: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app_zoom_percent: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bottom_pane_height: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checkpoint_popups: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub typing_style: Option<TypingStyle>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format_challenges_before_check: Option<bool>,
    #[serde(
        default,
        rename = "editor_theme",
        skip_serializing_if = "Option::is_none"
    )]
    pub app_theme: Option<AppTheme>,
    #[serde(default)]
    pub courses: HashMap<String, CourseProgress>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkshopProgress {
    pub discoveries: std::collections::BTreeSet<String>,
    pub mastered: std::collections::BTreeSet<String>,
    pub compact: bool,
}

impl SavedProgress {
    pub fn app_theme(&self) -> AppTheme {
        self.app_theme.unwrap_or_default()
    }

    pub fn typing_style(&self) -> TypingStyle {
        self.typing_style.unwrap_or_default()
    }

    pub fn format_challenges_before_check(&self) -> bool {
        self.format_challenges_before_check.unwrap_or_default()
    }

    pub fn checkpoint_popups_enabled(&self) -> bool {
        self.checkpoint_popups.unwrap_or(true)
    }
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
    #[cfg(feature = "desktop-smoke")]
    if let Some(path) = desktop_smoke_data_dir() {
        return Some(path);
    }
    app_data_root("codestep")
}

#[cfg(feature = "desktop-smoke")]
pub fn desktop_smoke_data_dir() -> Option<PathBuf> {
    std::env::var_os("CODESTEP_SMOKE_DATA_DIR")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute() && path.is_dir())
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
    #[cfg(feature = "desktop-smoke")]
    if desktop_smoke_data_dir().is_some() {
        return None;
    }
    app_data_root("learn-gpui").map(|d| d.join("progress.json"))
}

fn restore_renamed_gpui_progress(progress: &mut SavedProgress, is_old: impl Fn(&str) -> bool) {
    if progress.last_course.as_deref().is_some_and(&is_old) {
        progress.last_course = Some(DEFAULT_GPUI_COURSE_SLUG.to_owned());
    }
    // If both records exist, prefer the newer course's record for the UI but
    // do not delete the old record; it may contain work not in the new one.
    if progress.courses.contains_key(DEFAULT_GPUI_COURSE_SLUG) {
        return;
    }
    let old_key = progress.courses.keys().find(|key| is_old(key)).cloned();
    if let Some(key) = old_key
        && let Some(saved) = progress.courses.remove(&key)
    {
        progress
            .courses
            .insert(DEFAULT_GPUI_COURSE_SLUG.to_owned(), saved);
    }
}

pub fn parse_progress_json_strict(raw: &str) -> Result<SavedProgress, String> {
    if let Ok(mut parsed) = serde_json::from_str::<SavedProgress>(raw)
        && (!parsed.recalled.is_empty()
            || parsed.workshop != WorkshopProgress::default()
            || !parsed.courses.is_empty()
            || parsed.last_course.is_some()
            || parsed.app_zoom_percent.is_some()
            || parsed.bottom_pane_height.is_some()
            || parsed.checkpoint_popups.is_some()
            || parsed.typing_style.is_some()
            || parsed.format_challenges_before_check.is_some()
            || parsed.app_theme.is_some())
    {
        restore_renamed_gpui_progress(&mut parsed, is_retired_gpui_slug);
        if let Some(book) = parsed.courses.get("rust-the-book") {
            for (id, draft) in &book.challenge_drafts {
                if draft.passed && id.starts_with("rb_c4") {
                    parsed.workshop.mastered.insert(id.clone());
                }
            }
        }
        return Ok(parsed);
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
                    selected_chapter: legacy.selected_season,
                    selected_lesson: legacy.selected_episode,
                    bundle_version: None,
                    selected_challenge: None,
                    challenge_drafts: BTreeMap::new(),
                    typed_by_lesson: legacy.typed_by_ep,
                    typed_files_by_lesson: HashMap::new(),
                },
            );
        }
        return Ok(SavedProgress {
            last_course: if courses.is_empty() {
                None
            } else {
                Some(DEFAULT_GPUI_COURSE_SLUG.to_string())
            },
            recalled: Default::default(),
            workshop: WorkshopProgress::default(),
            code_font_px: legacy.code_font_px,
            app_zoom_percent: None,
            bottom_pane_height: None,
            checkpoint_popups: None,
            typing_style: None,
            format_challenges_before_check: None,
            app_theme: None,
            courses,
        });
    }
    Err("progress.json is malformed or unreadable JSON".to_string())
}

pub fn parse_progress_json(raw: &str) -> SavedProgress {
    parse_progress_json_strict(raw).unwrap_or_default()
}

fn quarantine_corrupt_file(path: &Path) -> Option<PathBuf> {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let backup = path.with_extension(format!("json.corrupt.{ts}"));
    if std::fs::rename(path, &backup).is_ok() {
        Some(backup)
    } else {
        None
    }
}

fn load_progress_from_path(path: &Path) -> (SavedProgress, Option<String>) {
    let Ok(raw) = std::fs::read_to_string(path) else {
        return (SavedProgress::default(), None);
    };
    match parse_progress_json_strict(&raw) {
        Ok(progress) => (progress, None),
        Err(_) => {
            let warn = if let Some(backup) = quarantine_corrupt_file(path) {
                format!(
                    "Recovered from corrupt progress file (backup saved to {}).",
                    backup.display()
                )
            } else {
                "Recovered from corrupt progress file.".to_string()
            };
            (SavedProgress::default(), Some(warn))
        }
    }
}

pub fn load_progress_with_warning() -> (SavedProgress, Option<String>) {
    if let Some(path) = progress_path()
        && path.exists()
    {
        return load_progress_from_path(&path);
    }
    // One-time migration from legacy learn-gpui/progress.json
    if let Some(legacy_path) = legacy_progress_path()
        && let Ok(raw) = std::fs::read_to_string(&legacy_path)
    {
        let migrated = parse_progress_json(&raw);
        let _ = save_progress(&migrated);
        return (migrated, None);
    }
    (SavedProgress::default(), None)
}

pub fn load_progress() -> SavedProgress {
    load_progress_with_warning().0
}

/// Before changing any rows, retain an exact local copy (including unknown future fields).
pub fn backup_progress_before_rust_book_upgrade(version: u32) -> Result<(), StorageError> {
    let path = progress_path().ok_or(StorageError::UnavailableDataDir)?;
    backup_progress_at_path(&path, version)
}

pub fn backup_progress_before_gpui_upgrade() -> Result<(), StorageError> {
    let path = progress_path().ok_or(StorageError::UnavailableDataDir)?;
    backup_progress_at_path_named(&path, "pre-gpui-v2")
}

fn backup_progress_at_path(path: &Path, version: u32) -> Result<(), StorageError> {
    backup_progress_at_path_named(path, &format!("pre-rust-book-v{version}"))
}

fn backup_progress_at_path_named(path: &Path, prefix: &str) -> Result<(), StorageError> {
    use std::io::{ErrorKind, Write};
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(()),
        Err(err) => {
            return Err(StorageError::Io(format!(
                "Could not read old progress: {err}"
            )));
        }
    };
    for generation in 0.. {
        let extension = if generation == 0 {
            format!("{prefix}.json")
        } else {
            format!("{prefix}.{generation}.json")
        };
        let backup = path.with_extension(extension);
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&backup)
        {
            Ok(mut file) => {
                if let Err(err) = file.write_all(&bytes).and_then(|()| file.sync_all()) {
                    drop(file);
                    let _ = std::fs::remove_file(&backup);
                    return Err(StorageError::Io(format!(
                        "Could not back up old progress: {err}"
                    )));
                }
                return Ok(());
            }
            Err(err) if err.kind() == ErrorKind::AlreadyExists => {
                if std::fs::read(&backup).is_ok_and(|saved| saved == bytes) {
                    return Ok(());
                }
            }
            Err(err) => {
                return Err(StorageError::Io(format!(
                    "Could not create progress backup: {err}"
                )));
            }
        }
    }
    unreachable!("a new backup name is allocated or the filesystem returns an error")
}

fn save_progress_to_path(path: &Path, progress: &SavedProgress) -> Result<(), StorageError> {
    use std::io::Write;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| StorageError::Io(format!("Failed to create progress directory: {e}")))?;
    }
    let json = serde_json::to_string_pretty(progress)
        .map_err(|e| StorageError::SerializeFailed(format!("Failed to serialize progress: {e}")))?;
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp_path = path.with_extension(format!("json.{}.{}.tmp", std::process::id(), seq));
    let write_res = std::fs::File::create(&tmp_path).and_then(|mut f| {
        f.write_all(json.as_bytes())?;
        f.sync_all()
    });
    if let Err(e) = write_res {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(StorageError::Io(format!(
            "Failed to write progress file: {e}"
        )));
    }
    if let Err(e) = std::fs::rename(&tmp_path, path) {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(StorageError::Io(format!(
            "Failed to finalize progress file: {e}"
        )));
    }
    Ok(())
}

pub fn save_progress(progress: &SavedProgress) -> Result<(), StorageError> {
    let Some(path) = progress_path() else {
        return Err(StorageError::UnavailableDataDir);
    };
    save_progress_to_path(&path, progress)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn challenge_formatting_is_opt_in_and_round_trips() {
        let mut progress = parse_progress_json("{}");
        assert!(!progress.format_challenges_before_check());
        for enabled in [true, false] {
            progress.format_challenges_before_check = Some(enabled);
            let raw = serde_json::to_string(&progress).unwrap();
            assert_eq!(
                parse_progress_json(&raw).format_challenges_before_check(),
                enabled
            );
        }
    }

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
        assert_eq!(
            parsed.last_course.as_deref(),
            Some(DEFAULT_GPUI_COURSE_SLUG)
        );
        assert_eq!(parsed.code_font_px, 16.0);
        assert_eq!(parsed.app_zoom_percent, None);
        let gpui = parsed.courses.get(DEFAULT_GPUI_COURSE_SLUG).unwrap();
        assert_eq!(gpui.selected_chapter, 1);
        assert_eq!(gpui.selected_lesson, 2);
        assert_eq!(
            gpui.typed_by_lesson.get("s1e01").map(String::as_str),
            Some("fn main() {}")
        );
    }

    #[test]
    fn renamed_gpui_keeps_selection_and_drafts() {
        let old_slug = "legacy-course-fixture";
        let saved = CourseProgress {
            selected_chapter: 2,
            selected_lesson: 3,
            bundle_version: Some(1),
            typed_by_lesson: HashMap::from([("g3e04".into(), "partial draft".into())]),
            ..Default::default()
        };
        let mut progress = SavedProgress {
            last_course: Some(old_slug.into()),
            courses: HashMap::from([(old_slug.into(), saved)]),
            ..Default::default()
        };
        restore_renamed_gpui_progress(&mut progress, |slug| slug == old_slug);
        assert_eq!(
            progress.last_course.as_deref(),
            Some(DEFAULT_GPUI_COURSE_SLUG)
        );
        assert!(!progress.courses.contains_key(old_slug));
        let restored = &progress.courses[DEFAULT_GPUI_COURSE_SLUG];
        assert_eq!(
            (restored.selected_chapter, restored.selected_lesson),
            (2, 3)
        );
        assert_eq!(restored.bundle_version, Some(1));
        assert_eq!(restored.typed_by_lesson["g3e04"], "partial draft");
    }

    #[test]
    fn deserializes_legacy_multi_course_progress_aliases() {
        let old_multi_json = r#"{
            "last_course": "gpui-fundamentals",
            "code_font_px": 15.0,
            "muted_docs": [],
            "courses": {
                "gpui-fundamentals": {
                    "selected_season": 2,
                    "selected_episode": 4,
                    "typed_by_ep": { "s3e05": "let x = 42;" }
                }
            }
        }"#;
        let parsed = parse_progress_json(old_multi_json);
        let cp = parsed.courses.get("gpui-fundamentals").unwrap();
        assert_eq!(cp.selected_chapter, 2);
        assert_eq!(cp.selected_lesson, 4);
        assert_eq!(
            cp.typed_by_lesson.get("s3e05").map(String::as_str),
            Some("let x = 42;")
        );
    }

    #[test]
    fn preserves_multi_course_progress() {
        let mut courses = HashMap::new();
        courses.insert(
            "rust-cli".to_string(),
            CourseProgress {
                selected_chapter: 0,
                selected_lesson: 3,
                bundle_version: Some(11),
                selected_challenge: Some("challenge".into()),
                challenge_drafts: BTreeMap::from([(
                    "challenge".into(),
                    ChallengeProgress {
                        draft: "fn main() {}".into(),
                        passed: true,
                    },
                )]),
                typed_by_lesson: HashMap::from([(
                    "e1".to_string(),
                    "println!(\"hi\");".to_string(),
                )]),
                typed_files_by_lesson: HashMap::from([(
                    "e2".to_string(),
                    BTreeMap::from([
                        ("src/main.rs".to_string(), "mod a; fn main() {}".to_string()),
                        ("src/a.rs".to_string(), "pub fn hi() {}".to_string()),
                    ]),
                )]),
            },
        );
        let saved = SavedProgress {
            recalled: Default::default(),
            workshop: Default::default(),
            last_course: Some("rust-cli".to_string()),
            code_font_px: 15.0,
            app_zoom_percent: Some(115),
            bottom_pane_height: Some(240),
            checkpoint_popups: None,
            typing_style: None,
            format_challenges_before_check: None,
            app_theme: None,
            courses,
        };
        let raw = serde_json::to_string(&saved).unwrap();
        let round_trip = parse_progress_json(&raw);
        assert_eq!(round_trip.last_course.as_deref(), Some("rust-cli"));
        assert_eq!(round_trip.bottom_pane_height, Some(240));
        assert_eq!(round_trip.courses["rust-cli"].selected_lesson, 3);
        assert_eq!(round_trip.courses["rust-cli"].bundle_version, Some(11));
        let restored = &round_trip.courses["rust-cli"];
        assert_eq!(restored.selected_challenge.as_deref(), Some("challenge"));
        assert_eq!(restored.challenge_drafts["challenge"].draft, "fn main() {}");
        assert!(restored.challenge_drafts["challenge"].passed);
        assert_eq!(
            round_trip.courses["rust-cli"].typed_files_by_lesson["e2"]
                .get("src/a.rs")
                .map(String::as_str),
            Some("pub fn hi() {}")
        );
    }

    #[test]
    fn corrupt_progress_file_is_quarantined_instead_of_silently_wiped() {
        let dir = std::env::temp_dir().join(format!(
            "codestep-storage-corrupt-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("progress.json");
        std::fs::write(&path, "{not valid json!!!").unwrap();

        let (progress, warning) = load_progress_from_path(&path);
        assert!(progress.courses.is_empty());
        assert!(warning.is_some());
        assert!(
            !path.exists(),
            "original corrupt file should be renamed away"
        );

        let backups: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .filter(|e| {
                e.file_name()
                    .to_string_lossy()
                    .starts_with("progress.json.corrupt.")
            })
            .collect();
        assert_eq!(backups.len(), 1, "expected exactly 1 quarantined backup");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn app_zoom_round_trips_before_the_first_course_is_opened() {
        let saved = SavedProgress {
            app_zoom_percent: Some(125),
            ..Default::default()
        };
        let raw = serde_json::to_string(&saved).unwrap();
        let restored = parse_progress_json_strict(&raw).unwrap();
        assert_eq!(restored.app_zoom_percent, Some(125));
        assert!(restored.courses.is_empty());
    }

    #[test]
    fn app_theme_persists_separately_from_course_data() {
        let old = parse_progress_json_strict(r#"{"code_font_px":15}"#).unwrap();
        assert_eq!(old.app_theme(), AppTheme::Dracula);
        let graphite = parse_progress_json_strict(r#"{"editor_theme":"graphite"}"#).unwrap();
        assert_eq!(graphite.app_theme(), AppTheme::Graphite);
        let saved = serde_json::to_string(&graphite).unwrap();
        assert_eq!(
            parse_progress_json_strict(&saved).unwrap().app_theme(),
            AppTheme::Graphite,
        );
        let future =
            parse_progress_json_strict(r#"{"editor_theme":"future","typing_style":"vim"}"#)
                .unwrap();
        assert_eq!(future.app_theme(), AppTheme::Dracula);
        assert_eq!(future.typing_style(), TypingStyle::Vim);
    }

    #[test]
    fn typing_style_defaults_to_normal_and_survives_without_course_data() {
        let old = parse_progress_json_strict(r#"{"selected_season":2}"#).unwrap();
        assert_eq!(old.typing_style(), TypingStyle::Normal);
        let saved = parse_progress_json_strict(r#"{"typing_style":"vim"}"#).unwrap();
        assert_eq!(saved.typing_style(), TypingStyle::Vim);
        let serialized = serde_json::to_string(&saved).unwrap();
        assert_eq!(
            parse_progress_json_strict(&serialized)
                .unwrap()
                .typing_style(),
            TypingStyle::Vim,
        );
        let future = parse_progress_json_strict(
            r#"{"typing_style":"future","last_course":"rust-the-book"}"#,
        )
        .unwrap();
        assert_eq!(future.typing_style(), TypingStyle::Normal);
        assert_eq!(future.last_course.as_deref(), Some("rust-the-book"));
    }

    #[test]
    fn checkpoint_popups_default_to_on_and_round_trip_without_a_course() {
        assert!(SavedProgress::default().checkpoint_popups_enabled());
        for raw in [
            r#"{"last_course":"rust-the-book","courses":{}}"#,
            r#"{"selected_season":2}"#,
        ] {
            assert!(
                parse_progress_json_strict(raw)
                    .unwrap()
                    .checkpoint_popups_enabled()
            );
        }

        for enabled in [false, true] {
            let saved = SavedProgress {
                checkpoint_popups: Some(enabled),
                ..Default::default()
            };
            let raw = serde_json::to_string(&saved).unwrap();
            let restored = parse_progress_json_strict(&raw).unwrap();
            assert_eq!(restored.checkpoint_popups, Some(enabled));
            assert_eq!(restored.checkpoint_popups_enabled(), enabled);
            assert!(restored.courses.is_empty());
        }
    }

    #[test]
    fn atomic_save_and_reload_round_trips() {
        let dir =
            std::env::temp_dir().join(format!("codestep-storage-save-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("progress.json");
        let saved = SavedProgress {
            recalled: Default::default(),
            workshop: Default::default(),
            last_course: Some("rust-the-book".to_string()),
            code_font_px: 16.0,
            app_zoom_percent: Some(90),
            checkpoint_popups: Some(false),
            typing_style: None,
            format_challenges_before_check: None,
            app_theme: None,
            courses: HashMap::new(),
            bottom_pane_height: None,
        };
        save_progress_to_path(&path, &saved).unwrap();
        let (reloaded, warn) = load_progress_from_path(&path);
        assert!(warn.is_none());
        assert_eq!(reloaded.last_course.as_deref(), Some("rust-the-book"));
        assert_eq!(reloaded.code_font_px, 16.0);
        assert_eq!(reloaded.app_zoom_percent, Some(90));
        assert!(!reloaded.checkpoint_popups_enabled());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn course_upgrade_keeps_byte_exact_backups_without_replacing_previous_generations() {
        let dir = std::env::temp_dir().join(format!(
            "codestep-storage-upgrade-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("progress.json");
        let first = dir.join("progress.pre-rust-book-v13.json");
        let second = dir.join("progress.pre-rust-book-v13.1.json");
        let old = b"{ \"unknown-field\": true }\n";
        let later = b"{ \"unknown-field\": false }\n";
        // First launch without a saved file has nothing to back up.
        backup_progress_at_path(&path, 13).unwrap();
        assert!(!first.exists());

        std::fs::write(&path, old).unwrap();
        backup_progress_at_path(&path, 13).unwrap();
        backup_progress_at_path(&path, 13).unwrap();
        assert_eq!(std::fs::read(&first).unwrap(), old);
        assert!(!second.exists());

        std::fs::write(&path, later).unwrap();
        backup_progress_at_path(&path, 13).unwrap();
        assert_eq!(std::fs::read(&first).unwrap(), old);
        assert_eq!(std::fs::read(&second).unwrap(), later);
        backup_progress_at_path(&path, 14).unwrap();
        assert_eq!(
            std::fs::read(dir.join("progress.pre-rust-book-v14.json")).unwrap(),
            later
        );
        assert_eq!(std::fs::read(&first).unwrap(), old);
        assert_eq!(std::fs::read(&path).unwrap(), later);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
#[test]
fn workshop_imports_passes_and_keeps_history_after_an_edit() {
    let id = "rb_c4e01_challenge_move_into_block";
    let mut saved = parse_progress_json_strict(r#"{"courses":{"rust-the-book":{"challenge_drafts":{"rb_c4e01_challenge_move_into_block":{"draft":"partial","passed":true}}}}}"#).unwrap();
    assert!(saved.workshop.mastered.contains(id));
    saved
        .courses
        .get_mut("rust-the-book")
        .unwrap()
        .challenge_drafts
        .get_mut(id)
        .unwrap()
        .passed = false;
    saved.workshop.discoveries.insert("rb_c4e01".into());
    saved.workshop.compact = true;
    let restored = parse_progress_json_strict(&serde_json::to_string(&saved).unwrap()).unwrap();
    assert_eq!(restored.workshop, saved.workshop);
    let draft = &restored.courses["rust-the-book"].challenge_drafts[id];
    assert_eq!(draft.draft, "partial");
    assert!(!draft.passed);
}
