use crate::supabase_admin::AdminCourse;
use codestep::courses::{bundled_courses, fetch_catalog, fetch_remote_course};
use codestep::curriculum::validate_lesson_file_set;
use codestep::syntax::{parse_lesson_source, strip_source_annotations, validate_note_annotations};
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct StudioConfig {
    #[serde(default)]
    workspace_root: Option<PathBuf>,
}

/// Returns the standard OS user-data directory for CodeStep Studio:
/// - macOS: `~/Library/Application Support/codestep-studio`
/// - Windows: `%LOCALAPPDATA%\codestep-studio` (fallback `%APPDATA%\codestep-studio`)
/// - Linux/other: `$XDG_DATA_HOME/codestep-studio` or `~/.local/share/codestep-studio`
pub fn studio_data_dir() -> PathBuf {
    #[cfg(target_os = "macos")]
    {
        if let Some(home) = std::env::var_os("HOME").filter(|v| !v.is_empty()) {
            return PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("codestep-studio");
        }
    }
    #[cfg(target_os = "windows")]
    {
        if let Some(local) = std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()) {
            return PathBuf::from(local).join("codestep-studio");
        }
        if let Some(roaming) = std::env::var_os("APPDATA").filter(|v| !v.is_empty()) {
            return PathBuf::from(roaming).join("codestep-studio");
        }
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        if let Some(xdg) = std::env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
            return PathBuf::from(xdg).join("codestep-studio");
        }
        if let Some(home) = std::env::var_os("HOME").filter(|v| !v.is_empty()) {
            return PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("codestep-studio");
        }
    }
    std::env::temp_dir().join("codestep-studio")
}

fn config_file_path_in(data_dir: &Path) -> PathBuf {
    data_dir.join("config.json")
}

fn atomic_write_string(path: &Path, content: &str) -> Result<(), String> {
    static COUNTER: AtomicU64 = AtomicU64::new(0);

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create {}: {e}", parent.display()))?;
    }
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp = path.with_extension(format!("json.{}.{}.tmp", std::process::id(), seq));
    let write_res = std::fs::File::create(&tmp).and_then(|mut f| {
        f.write_all(content.as_bytes())?;
        f.sync_all()
    });
    if let Err(e) = write_res {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("Failed to write {}: {e}", path.display()));
    }
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("Failed to finalize {}: {e}", path.display()));
    }
    Ok(())
}

fn load_saved_workspace_in(data_dir: &Path) -> Option<PathBuf> {
    let raw = std::fs::read_to_string(config_file_path_in(data_dir)).ok()?;
    let cfg: StudioConfig = serde_json::from_str(&raw).ok()?;
    cfg.workspace_root
}

fn save_workspace_path_in(data_dir: &Path, path: Option<&Path>) -> Result<(), String> {
    let cfg = StudioConfig {
        workspace_root: path.map(Path::to_path_buf),
    };
    let mut json = serde_json::to_string_pretty(&cfg)
        .map_err(|e| format!("Failed to serialize studio config: {e}"))?;
    json.push('\n');
    atomic_write_string(&config_file_path_in(data_dir), &json)
}

/// Loads the user's saved workspace path from `<studio_data_dir>/config.json`.
pub fn load_saved_workspace() -> Option<PathBuf> {
    load_saved_workspace_in(&studio_data_dir())
}

/// Persists (or clears) the user's chosen workspace path in `<studio_data_dir>/config.json`.
pub fn save_workspace_path(path: Option<&Path>) -> Result<(), String> {
    save_workspace_path_in(&studio_data_dir(), path)
}

fn dir_has_course_json(dir: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };
    entries
        .flatten()
        .any(|e| e.path().extension().and_then(|ext| ext.to_str()) == Some("json"))
}

fn looks_like_workspace_root(dir: &Path) -> bool {
    let courses = dir.join("courses");
    if !courses.is_dir() {
        return false;
    }
    dir_has_course_json(&courses) || dir.join("Cargo.toml").is_file()
}

