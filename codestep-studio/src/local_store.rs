use crate::supabase_admin::AdminCourse;
use codestep::courses::{fetch_catalog, fetch_remote_course};
use codestep::glossary::parse_episode_source_with_glossary;
use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Returns the canonical `<repo_root>/courses/` directory for Git-backed course JSON files.
pub fn courses_repo_dir() -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap_or_else(|| Path::new("."));
    root.join("courses")
}

/// Validates and normalizes a course slug into a safe filename stem (`[A-Za-z0-9-_]`).
pub fn safe_course_slug(slug: &str) -> Result<String, String> {
    let trimmed = slug.trim();
    if trimmed.is_empty() {
        return Err("Course slug cannot be empty.".to_string());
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
        return Err(format!("Course slug '{slug}' contains no valid characters."));
    }
    Ok(safe)
}

/// Validates a course's schema, slugs, non-empty seasons/episodes, and `/// @static` round-tripping.
pub fn validate_course(course: &AdminCourse) -> Result<(), String> {
    let safe = safe_course_slug(&course.bundle.slug)?;
    if safe != course.bundle.slug {
        return Err(format!(
            "Course slug '{}' may only contain ASCII letters, digits, '-' and '_'.",
            course.bundle.slug
        ));
    }
    if course.bundle.title.trim().is_empty() {
        return Err(format!(
            "Course '{}' must have a non-empty title.",
            course.bundle.slug
        ));
    }
    if course.bundle.seasons.is_empty() || course.bundle.total_episodes() == 0 {
        return Err(format!(
            "Course '{}' must contain at least one season with at least one episode.",
            course.bundle.slug
        ));
    }
    let mut seen_season_numbers = HashSet::new();
    for (s_idx, season) in course.bundle.seasons.iter().enumerate() {
        if season.number.trim().is_empty() {
            return Err(format!(
                "Course '{}': season {} has an empty number.",
                course.bundle.slug,
                s_idx + 1
            ));
        }
        if !seen_season_numbers.insert(season.number.as_str()) {
            return Err(format!(
                "Course '{}': duplicate season number '{}'.",
                course.bundle.slug, season.number
            ));
        }
        if season.episodes.is_empty() {
            return Err(format!(
                "Course '{}' S{}: season must contain at least one episode.",
                course.bundle.slug, season.number
            ));
        }
        let mut seen_ep_slugs = HashSet::new();
        for (e_idx, ep) in season.episodes.iter().enumerate() {
            if ep.id.trim().is_empty() {
                return Err(format!(
                    "Course '{}' S{}: episode {} has an empty slug.",
                    course.bundle.slug,
                    season.number,
                    e_idx + 1
                ));
            }
            if !seen_ep_slugs.insert(ep.id.as_str()) {
                return Err(format!(
                    "Course '{}' S{}: duplicate episode slug '{}'.",
                    course.bundle.slug, season.number, ep.id
                ));
            }
            // Verify glossary parser round-trips cleanly without losing characters.
            let parsed = parse_episode_source_with_glossary(&ep.source, &course.bundle.glossary);
            let expected_lines: Vec<String> = ep
                .source
                .lines()
                .map(|raw| {
                    let trimmed = raw.trim_start();
                    if let Some(rest) = trimmed.strip_prefix("/// @static") {
                        if rest.trim().is_empty() {
                            String::new()
                        } else {
                            rest.strip_prefix(' ').unwrap_or(rest).to_string()
                        }
                    } else {
                        raw.to_string()
                    }
                })
                .collect();
            let actual_lines: Vec<String> = parsed
                .iter()
                .map(|l| l.spans.iter().map(|s| s.text.as_str()).collect::<String>())
                .collect();
            if actual_lines != expected_lines {
                return Err(format!(
                    "Course '{}' S{}E{} ({}): episode source failed parser round-trip.",
                    course.bundle.slug, season.number, ep.number, ep.id
                ));
            }
        }
    }
    Ok(())
}

/// Loads all canonical `courses/*.json` files from the repo, sorted by title.
pub fn load_local_courses() -> Result<Vec<AdminCourse>, String> {
    let dir = courses_repo_dir();
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let entries = std::fs::read_dir(&dir)
        .map_err(|e| format!("Failed to read {}: {e}", dir.display()))?;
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
        course.local_file_slug = path
            .file_stem()
            .and_then(|s| s.to_str())
            .map(String::from);
        courses.push(course);
    }
    courses.sort_by(|a, b| a.bundle.title.cmp(&b.bundle.title));
    Ok(courses)
}

