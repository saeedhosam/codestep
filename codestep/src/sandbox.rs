use crate::curriculum::{DEFAULT_GPUI_CARGO_TOML, RunnerConfig, RunnerKind};
use crate::storage::sandbox_root_dir;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const CARGO_TIMEOUT: Duration = Duration::from_secs(20);

pub struct SandboxCheckResult {
    pub ok: bool,
    pub output: String,
    pub error_lines: Vec<usize>,
}

fn sandbox_dir(course_slug: &str) -> Result<PathBuf, String> {
    let safe_slug: String = course_slug
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if safe_slug.is_empty() || safe_slug.chars().all(|c| c == '_') {
        return Err("Invalid empty course slug for sandbox.".to_string());
    }
    Ok(sandbox_root_dir()
        .map(|root| root.join(&safe_slug))
        .unwrap_or_else(|| std::env::temp_dir().join("codestep-sandbox").join(safe_slug)))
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

/// Validates that `rel_path` is a clean relative path strictly inside the sandbox root
/// and does not target any reserved Cargo/entry-point files.
fn sanitize_extra_file_path(rel_path: &str) -> Option<PathBuf> {
    let p = Path::new(rel_path);
    let mut normalized = PathBuf::new();
    let mut parts = Vec::new();
    for comp in p.components() {
        match comp {
            Component::Normal(seg) => {
                normalized.push(seg);
                parts.push(seg.to_string_lossy().to_string());
            }
            // Reject absolute paths, root/prefix, `..`, and `.` traversal tricks.
            _ => return None,
        }
    }
    if parts.is_empty() {
        return None;
    }
    let lower = parts.join("/").to_ascii_lowercase();
    if matches!(
        lower.as_str(),
        "cargo.toml" | "cargo.lock" | "build.rs" | "src/main.rs" | "src/lib.rs" | ".cargo"
    ) || lower.starts_with(".cargo/")
    {
        return None;
    }
    Some(normalized)
}

/// Ensures the sandbox project directory, `Cargo.toml`, and `extra_files` are up to date.
/// Returns `Ok(toml_changed)` so callers know whether an existing `Cargo.lock` may be stale.
fn ensure_sandbox_project(
    dir: &Path,
    cargo_toml: &str,
    extra_files: &std::collections::HashMap<String, String>,
) -> Result<bool, String> {
    let src_dir = dir.join("src");
    std::fs::create_dir_all(&src_dir).map_err(|e| format!("failed to create sandbox dir: {e}"))?;

    let toml_path = dir.join("Cargo.toml");
    let toml_changed = std::fs::read_to_string(&toml_path)
        .map(|existing| existing != cargo_toml)
        .unwrap_or(true);
    if toml_changed {
        std::fs::write(&toml_path, cargo_toml)
            .map_err(|e| format!("failed to write sandbox Cargo.toml: {e}"))?;
        let lock_path = dir.join("Cargo.lock");
        if lock_path.exists() {
            let _ = std::fs::remove_file(&lock_path);
        }
    }

    for (rel_path, content) in extra_files {
        let Some(safe_rel) = sanitize_extra_file_path(rel_path) else {
            continue;
        };
        let dst = dir.join(safe_rel);
        if let Some(parent) = dst.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let needs_write = std::fs::read_to_string(&dst)
            .map(|existing| existing != *content)
            .unwrap_or(true);
        if needs_write {
            let _ = std::fs::write(dst, content);
        }
    }

    Ok(toml_changed)
}

/// Parses 1-based line numbers from real `rustc` diagnostic locations (`--> src/main.rs:16:5`)
/// belonging strictly to the active target file (`src/main.rs` or `src/lib.rs`).
pub fn parse_rustc_error_lines(output: &str, target_rel: &str) -> Vec<usize> {
    let mut lines = Vec::new();
    for line in output.lines() {
        let trimmed = line.trim_start();
        let Some(loc) = trimmed.strip_prefix("--> ") else {
            continue;
        };
        let mut parts = loc.rsplitn(3, ':');
        let _col = parts.next();
        let Some(ln_str) = parts.next() else {
            continue;
        };
        let Some(file_part) = parts.next() else {
            continue;
        };
        let normalized_file = file_part.trim().replace('\\', "/");
        if normalized_file != target_rel && !normalized_file.ends_with(&format!("/{target_rel}")) {
            continue;
        }
        if let Ok(ln) = ln_str.trim().parse::<usize>()
            && !lines.contains(&ln)
        {
            lines.push(ln);
        }
    }
    lines
}

fn run_command_with_timeout(
    mut cmd: Command,
    timeout: Duration,
) -> Result<(bool, i32, bool, String, String), String> {
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("failed to spawn cargo: {e}"))?;
    #[cfg(unix)]
    let pid = child.id();

    let mut stdout_pipe = child.stdout.take();
    let mut stderr_pipe = child.stderr.take();

    let stdout_thread = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(ref mut pipe) = stdout_pipe {
            let _ = pipe.read_to_end(&mut buf);
        }
        String::from_utf8_lossy(&buf).into_owned()
    });
    let stderr_thread = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(ref mut pipe) = stderr_pipe {
            let _ = pipe.read_to_end(&mut buf);
        }
        String::from_utf8_lossy(&buf).into_owned()
    });

    let start = Instant::now();
    let mut timed_out = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) => {
                if start.elapsed() >= timeout {
                    timed_out = true;
                    #[cfg(unix)]
                    {
                        let _ = Command::new("kill")
                            .args(["-9", &format!("-{pid}")])
                            .status();
                    }
                    let _ = child.kill();
                    break child
                        .wait()
                        .map_err(|e| format!("failed waiting for killed cargo process: {e}"))?;
                }
                std::thread::sleep(Duration::from_millis(25));
            }
            Err(e) => return Err(format!("failed polling cargo process: {e}")),
        }
    };

    if timed_out {
        return Ok((false, -1, true, String::new(), String::new()));
    }

    let stdout = stdout_thread.join().unwrap_or_default();
    let stderr = stderr_thread.join().unwrap_or_default();
    let ok = status.success();
    let code = status.code().unwrap_or(-1);
    Ok((ok, code, false, stdout, stderr))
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

    let dir = match sandbox_dir(course_slug) {
        Ok(d) => d,
        Err(err) => {
            return SandboxCheckResult {
                ok: false,
                output: format!("error: {err}\n"),
                error_lines: Vec::new(),
            };
        }
    };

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

    let toml_changed =
        match ensure_sandbox_project(&dir, &cargo_toml, &runner_config.extra_files) {
            Ok(changed) => changed,
            Err(err) => {
                return SandboxCheckResult {
                    ok: false,
                    output: format!("error: {err}\n"),
                    error_lines: Vec::new(),
                };
            }
        };

    let main_path = dir.join("src/main.rs");
    let lib_path = dir.join("src/lib.rs");
    let (target_path, target_rel, other_path, target_flag, subcmd, cmd_label) =
        match (runner_kind, is_bin) {
            (RunnerKind::RustCli, true) => (
                &main_path,
                "src/main.rs",
                &lib_path,
                "--bin",
                "run",
                format!("cargo run --bin {bin_name}"),
            ),
            (_, true) => (
                &main_path,
                "src/main.rs",
                &lib_path,
                "--bin",
                "check",
                format!("cargo run --bin {bin_name}"),
            ),
            (_, false) => (
                &lib_path,
                "src/lib.rs",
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
    let has_lock = !toml_changed && dir.join("Cargo.lock").exists();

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

    match run_command_with_timeout(cmd, CARGO_TIMEOUT) {
        Ok((ok, code, timed_out, stdout, stderr)) => {
            let mut log = format!("$ {cmd_label}\n{stdout}{stderr}");
            if timed_out {
                log.push_str(&format!(
                    "error: command timed out after {}s (possible infinite loop)\n",
                    CARGO_TIMEOUT.as_secs()
                ));
            } else if ok {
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
                parse_rustc_error_lines(&stderr, target_rel)
            };
            SandboxCheckResult {
                ok,
                output: log,
                error_lines,
            }
        }
        Err(err) => SandboxCheckResult {
            ok: false,
            output: format!("$ {cmd_label}\n{err}\n"),
            error_lines: Vec::new(),
        },
    }
}