fn seed_bundled_courses_if_empty(workspace_root: &Path) {
    let courses_dir = courses_dir_for(workspace_root);
    if std::fs::create_dir_all(&courses_dir).is_err() {
        return;
    }
    if dir_has_course_json(&courses_dir) {
        return;
    }
    for bundle in bundled_courses() {
        let course = AdminCourse::from_bundle(bundle, true);
        let _ = save_local_course(workspace_root, &course);
    }
}

fn resolve_workspace_root_with(
    override_path: Option<&Path>,
    env_workspace: Option<&Path>,
    saved_workspace: Option<&Path>,
    cwd: Option<&Path>,
    fallback_data_dir: &Path,
) -> PathBuf {
    if let Some(p) = override_path
        && p.is_dir()
    {
        return p.to_path_buf();
    }
    if let Some(p) = env_workspace
        && p.is_dir()
    {
        return p.to_path_buf();
    }
    if let Some(p) = saved_workspace
        && p.is_dir()
    {
        return p.to_path_buf();
    }
    if let Some(start) = cwd {
        for ancestor in start.ancestors() {
            if looks_like_workspace_root(ancestor) {
                return ancestor.to_path_buf();
            }
        }
    }
    seed_bundled_courses_if_empty(fallback_data_dir);
    fallback_data_dir.to_path_buf()
}

/// Resolves the active Studio workspace root without relying on compile-time paths:
/// 1. Explicit `override_path` (if provided and exists)
/// 2. `CODESTEP_WORKSPACE` environment variable (if set and exists)
/// 3. Saved workspace path from `<studio_data_dir>/config.json` (if it exists)
/// 4. Ancestor of current working directory containing `courses/*.json` (or `Cargo.toml` + `courses/`)
/// 5. Fallback to `<studio_data_dir>`, auto-seeding `<studio_data_dir>/courses/` from bundled courses if empty.
pub fn resolve_workspace_root(override_path: Option<&Path>) -> PathBuf {
    let env_ws = std::env::var_os("CODESTEP_WORKSPACE")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from);
    let saved_ws = load_saved_workspace();
    let cwd = std::env::current_dir().ok();
    let fallback = studio_data_dir();

    resolve_workspace_root_with(
        override_path,
        env_ws.as_deref(),
        saved_ws.as_deref(),
        cwd.as_deref(),
        &fallback,
    )
}

/// Returns `<workspace_root>/courses`.
pub fn courses_dir_for(workspace_root: &Path) -> PathBuf {
    workspace_root.join("courses")
}

/// Normalizes a course slug into a safe filename stem (`[A-Za-z0-9-_]`).
/// Returns an empty string if the slug is empty or contains no valid characters.
pub fn safe_course_slug(slug: &str) -> String {
    let trimmed = slug.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let safe: String = trimmed
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if safe.chars().all(|c| c == '_') {
        String::new()
    } else {
        safe
    }
}

/// Validates a course using `course-validate` (matching CI) plus note annotation validation
/// and syntax parser round-trip checks for every lesson. Returns all validation errors found.
pub fn validate_course_all(course: &AdminCourse) -> Vec<String> {
    let mut errors = match serde_json::to_string(course) {
        Ok(json) => match course_validate::validate_bundle_json(&json) {
            Ok(errs) => errs,
            Err(e) => vec![format!(
                "Course '{}' failed schema check: {e}",
                course.bundle.slug
            )],
        },
        Err(e) => vec![format!(
            "Course '{}' failed serialization: {e}",
            course.bundle.slug
        )],
    };

    for chapter in &course.bundle.chapters {
        for lesson in &chapter.lessons {
            let resolved = lesson.resolved_files();
            if let Err(err) = validate_lesson_file_set(&resolved) {
                errors.push(format!(
                    "Course '{}' C{}L{} ({}): {err}",
                    course.bundle.slug, chapter.number, lesson.number, lesson.id
                ));
            }
            for (path, content) in &resolved {
                if let Err(err) = validate_note_annotations(content) {
                    let msg = format!(
                        "Course '{}' C{}L{} ({}) file '{path}': {err}",
                        course.bundle.slug, chapter.number, lesson.number, lesson.id
                    );
                    if !errors.contains(&msg) {
                        errors.push(msg);
                    }
                }
                let parsed = parse_lesson_source(content);
                let expected_lines: Vec<String> = strip_source_annotations(content)
                    .lines()
                    .map(String::from)
                    .collect();
                let actual_lines: Vec<String> = parsed
                    .iter()
                    .map(|l| l.spans.iter().map(|s| s.text.as_str()).collect::<String>())
                    .collect();
                if actual_lines != expected_lines {
                    errors.push(format!(
                        "Course '{}' C{}L{} ({}) file '{path}': lesson source failed parser round-trip.",
                        course.bundle.slug, chapter.number, lesson.number, lesson.id
                    ));
                }
            }
        }
    }

    errors
}