/// Atomically writes `courses/<slug>.json` in the repo directory.
/// If the course was previously saved under a different `local_file_slug`, removes the old file.
pub fn save_local_course(course: &AdminCourse) -> Result<PathBuf, String> {
    static COUNTER: AtomicU64 = AtomicU64::new(0);

    let safe_slug = safe_course_slug(&course.bundle.slug)?;
    let dir = courses_repo_dir();
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("Failed to create {}: {e}", dir.display()))?;

    let mut clean = course.clone();
    // Never leak internal remote UUIDs into Git-committed course JSON files.
    clean.remote_id = None;

    let mut json = serde_json::to_string_pretty(&clean)
        .map_err(|e| format!("Failed to serialize course: {e}"))?;
    json.push('\n');

    let path = dir.join(format!("{safe_slug}.json"));
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp = path.with_extension(format!("json.{}.{}.tmp", std::process::id(), seq));
    let write_res = std::fs::File::create(&tmp).and_then(|mut f| {
        f.write_all(json.as_bytes())?;
        f.sync_all()
    });
    if let Err(e) = write_res {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("Failed to write {}: {e}", path.display()));
    }
    if let Err(e) = std::fs::rename(&tmp, &path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("Failed to finalize {}: {e}", path.display()));
    }

    if let Some(old_slug) = &course.local_file_slug
        && let Ok(old_safe) = safe_course_slug(old_slug)
        && old_safe != safe_slug
    {
        let old_path = dir.join(format!("{old_safe}.json"));
        if old_path.exists() {
            let _ = std::fs::remove_file(old_path);
        }
    }

    Ok(path)
}

/// Deletes `courses/<slug>.json` from the local repo if present.
pub fn delete_local_course(slug: &str) -> Result<(), String> {
    let safe_slug = safe_course_slug(slug)?;
    let path = courses_repo_dir().join(format!("{safe_slug}.json"));
    if path.exists() {
        std::fs::remove_file(&path)
            .map_err(|e| format!("Failed to delete {}: {e}", path.display()))?;
    }
    Ok(())
}

/// Fetches all published courses read-only via the public Supabase anon key
/// (without touching the learner app's installed-course cache), writes them into `courses/*.json`,
/// and reloads all local courses so any local-only drafts remain visible.
pub fn import_public_catalog_courses() -> Result<Vec<AdminCourse>, String> {
    let summaries = fetch_catalog()?;
    for summary in summaries {
        let bundle = fetch_remote_course(&summary.slug)?;
        let course = AdminCourse::from_bundle(bundle, true);
        save_local_course(&course)?;
    }
    load_local_courses()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_slug_rejects_empty_and_punctuation_only() {
        assert!(safe_course_slug("").is_err());
        assert!(safe_course_slug("   ").is_err());
        assert!(safe_course_slug("///").is_err());
        assert_eq!(safe_course_slug("rust-the-book").unwrap(), "rust-the-book");
        assert_eq!(safe_course_slug("../evil").unwrap(), "___evil");
    }

    #[test]
    fn validate_course_catches_invalid_slug_and_duplicate_episodes() {
        let mut bad_slug = AdminCourse::new_draft("../evil".to_string());
        assert!(validate_course(&bad_slug).is_err());
        bad_slug.bundle.slug = "good-slug".to_string();
        assert!(validate_course(&bad_slug).is_ok());

        let dup = bad_slug.bundle.seasons[0].episodes[0].clone();
        bad_slug.bundle.seasons[0].episodes.push(dup);
        let err = validate_course(&bad_slug).unwrap_err();
        assert!(err.contains("duplicate episode slug"), "got: {err}");
    }

    #[test]
    fn validate_course_handles_static_blank_spacer_with_trailing_spaces() {
        let mut course = AdminCourse::new_draft("spacer-test".to_string());
        course.bundle.seasons[0].episodes[0].source =
            "/// @static use std::io;\n/// @static   \nfn main() {}".to_string();
        assert!(validate_course(&course).is_ok());
    }
}
