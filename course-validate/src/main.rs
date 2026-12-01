use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};
use std::process::Command;

#[derive(Debug, Deserialize)]
struct CourseFile {
    #[serde(default)]
    #[allow(dead_code)]
    published: bool,
    bundle: CourseBundle,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum RunnerKind {
    #[default]
    RustGpui,
    RustCli,
    None,
}

#[derive(Debug, Default, Deserialize)]
struct RunnerConfig {
    #[serde(default)]
    project_name: Option<String>,
    #[serde(default)]
    cargo_toml: Option<String>,
    #[serde(default)]
    extra_files: HashMap<String, String>,
}

#[derive(Debug, Deserialize)]
struct EpisodeData {
    id: String,
    number: String,
    title: String,
    active_file: String,
    #[serde(default)]
    project_files: Vec<String>,
    source: String,
}

#[derive(Debug, Deserialize)]
struct SeasonData {
    number: String,
    title: String,
    episodes: Vec<EpisodeData>,
}

#[derive(Debug, Deserialize)]
struct CourseBundle {
    slug: String,
    title: String,
    #[serde(default)]
    runner_kind: RunnerKind,
    #[serde(default)]
    runner_config: RunnerConfig,
    seasons: Vec<SeasonData>,
}

impl CourseBundle {
    fn total_episodes(&self) -> usize {
        self.seasons.iter().map(|s| s.episodes.len()).sum()
    }
}

fn print_help() {
    println!(
        "course-validate — zero-GPUI validator for CodeStep course JSON files

USAGE:
    course-validate [--check-cli] <course.json>...
    course-validate [--check-cli]               (validates all courses/*.json)

FLAGS:
    --check-cli    Compile every rust_cli episode with `cargo check` in a temp sandbox
    -h, --help     Print this help message"
    );
}

fn is_valid_slug(slug: &str) -> bool {
    let trimmed = slug.trim();
    !trimmed.is_empty()
        && trimmed == slug
        && trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        && !trimmed.chars().all(|c| c == '_')
}

/// Validates an `extra_files` path key.
/// `Cargo.toml` is allowed as a read-only display entry; all other paths must be clean
/// relative paths inside the sandbox without targeting reserved Cargo/entry-point files.
fn validate_extra_file_path(rel_path: &str) -> Result<(), String> {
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

fn strip_static_prefix(source: &str) -> String {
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

fn validate_bundle(bundle: &CourseBundle) -> Result<(), String> {
    if !is_valid_slug(&bundle.slug) {
        return Err(format!(
            "Course slug '{}' must be non-empty ASCII [A-Za-z0-9-_].",
            bundle.slug
        ));
    }
    if bundle.title.trim().is_empty() {
        return Err(format!(
            "Course '{}' must have a non-empty title.",
            bundle.slug
        ));
    }
    if bundle.seasons.is_empty() || bundle.total_episodes() == 0 {
        return Err(format!(
            "Course '{}' must contain at least one season and episode.",
            bundle.slug
        ));
    }

    for rel_path in bundle.runner_config.extra_files.keys() {
        validate_extra_file_path(rel_path).map_err(|e| format!("Course '{}': {e}", bundle.slug))?;
    }

    let mut seen_season_numbers = HashSet::new();
    // Enforce course-wide unique episode IDs because progress.json keys typed_by_ep by ep.id.
    let mut seen_episode_ids = HashSet::new();

    for (s_idx, season) in bundle.seasons.iter().enumerate() {
        if season.number.trim().is_empty() {
            return Err(format!(
                "Course '{}': season {} has an empty number.",
                bundle.slug,
                s_idx + 1
            ));
        }
        if season.title.trim().is_empty() {
            return Err(format!(
                "Course '{}' S{}: season has an empty title.",
                bundle.slug, season.number
            ));
        }
        if !seen_season_numbers.insert(season.number.as_str()) {
            return Err(format!(
                "Course '{}': duplicate season number '{}'.",
                bundle.slug, season.number
            ));
        }
        if season.episodes.is_empty() {
            return Err(format!(
                "Course '{}' S{}: season must contain at least one episode.",
                bundle.slug, season.number
            ));
        }
        for (e_idx, ep) in season.episodes.iter().enumerate() {
            if ep.id.trim().is_empty() {
                return Err(format!(
                    "Course '{}' S{}: episode {} has an empty id.",
                    bundle.slug,
                    season.number,
                    e_idx + 1
                ));
            }
            if !seen_episode_ids.insert(ep.id.as_str()) {
                return Err(format!(
                    "Course '{}': duplicate episode id '{}' (must be unique across the entire course).",
                    bundle.slug, ep.id
                ));
            }
            if ep.title.trim().is_empty() {
                return Err(format!(
                    "Course '{}' S{}E{} ({}): empty episode title.",
                    bundle.slug, season.number, ep.number, ep.id
                ));
            }
            if ep.active_file.trim().is_empty() {
                return Err(format!(
                    "Course '{}' S{}E{} ({}): empty active_file.",
                    bundle.slug, season.number, ep.number, ep.id
                ));
            }
            if !ep.project_files.is_empty() && !ep.project_files.contains(&ep.active_file) {
                return Err(format!(
                    "Course '{}' S{}E{} ({}): active_file '{}' is missing from project_files.",
                    bundle.slug, season.number, ep.number, ep.id, ep.active_file
                ));
            }
            if ep.source.trim().is_empty() {
                return Err(format!(
                    "Course '{}' S{}E{} ({}): empty episode source.",
                    bundle.slug, season.number, ep.number, ep.id
                ));
            }
        }
    }
    Ok(())
}

fn check_cli_episodes(bundle: &CourseBundle) -> Result<usize, String> {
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

fn default_course_files() -> Result<Vec<PathBuf>, String> {
    let dir = Path::new("courses");
    let entries =
        std::fs::read_dir(dir).map_err(|e| format!("Failed to read courses/ directory: {e}"))?;
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("json"))
        .collect();
    files.sort();
    Ok(files)
}

fn main() {
    let mut check_cli = false;
    let mut paths = Vec::new();
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "-h" | "--help" => {
                print_help();
                return;
            }
            "--check-cli" => check_cli = true,
            other if other.starts_with('-') => {
                eprintln!("Unknown flag: {other}\nRun `course-validate --help` for usage.");
                std::process::exit(2);
            }
            path => paths.push(PathBuf::from(path)),
        }
    }

    if paths.is_empty() {
        match default_course_files() {
            Ok(found) if !found.is_empty() => paths = found,
            Ok(_) => {
                eprintln!("No course JSON files found in courses/.");
                std::process::exit(1);
            }
            Err(err) => {
                eprintln!("{err}");
                std::process::exit(1);
            }
        }
    }

    let mut failed = false;
    for path in &paths {
        let raw = match std::fs::read_to_string(path) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("FAIL {}: {e}", path.display());
                failed = true;
                continue;
            }
        };
        let bundle = match serde_json::from_str::<CourseFile>(&raw) {
            Ok(cf) => cf.bundle,
            Err(_) => match serde_json::from_str::<CourseBundle>(&raw) {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("FAIL {}: invalid JSON: {e}", path.display());
                    failed = true;
                    continue;
                }
            },
        };
        if let Err(err) = validate_bundle(&bundle) {
            eprintln!("FAIL {}: {err}", path.display());
            failed = true;
            continue;
        }
        if check_cli {
            match check_cli_episodes(&bundle) {
                Ok(n) if n > 0 => {
                    println!(
                        "OK   {} ({} seasons, {} episodes, {} CLI episodes compiled)",
                        path.display(),
                        bundle.seasons.len(),
                        bundle.total_episodes(),
                        n
                    );
                }
                Ok(_) => {
                    println!(
                        "OK   {} ({} seasons, {} episodes)",
                        path.display(),
                        bundle.seasons.len(),
                        bundle.total_episodes()
                    );
                }
                Err(err) => {
                    eprintln!("FAIL {}: {err}", path.display());
                    failed = true;
                }
            }
        } else {
            println!(
                "OK   {} ({} seasons, {} episodes)",
                path.display(),
                bundle.seasons.len(),
                bundle.total_episodes()
            );
        }
    }

    if failed {
        std::process::exit(1);
    }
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
    fn rejects_unsafe_extra_files_paths() {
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
            .insert("Cargo.toml".to_string(), String::new());
        b.runner_config
            .extra_files
            .insert("src/theme.rs".to_string(), String::new());
        assert!(validate_bundle(&b).is_ok());
    }
}