/// Validates a course and returns the first error if any.
pub fn validate_course(course: &AdminCourse) -> Result<(), String> {
    match validate_course_all(course).into_iter().next() {
        Some(err) => Err(err),
        None => Ok(()),
    }
}

/// Loads all canonical `courses/*.json` files from `workspace_root`, sorted by title.
pub fn load_local_courses(workspace_root: &Path) -> Result<Vec<AdminCourse>, String> {
    let dir = courses_dir_for(workspace_root);
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let entries =
        std::fs::read_dir(&dir).map_err(|e| format!("Failed to read {}: {e}", dir.display()))?;
    let mut courses = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let raw = std::fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read {}: {e}", path.display()))?;
        let mut course: AdminCourse = serde_json::from_str(&raw)
            .map_err(|e| format!("Invalid course JSON in {}: {e}", path.display()))?;
        course.local_file_slug = path.file_stem().and_then(|s| s.to_str()).map(String::from);
        courses.push(course);
    }
    courses.sort_by(|a, b| a.bundle.title.cmp(&b.bundle.title));
    Ok(courses)
}

fn serialize_clean_course(course: &AdminCourse) -> Result<String, String> {
    let mut clean = course.clone();
    // Never leak internal remote UUIDs into local/Git course JSON files.
    clean.remote_id = None;
    let mut json = serde_json::to_string_pretty(&clean)
        .map_err(|e| format!("Failed to serialize course: {e}"))?;
    json.push('\n');
    Ok(json)
}

/// Atomically writes `<workspace_root>/courses/<slug>.json`, stripping `remote_id`.
/// If the course was previously saved under a different `local_file_slug`, removes the old file.
pub fn save_local_course(workspace_root: &Path, course: &AdminCourse) -> Result<PathBuf, String> {
    let safe_slug = safe_course_slug(&course.bundle.slug);
    if safe_slug.is_empty() {
        return Err(format!(
            "Course slug '{}' is empty or contains no valid characters.",
            course.bundle.slug
        ));
    }
    let dir = courses_dir_for(workspace_root);
    let json = serialize_clean_course(course)?;
    let path = dir.join(format!("{safe_slug}.json"));
    atomic_write_string(&path, &json)?;

    if let Some(old_slug) = &course.local_file_slug {
        let old_safe = safe_course_slug(old_slug);
        if !old_safe.is_empty() && old_safe != safe_slug {
            let old_path = dir.join(format!("{old_safe}.json"));
            if old_path.exists() {
                let _ = std::fs::remove_file(old_path);
            }
        }
    }

    Ok(path)
}

/// Deletes the local course JSON file from `<workspace_root>/courses/` if present.
pub fn delete_local_course(workspace_root: &Path, course: &AdminCourse) -> Result<(), String> {
    let dir = courses_dir_for(workspace_root);
    let primary_slug = course
        .local_file_slug
        .as_deref()
        .unwrap_or(&course.bundle.slug);
    let safe_primary = safe_course_slug(primary_slug);
    if !safe_primary.is_empty() {
        let path = dir.join(format!("{safe_primary}.json"));
        if path.exists() {
            std::fs::remove_file(&path)
                .map_err(|e| format!("Failed to delete {}: {e}", path.display()))?;
        }
    }
    let safe_bundle = safe_course_slug(&course.bundle.slug);
    if !safe_bundle.is_empty() && safe_bundle != safe_primary {
        let path = dir.join(format!("{safe_bundle}.json"));
        if path.exists() {
            std::fs::remove_file(&path)
                .map_err(|e| format!("Failed to delete {}: {e}", path.display()))?;
        }
    }
    Ok(())
}

