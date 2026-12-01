use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Component, Path};
use std::process::Command;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CourseFile {
    #[serde(default)]
    pub published: bool,
    pub bundle: CourseBundle,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RunnerKind {
    #[default]
    RustGpui,
    RustCli,
    None,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct RunnerConfig {
    #[serde(default)]
    pub project_name: Option<String>,
    #[serde(default)]
    pub cargo_toml: Option<String>,
    #[serde(default)]
    pub extra_files: HashMap<String, String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct EpisodeData {
    pub id: String,
    pub number: String,
    pub title: String,
    pub active_file: String,
    #[serde(default)]
    pub project_files: Vec<String>,
    pub source: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SeasonData {
    pub number: String,
    pub title: String,
    pub episodes: Vec<EpisodeData>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CourseBundle {
    pub slug: String,
    pub title: String,
    #[serde(default)]
    pub runner_kind: RunnerKind,
    #[serde(default)]
    pub runner_config: RunnerConfig,
    pub seasons: Vec<SeasonData>,
}

impl CourseBundle {
    pub fn total_episodes(&self) -> usize {
        self.seasons.iter().map(|s| s.episodes.len()).sum()
    }
}

pub fn is_valid_slug(slug: &str) -> bool {
    let trimmed = slug.trim();
    !trimmed.is_empty()
        && trimmed == slug
        && !trimmed.starts_with('-')
        && trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        && !trimmed.chars().all(|c| c == '_')
}

/// Validates an `extra_files` path key.
/// `Cargo.toml` is allowed as a read-only display entry; all other paths must be clean
/// relative paths inside the sandbox without targeting reserved Cargo/entry-point files.
pub fn validate_extra_file_path(rel_path: &str) -> Result<(), String> {
    if rel_path == "Cargo.toml" {
        return Ok(());
    }
    let p = Path::new(rel_path);
    let mut parts = Vec::new();
    for comp in p.components() {
        match comp {
            Component::Normal(seg) => parts.push(seg.to_string_lossy().to_string()),
            _ => {
                return Err(format!(
                    "invalid extra_files path '{rel_path}': must be a clean relative path"
                ));
            }
        }
    }
    if parts.is_empty() {
        return Err("extra_files contains an empty path".to_string());
    }
    let lower = parts.join("/").to_ascii_lowercase();
    if matches!(
        lower.as_str(),
        "cargo.toml" | "cargo.lock" | "build.rs" | "src/main.rs" | "src/lib.rs" | ".cargo"
    ) || lower.starts_with(".cargo/")
    {
        return Err(format!(
            "extra_files path '{rel_path}' targets a reserved Cargo or entry-point file"
        ));
    }
    Ok(())
}

pub fn strip_static_prefix(source: &str) -> String {
    source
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
        .collect::<Vec<_>>()
        .join("\n")
}

/// Validates a `CourseBundle` and returns all validation errors found.
/// An empty `Vec` indicates a valid bundle.
pub fn validate_bundle_all(bundle: &CourseBundle) -> Vec<String> {
    let mut errors = Vec::new();

    if !is_valid_slug(&bundle.slug) {
        errors.push(format!(
            "Course slug '{}' must be non-empty ASCII [A-Za-z0-9-_].",
            bundle.slug
        ));
    }
    if bundle.title.trim().is_empty() {
        errors.push(format!(
            "Course '{}' must have a non-empty title.",
            bundle.slug
        ));
    }
    if bundle.seasons.is_empty() || bundle.total_episodes() == 0 {
        errors.push(format!(
            "Course '{}' must contain at least one season and episode.",
            bundle.slug
        ));
    }

    let mut extra_paths: Vec<&String> = bundle.runner_config.extra_files.keys().collect();
    extra_paths.sort();
    for rel_path in extra_paths {
        if let Err(e) = validate_extra_file_path(rel_path) {
            errors.push(format!("Course '{}': {e}", bundle.slug));
        }
    }

    let mut seen_season_numbers = HashSet::new();
    // Enforce course-wide unique episode IDs because progress.json keys typed_by_ep by ep.id.
    let mut seen_episode_ids = HashSet::new();

    for (s_idx, season) in bundle.seasons.iter().enumerate() {
        if season.number.trim().is_empty() {
            errors.push(format!(
                "Course '{}': season {} has an empty number.",
                bundle.slug,
                s_idx + 1
            ));
        }
        if season.title.trim().is_empty() {
            errors.push(format!(
                "Course '{}' S{}: season has an empty title.",
                bundle.slug, season.number
            ));
        }
        if !season.number.trim().is_empty() && !seen_season_numbers.insert(season.number.as_str()) {
            errors.push(format!(
                "Course '{}': duplicate season number '{}'.",
                bundle.slug, season.number
            ));
        }
        if season.episodes.is_empty() {
            errors.push(format!(
                "Course '{}' S{}: season must contain at least one episode.",
                bundle.slug, season.number
            ));
        }
        for (e_idx, ep) in season.episodes.iter().enumerate() {
            if ep.id.trim().is_empty() {
                errors.push(format!(
                    "Course '{}' S{}: episode {} has an empty id.",
                    bundle.slug,
                    season.number,
                    e_idx + 1
                ));
            } else if !seen_episode_ids.insert(ep.id.as_str()) {
                errors.push(format!(
                    "Course '{}': duplicate episode id '{}' (must be unique across the entire course).",
                    bundle.slug, ep.id
                ));
            }
            if ep.title.trim().is_empty() {
                errors.push(format!(
                    "Course '{}' S{}E{} ({}): empty episode title.",
                    bundle.slug, season.number, ep.number, ep.id
                ));
            }
            if ep.active_file.trim().is_empty() {
                errors.push(format!(
                    "Course '{}' S{}E{} ({}): empty active_file.",
                    bundle.slug, season.number, ep.number, ep.id
                ));
            } else if !ep.project_files.is_empty() && !ep.project_files.contains(&ep.active_file) {
                errors.push(format!(
                    "Course '{}' S{}E{} ({}): active_file '{}' is missing from project_files.",
                    bundle.slug, season.number, ep.number, ep.id, ep.active_file
                ));
            }
            if ep.source.trim().is_empty() {
                errors.push(format!(
                    "Course '{}' S{}E{} ({}): empty episode source.",
                    bundle.slug, season.number, ep.number, ep.id
                ));
            }
        }
    }

    errors
}

/// Validates a `CourseBundle`, returning the first validation error if any.
pub fn validate_bundle(bundle: &CourseBundle) -> Result<(), String> {
    match validate_bundle_all(bundle).into_iter().next() {
        Some(err) => Err(err),
        None => Ok(()),
    }
}

/// Validates a `CourseFile` wrapper and returns all validation errors found.
pub fn validate_course_file(file: &CourseFile) -> Vec<String> {
    validate_bundle_all(&file.bundle)
}

/// Parses a JSON string as either a `CourseFile` or bare `CourseBundle` and returns
/// all validation errors. Returns `Err` only if the JSON cannot be deserialized.
pub fn validate_bundle_json(json: &str) -> Result<Vec<String>, String> {
    let bundle = match serde_json::from_str::<CourseFile>(json) {
        Ok(cf) => cf.bundle,
        Err(_) => {
            serde_json::from_str::<CourseBundle>(json).map_err(|e| format!("invalid JSON: {e}"))?
        }
    };
    Ok(validate_bundle_all(&bundle))
}

pub fn check_cli_episodes(bundle: &CourseBundle) -> Result<usize, String> {
    validate_bundle(bundle)?;
    if bundle.runner_kind != RunnerKind::RustCli {
        return Ok(0);
    }
    let tmp_dir = std::env::temp_dir().join(format!(
        "codestep-validate-{}-{}",
        bundle.slug,
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&tmp_dir);
    std::fs::create_dir_all(tmp_dir.join("src"))
        .map_err(|e| format!("failed to create temp sandbox: {e}"))?;

    let project_name = bundle
        .runner_config
        .project_name
        .as_deref()
        .unwrap_or(&bundle.slug);
    let cargo_toml = bundle.runner_config.cargo_toml.clone().unwrap_or_else(|| {
        format!("[package]\nname = \"{project_name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n")
    });
    std::fs::write(tmp_dir.join("Cargo.toml"), cargo_toml)
        .map_err(|e| format!("failed to write temp Cargo.toml: {e}"))?;

    for (rel, content) in &bundle.runner_config.extra_files {
        if rel == "Cargo.toml" {
            continue;
        }
        let dst = tmp_dir.join(rel);
        if let Some(parent) = dst.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create extra_file dir: {e}"))?;
        }
        std::fs::write(&dst, content)
            .map_err(|e| format!("failed to write extra_file {rel}: {e}"))?;
    }

    let mut checked = 0usize;
    let target_dir = tmp_dir.join("target");
    for season in &bundle.seasons {
        for ep in &season.episodes {
            let src = strip_static_prefix(&ep.source);
            let is_bin = ep.active_file.ends_with("main.rs") || src.contains("fn main(");
            let (target_file, other_file, flag) = if is_bin {
                (
                    tmp_dir.join("src/main.rs"),
                    tmp_dir.join("src/lib.rs"),
                    "--bins",
                )
            } else {
                (
                    tmp_dir.join("src/lib.rs"),
                    tmp_dir.join("src/main.rs"),
                    "--lib",
                )
            };
            let _ = std::fs::remove_file(&other_file);
            std::fs::write(&target_file, &src)
                .map_err(|e| format!("failed to write episode {}: {e}", ep.id))?;

            let out = Command::new("cargo")
                .args(["check", "--manifest-path"])
                .arg(tmp_dir.join("Cargo.toml"))
                .arg("--target-dir")
                .arg(&target_dir)
                .arg(flag)
                .output()
                .map_err(|e| format!("failed to run cargo check for {}: {e}", ep.id))?;
            if !out.status.success() {
                let stderr = String::from_utf8_lossy(&out.stderr);
                let _ = std::fs::remove_dir_all(&tmp_dir);
                return Err(format!(
                    "Course '{}' S{}E{} ({}) failed `cargo check`:\n{stderr}",
                    bundle.slug, season.number, ep.number, ep.id
                ));
            }
            checked += 1;
        }
    }

    let _ = std::fs::remove_dir_all(&tmp_dir);
    Ok(checked)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_bundle() -> CourseBundle {
        CourseBundle {
            slug: "sample-course".to_string(),
            title: "Sample".to_string(),
            runner_kind: RunnerKind::RustCli,
            runner_config: RunnerConfig::default(),
            seasons: vec![
                SeasonData {
                    number: "01".to_string(),
                    title: "Season 1".to_string(),
                    episodes: vec![EpisodeData {
                        id: "s1e01".to_string(),
                        number: "01".to_string(),
                        title: "Hello".to_string(),
                        active_file: "src/main.rs".to_string(),
                        project_files: vec!["Cargo.toml".to_string(), "src/main.rs".to_string()],
                        source: "fn main() {}".to_string(),
                    }],
                },
                SeasonData {
                    number: "02".to_string(),
                    title: "Season 2".to_string(),
                    episodes: vec![EpisodeData {
                        id: "s2e01".to_string(),
                        number: "01".to_string(),
                        title: "World".to_string(),
                        active_file: "src/main.rs".to_string(),
                        project_files: vec!["Cargo.toml".to_string(), "src/main.rs".to_string()],
                        source: "fn main() {}".to_string(),
                    }],
                },
            ],
        }
    }

    #[test]
    fn valid_bundle_passes_with_zero_errors() {
        let b = sample_bundle();
        assert!(validate_bundle(&b).is_ok());
        assert!(validate_bundle_all(&b).is_empty());

        let cf = CourseFile {
            published: true,
            bundle: b.clone(),
        };
        assert!(validate_course_file(&cf).is_empty());

        let bundle_json = serde_json::to_string(&b).unwrap();
        assert!(validate_bundle_json(&bundle_json).unwrap().is_empty());

        let file_json = serde_json::to_string(&cf).unwrap();
        assert!(validate_bundle_json(&file_json).unwrap().is_empty());
    }

    #[test]
    fn validates_slugs() {
        assert!(is_valid_slug("helio-os"));
        assert!(is_valid_slug("rust_cli_101"));
        assert!(is_valid_slug("Course01"));

        assert!(!is_valid_slug(""));
        assert!(!is_valid_slug("   "));
        assert!(!is_valid_slug(" leading-space"));
        assert!(!is_valid_slug("trailing-space "));
        assert!(!is_valid_slug("has space"));
        assert!(!is_valid_slug("has/slash"));
        assert!(!is_valid_slug("___"));
        assert!(!is_valid_slug("-demo"));
        assert!(!is_valid_slug("café"));
    }

    #[test]
    fn validates_extra_file_paths() {
        assert!(validate_extra_file_path("Cargo.toml").is_ok());
        assert!(validate_extra_file_path("src/theme.rs").is_ok());
        assert!(validate_extra_file_path("src/models/user.rs").is_ok());

        assert!(validate_extra_file_path("").is_err());
        assert!(validate_extra_file_path("../escape.rs").is_err());
        assert!(validate_extra_file_path("src/../../escape.rs").is_err());
        assert!(validate_extra_file_path("/etc/passwd").is_err());
        assert!(validate_extra_file_path("build.rs").is_err());
        assert!(validate_extra_file_path("BUILD.RS").is_err());
        assert!(validate_extra_file_path("src/main.rs").is_err());
        assert!(validate_extra_file_path("src/lib.rs").is_err());
        assert!(validate_extra_file_path("Cargo.lock").is_err());
        assert!(validate_extra_file_path(".cargo/config.toml").is_err());
        assert!(validate_extra_file_path(".cargo").is_err());
    }

    #[test]
    fn strips_static_prefix_lines() {
        let input = "\
/// @static use std::io;
/// @static
/// @staticuse std::fmt;
    /// @static let x = 1;
fn main() {
    println!(\"hi\");
}";
        let expected = "\
use std::io;

use std::fmt;
let x = 1;
fn main() {
    println!(\"hi\");
}";
        assert_eq!(strip_static_prefix(input), expected);
    }

    #[test]
    fn rejects_duplicate_season_numbers() {
        let mut b = sample_bundle();
        b.seasons[1].number = "01".to_string();
        let err = validate_bundle(&b).unwrap_err();
        assert!(err.contains("duplicate season number"), "got: {err}");
    }

    #[test]
    fn rejects_duplicate_episode_ids_across_seasons() {
        let mut b = sample_bundle();
        b.seasons[1].episodes[0].id = "s1e01".to_string();
        let err = validate_bundle(&b).unwrap_err();
        assert!(err.contains("duplicate episode id"), "got: {err}");
    }

    #[test]
    fn rejects_active_file_not_in_project_files() {
        let mut b = sample_bundle();
        b.seasons[0].episodes[0].active_file = "src/missing.rs".to_string();
        let err = validate_bundle(&b).unwrap_err();
        assert!(err.contains("missing from project_files"), "got: {err}");
    }

    #[test]
    fn rejects_unsafe_extra_files_paths_in_bundle() {
        let mut b = sample_bundle();
        b.runner_config
            .extra_files
            .insert("../escape.rs".to_string(), String::new());
        assert!(validate_bundle(&b).is_err());

        b.runner_config.extra_files.clear();
        b.runner_config
            .extra_files
            .insert("build.rs".to_string(), String::new());
        assert!(validate_bundle(&b).is_err());

        b.runner_config.extra_files.clear();
        b.runner_config
            .extra_files
            .insert(".cargo/config.toml".to_string(), String::new());
        assert!(validate_bundle(&b).is_err());

        b.runner_config.extra_files.clear();
        b.runner_config
            .extra_files
            .insert("Cargo.toml".to_string(), String::new());
        b.runner_config
            .extra_files
            .insert("src/theme.rs".to_string(), String::new());
        assert!(validate_bundle(&b).is_ok());
    }

    #[test]
    fn validate_bundle_json_rejects_malformed_json() {
        assert!(validate_bundle_json("{not json").is_err());
    }
}
