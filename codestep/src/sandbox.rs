use crate::curriculum::{DEFAULT_GPUI_CARGO_TOML, RunnerConfig, RunnerKind};
use crate::storage::sandbox_root_dir;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct SandboxCheckResult {
    pub ok: bool,
    pub output: String,
    pub error_lines: Vec<usize>,
}

fn sandbox_dir(course_slug: &str) -> PathBuf {
    let safe_slug: String = course_slug
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    sandbox_root_dir()
        .map(|root| root.join(&safe_slug))
        .unwrap_or_else(|| std::env::temp_dir().join("codestep-sandbox").join(safe_slug))
}

fn default_rust_cli_cargo_toml(project_name: &str) -> String {
    format!(
        r#"[package]
name = "{project_name}"
version = "0.1.0"
edition = "2024"
"#
    )
}

fn ensure_sandbox_project(
    dir: &Path,
    cargo_toml: &str,
    extra_files: &std::collections::HashMap<String, String>,
) -> Result<(), String> {
    let src_dir = dir.join("src");
    std::fs::create_dir_all(&src_dir).map_err(|e| format!("failed to create sandbox dir: {e}"))?;

    let toml_path = dir.join("Cargo.toml");
    let needs_toml = std::fs::read_to_string(&toml_path)
        .map(|existing| existing != cargo_toml)
        .unwrap_or(true);
    if needs_toml {
        std::fs::write(&toml_path, cargo_toml)
            .map_err(|e| format!("failed to write sandbox Cargo.toml: {e}"))?;
    }

    for (rel_path, content) in extra_files {
        if rel_path == "Cargo.toml" || rel_path == "src/main.rs" || rel_path == "src/lib.rs" {
            continue;
        }
        let dst = dir.join(rel_path);
        if let Some(parent) = dst.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if !dst.exists() {
            let _ = std::fs::write(dst, content);
        }
    }

    Ok(())
}

/// Parses 1-based line numbers from real `rustc` diagnostic locations (`--> src/main.rs:16:5`).
pub fn parse_rustc_error_lines(output: &str) -> Vec<usize> {
    let mut lines = Vec::new();
    for line in output.lines() {
        if let Some((_, loc)) = line.rsplit_once("--> ") {
            let mut parts = loc.rsplitn(3, ':');
            let _col = parts.next();
            if let Some(ln_str) = parts.next()
                && let Ok(ln) = ln_str.trim().parse::<usize>()
                && !lines.contains(&ln)
            {
                lines.push(ln);
            }
        }
    }
    lines
}

/// Runs the course's configured compiler/runner in an isolated user-data sandbox directory.
pub fn run_course_check(
    course_slug: &str,
    runner_kind: RunnerKind,
    runner_config: &RunnerConfig,
    source: &str,
    is_bin: bool,
    ep_title: &str,
) -> SandboxCheckResult {
    if runner_kind == RunnerKind::None {
        return SandboxCheckResult {
            ok: true,
            output: format!("✓ Verified episode \"{ep_title}\" (no external compiler required).\n"),
            error_lines: Vec::new(),
        };
    }

    let dir = sandbox_dir(course_slug);
    let project_name = runner_config
        .project_name
        .as_deref()
        .unwrap_or(course_slug);
    let bin_name = runner_config.bin_name.as_deref().unwrap_or(project_name);

    let cargo_toml = match &runner_config.cargo_toml {
        Some(custom) => custom.clone(),
        None if runner_kind == RunnerKind::RustGpui => DEFAULT_GPUI_CARGO_TOML.to_string(),
        None => default_rust_cli_cargo_toml(project_name),
    };

    if let Err(err) = ensure_sandbox_project(&dir, &cargo_toml, &runner_config.extra_files) {
        return SandboxCheckResult {
            ok: false,
            output: format!("error: {err}\n"),
            error_lines: Vec::new(),
        };
    }

    let main_path = dir.join("src/main.rs");
    let lib_path = dir.join("src/lib.rs");
    let (target_path, other_path, target_flag, subcmd, cmd_label) = match (runner_kind, is_bin) {
        (RunnerKind::RustCli, true) => (
            &main_path,
            &lib_path,
            "--bin",
            "run",
            format!("cargo run --bin {bin_name}"),
        ),
        (_, true) => (
            &main_path,
            &lib_path,
            "--bin",
            "check",
            format!("cargo run --bin {bin_name}"),
        ),
        (_, false) => (
            &lib_path,
            &main_path,
            "--lib",
            "check",
            "cargo check --lib".to_string(),
        ),
    };

    if other_path.exists() {
        let _ = std::fs::remove_file(other_path);
    }
    if let Err(err) = std::fs::write(target_path, source) {
        return SandboxCheckResult {
            ok: false,
            output: format!("error: failed to write learner source: {err}\n"),
            error_lines: Vec::new(),
        };
    }

    let manifest = dir.join("Cargo.toml");
    let target_dir = dir.join("target");
    let has_lock = dir.join("Cargo.lock").exists();

    let mut cmd = Command::new("cargo");
    cmd.arg(subcmd)
        .arg("--manifest-path")
        .arg(&manifest)
        .arg("--target-dir")
        .arg(&target_dir);
    if has_lock {
        cmd.arg("--offline");
    }
    if is_bin {
        cmd.arg(target_flag).arg(bin_name);
    } else {
        cmd.arg(target_flag);
    }

    match cmd.output() {
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let stderr = String::from_utf8_lossy(&out.stderr);
            let ok = out.status.success();
            let code = out.status.code().unwrap_or(-1);
            let mut log = format!("$ {cmd_label}\n{stdout}{stderr}");
            if ok {
                if runner_kind == RunnerKind::RustGpui {
                    log.push_str(&format!(
                        "     Running `target/debug/{bin_name}` ({ep_title})\n"
                    ));
                }
            } else {
                log.push_str(&format!("cargo exited with code {code}\n"));
            }
            let error_lines = if ok {
                Vec::new()
            } else {
                parse_rustc_error_lines(&stderr)
            };
            SandboxCheckResult {
                ok,
                output: log,
                error_lines,
            }
        }
        Err(err) => SandboxCheckResult {
            ok: false,
            output: format!("$ {cmd_label}\nfailed to spawn cargo: {err}\n"),
            error_lines: Vec::new(),
        },
    }
}