/// Exports a course to `dest` (either a target `.json` file path or a destination directory),
/// stripping `remote_id` and writing atomically.
pub fn export_course_json(course: &AdminCourse, dest: &Path) -> Result<PathBuf, String> {
    let safe_slug = safe_course_slug(&course.bundle.slug);
    let filename = if safe_slug.is_empty() {
        "course.json".to_string()
    } else {
        format!("{safe_slug}.json")
    };
    let target_path = if dest.is_dir() || dest.extension().is_none() {
        dest.join(filename)
    } else {
        dest.to_path_buf()
    };
    let json = serialize_clean_course(course)?;
    atomic_write_string(&target_path, &json)?;
    Ok(target_path)
}

/// Fetches all published courses read-only via the public Supabase catalog, saves them into
/// `<workspace_root>/courses/*.json`, and reloads all local courses.
/// Returns `(all_local_courses, imported_count)`.
pub fn import_public_catalog_courses(
    workspace_root: &Path,
) -> Result<(Vec<AdminCourse>, usize), String> {
    let summaries = fetch_catalog()?;
    let mut imported = 0usize;
    for summary in summaries {
        let bundle = fetch_remote_course(&summary.slug)?;
        let course = AdminCourse::from_bundle(bundle, true);
        save_local_course(workspace_root, &course)?;
        imported += 1;
    }
    let courses = load_local_courses(workspace_root)?;
    Ok((courses, imported))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unique_temp_dir(tag: &str) -> PathBuf {
        static TEST_SEQ: AtomicU64 = AtomicU64::new(0);
        let seq = TEST_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "codestep-studio-{tag}-{}-{seq}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn safe_slug_normalizes_and_rejects_empty() {
        assert_eq!(safe_course_slug(""), "");
        assert_eq!(safe_course_slug("   "), "");
        assert_eq!(safe_course_slug("///"), "");
        assert_eq!(safe_course_slug("rust-the-book"), "rust-the-book");
        assert_eq!(safe_course_slug("../evil"), "___evil");
    }

    #[test]
    fn workspace_resolution_precedence_and_auto_seeding() {
        let root = unique_temp_dir("ws-resolve");
        let override_dir = root.join("override");
        let env_dir = root.join("env");
        let saved_dir = root.join("saved");
        let repo_dir = root.join("repo");
        let repo_nested = repo_dir.join("crates").join("sub");
        let fallback_dir = root.join("fallback");

        std::fs::create_dir_all(&override_dir).unwrap();
        std::fs::create_dir_all(&env_dir).unwrap();
        std::fs::create_dir_all(&saved_dir).unwrap();
        std::fs::create_dir_all(repo_dir.join("courses")).unwrap();
        std::fs::create_dir_all(&repo_nested).unwrap();
        std::fs::write(repo_dir.join("Cargo.toml"), "[workspace]\n").unwrap();

        // 1. override wins
        assert_eq!(
            resolve_workspace_root_with(
                Some(&override_dir),
                Some(&env_dir),
                Some(&saved_dir),
                Some(&repo_nested),
                &fallback_dir,
            ),
            override_dir
        );
        // 2. env wins when override missing
        assert_eq!(
            resolve_workspace_root_with(
                None,
                Some(&env_dir),
                Some(&saved_dir),
                Some(&repo_nested),
                &fallback_dir,
            ),
            env_dir
        );
        // 3. saved config wins when override & env missing
        assert_eq!(
            resolve_workspace_root_with(
                None,
                None,
                Some(&saved_dir),
                Some(&repo_nested),
                &fallback_dir,
            ),
            saved_dir
        );
        // 4. cwd ancestor walk finds repo_dir
        assert_eq!(
            resolve_workspace_root_with(None, None, None, Some(&repo_nested), &fallback_dir),
            repo_dir
        );
        // 5. fallback seeds bundled courses
        let isolated_cwd = root.join("nowhere");
        std::fs::create_dir_all(&isolated_cwd).unwrap();
        let resolved =
            resolve_workspace_root_with(None, None, None, Some(&isolated_cwd), &fallback_dir);
        assert_eq!(resolved, fallback_dir);
        let seeded = load_local_courses(&fallback_dir).unwrap();
        assert!(
            !seeded.is_empty(),
            "expected fallback to seed bundled courses"
        );

        // Also test config.json save/load round-trip.
        save_workspace_path_in(&fallback_dir, Some(&saved_dir)).unwrap();
        assert_eq!(load_saved_workspace_in(&fallback_dir), Some(saved_dir));
        save_workspace_path_in(&fallback_dir, None).unwrap();
        assert_eq!(load_saved_workspace_in(&fallback_dir), None);

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn atomic_save_rename_delete_and_remote_id_stripping() {
        let ws = unique_temp_dir("crud");
        let mut course = AdminCourse::new_draft("alpha-course".to_string());
        course.remote_id = Some("uuid-should-be-stripped".to_string());

        let saved_path = save_local_course(&ws, &course).unwrap();
        assert!(saved_path.exists());

        let loaded = load_local_courses(&ws).unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].remote_id, None, "remote_id must be stripped");
        assert_eq!(loaded[0].local_file_slug.as_deref(), Some("alpha-course"));

        // Rename slug and save: old file should be cleaned up.
        let mut renamed = loaded[0].clone();
        renamed.bundle.slug = "beta-course".to_string();
        let renamed_path = save_local_course(&ws, &renamed).unwrap();
        assert!(renamed_path.exists());
        assert!(!saved_path.exists(), "old slug file should be removed");

        // Export to file and to directory.
        let export_dir = ws.join("exports");
        let mut with_remote = renamed.clone();
        with_remote.remote_id = Some("uuid-2".to_string());
        let exported = export_course_json(&with_remote, &export_dir).unwrap();
        assert_eq!(exported, export_dir.join("beta-course.json"));
        let exported_course: AdminCourse =
            serde_json::from_str(&std::fs::read_to_string(&exported).unwrap()).unwrap();
        assert_eq!(exported_course.remote_id, None);

        // Delete local course.
        let mut to_delete = renamed;
        to_delete.local_file_slug = Some("beta-course".to_string());
        delete_local_course(&ws, &to_delete).unwrap();
        assert!(load_local_courses(&ws).unwrap().is_empty());

        let _ = std::fs::remove_dir_all(&ws);
    }

    #[test]
    fn validate_course_all_checks_schema_and_syntax_round_trip() {
        let mut course = AdminCourse::new_draft("../bad-slug".to_string());
        let errs = validate_course_all(&course);
        assert!(!errs.is_empty());

        course.bundle.slug = "good-slug".to_string();
        let lesson_src =
            "/// @static use std::io;\n/// @static   \nfn main() { /*@note[Entry | #22d3ee]: Program start*/println!(\"hi\");/*@endnote*/ }".to_string();
        course.bundle.chapters[0].lessons[0].source = lesson_src.clone();
        course.bundle.chapters[0].lessons[0]
            .files
            .insert("src/main.rs".to_string(), lesson_src);
        course.bundle.chapters[0].lessons[0].project_files = vec!["src/main.rs".to_string()];
        assert!(validate_course(&course).is_ok());

        // Duplicate lesson id should be caught by course-validate.
        let dup = course.bundle.chapters[0].lessons[0].clone();
        course.bundle.chapters[0].lessons.push(dup);
        let errs = validate_course_all(&course);
        assert!(
            errs.iter().any(|e| e.contains("duplicate lesson id")),
            "expected duplicate lesson id error, got: {errs:?}"
        );

        // Reserved extra_files path should be caught by course-validate.
        course
            .bundle
            .runner_config
            .extra_files
            .insert("build.rs".to_string(), "fn main() {}".to_string());
        let errs = validate_course_all(&course);
        assert!(
            errs.iter()
                .any(|e| e.contains("build.rs") && e.contains("not allowed")),
            "expected build.rs rejection error, got: {errs:?}"
        );
    }
}
