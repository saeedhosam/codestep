use crate::curriculum::{DEFAULT_GPUI_CARGO_TOML, RunnerConfig, RunnerKind};
use crate::storage::sandbox_root_dir;
use std::fmt;
use std::io::{ErrorKind, Read};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const CARGO_COLD_BUILD_TIMEOUT: Duration = Duration::from_secs(180);
const CARGO_RUN_TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SandboxError {
    InvalidSlug,
    CargoNotFound,
    Io(String),
    SpawnFailed(String),
    PollFailed(String),
}

impl fmt::Display for SandboxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSlug => write!(f, "Invalid empty course slug for sandbox."),
            Self::CargoNotFound => write!(
                f,
                "Rust's `cargo` was not found on your PATH.\nInstall Rust from https://rustup.rs and restart CodeStep."
            ),
            Self::Io(msg) | Self::SpawnFailed(msg) | Self::PollFailed(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for SandboxError {}

pub struct SandboxCheckResult {
    pub ok: bool,
    pub cancelled: bool,
    pub output: String,
    pub error_lines: Vec<usize>,
}

fn sandbox_dir(course_slug: &str) -> Result<PathBuf, SandboxError> {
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
        return Err(SandboxError::InvalidSlug);
    }
    Ok(sandbox_root_dir()
        .map(|root| root.join(&safe_slug))
        .unwrap_or_else(|| {
            std::env::temp_dir()
                .join("codestep-sandbox")
                .join(safe_slug)
        }))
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
) -> Result<bool, SandboxError> {
    let src_dir = dir.join("src");
    std::fs::create_dir_all(&src_dir)
        .map_err(|e| SandboxError::Io(format!("failed to create sandbox dir: {e}")))?;

    let toml_path = dir.join("Cargo.toml");
    let toml_changed = std::fs::read_to_string(&toml_path)
        .map(|existing| existing != cargo_toml)
        .unwrap_or(true);
    if toml_changed {
        std::fs::write(&toml_path, cargo_toml)
            .map_err(|e| SandboxError::Io(format!("failed to write sandbox Cargo.toml: {e}")))?;
        let lock_path = dir.join("Cargo.lock");
        if lock_path.exists() {
            let _ = std::fs::remove_file(&lock_path);
        }
    }

    for (rel_path, content) in extra_files {
        let Some(safe_rel) = sanitize_extra_file_path(rel_path) else {
            continue;
        };
        let dst = dir.join(&safe_rel);
        if let Some(parent) = dst.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                SandboxError::Io(format!(
                    "failed to create sandbox dir for {}: {e}",
                    safe_rel.display()
                ))
            })?;
        }
        let needs_write = std::fs::read_to_string(&dst)
            .map(|existing| existing != *content)
            .unwrap_or(true);
        if needs_write {
            std::fs::write(&dst, content).map_err(|e| {
                SandboxError::Io(format!(
                    "failed to write sandbox file {}: {e}",
                    safe_rel.display()
                ))
            })?;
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

#[derive(Debug, PartialEq, Eq)]
enum RunTermination {
    Exited { ok: bool, code: i32 },
    TimedOut,
    Cancelled,
}

fn kill_child_process_tree(child: &mut std::process::Child) {
    #[cfg(unix)]
    {
        let pid = child.id();
        let _ = Command::new("kill")
            .args(["-9", "--", &format!("-{pid}")])
            .status();
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let pid = child.id();
        let _ = Command::new("taskkill")
            .args(["/F", "/T", "/PID", &pid.to_string()])
            .creation_flags(CREATE_NO_WINDOW)
            .status();
    }
    let _ = child.kill();
}

fn run_command_with_timeout(
    mut cmd: Command,
    timeout: Duration,
    cancel: &AtomicBool,
) -> Result<(RunTermination, String, String), SandboxError> {
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = cmd.spawn().map_err(|e| {
        if e.kind() == ErrorKind::NotFound {
            SandboxError::CargoNotFound
        } else {
            SandboxError::SpawnFailed(format!("failed to spawn cargo: {e}"))
        }
    })?;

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
    let termination = loop {
        match child.try_wait() {
            Ok(Some(st)) => {
                break RunTermination::Exited {
                    ok: st.success(),
                    code: st.code().unwrap_or(-1),
                };
            }
            Ok(None) => {
                if cancel.load(Ordering::Relaxed) {
                    kill_child_process_tree(&mut child);
                    let _ = child.wait();
                    break RunTermination::Cancelled;
                }
                if start.elapsed() >= timeout {
                    kill_child_process_tree(&mut child);
                    let _ = child.wait();
                    break RunTermination::TimedOut;
                }
                std::thread::sleep(Duration::from_millis(25));
            }
            Err(e) => {
                kill_child_process_tree(&mut child);
                let _ = child.wait();
                let _ = stdout_thread.join();
                let _ = stderr_thread.join();
                return Err(SandboxError::PollFailed(format!(
                    "failed polling cargo process: {e}"
                )));
            }
        }
    };

    // Always join reader threads so partial output is preserved and threads never leak.
    let stdout = stdout_thread.join().unwrap_or_default();
    let stderr = stderr_thread.join().unwrap_or_default();
    Ok((termination, stdout, stderr))
}

/// Runs the course's configured compiler/runner in an isolated user-data sandbox directory.
pub fn run_course_check(
    course_slug: &str,
    runner_kind: RunnerKind,
    runner_config: &RunnerConfig,
    source: &str,
    is_bin: bool,
    lesson_title: &str,
    cancel: Arc<AtomicBool>,
) -> SandboxCheckResult {
    if runner_kind == RunnerKind::None {
        return SandboxCheckResult {
            ok: true,
            cancelled: false,
            output: format!(
                "✓ Verified lesson \"{lesson_title}\" (no external compiler required).\n"
            ),
            error_lines: Vec::new(),
        };
    }

    let dir = match sandbox_dir(course_slug) {
        Ok(d) => d,
        Err(err) => {
            return SandboxCheckResult {
                ok: false,
                cancelled: false,
                output: format!("error: {err}\n"),
                error_lines: Vec::new(),
            };
        }
    };

    let project_name = runner_config.project_name.as_deref().unwrap_or(course_slug);
    let bin_name = runner_config.bin_name.as_deref().unwrap_or(project_name);

    let cargo_toml = match &runner_config.cargo_toml {
        Some(custom) => custom.clone(),
        None if runner_kind == RunnerKind::RustGpui => DEFAULT_GPUI_CARGO_TOML.to_string(),
        None => default_rust_cli_cargo_toml(project_name),
    };

    let toml_changed = match ensure_sandbox_project(&dir, &cargo_toml, &runner_config.extra_files) {
        Ok(changed) => changed,
        Err(err) => {
            return SandboxCheckResult {
                ok: false,
                cancelled: false,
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
                format!("cargo check --bin {bin_name}"),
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
            cancelled: false,
            output: format!("error: failed to write learner source: {err}\n"),
            error_lines: Vec::new(),
        };
    }

    let manifest = dir.join("Cargo.toml");
    let target_dir = dir.join("target");
    let has_lock = !toml_changed && dir.join("Cargo.lock").exists();
    let timeout = if has_lock {
        CARGO_RUN_TIMEOUT
    } else {
        CARGO_COLD_BUILD_TIMEOUT
    };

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

    match run_command_with_timeout(cmd, timeout, &cancel) {
        Ok((termination, stdout, stderr)) => {
            let mut log = format!("$ {cmd_label}\n{stdout}{stderr}");
            match termination {
                RunTermination::Cancelled => SandboxCheckResult {
                    ok: false,
                    cancelled: true,
                    output: format!("{log}note: previous run cancelled.\n"),
                    error_lines: Vec::new(),
                },
                RunTermination::TimedOut => {
                    let hint = if has_lock {
                        "possible infinite loop or slow build"
                    } else {
                        "first-time dependency download/build exceeded timeout; check your internet connection and re-run"
                    };
                    log.push_str(&format!(
                        "error: command timed out after {}s ({hint})\n",
                        timeout.as_secs()
                    ));
                    SandboxCheckResult {
                        ok: false,
                        cancelled: false,
                        output: log,
                        error_lines: parse_rustc_error_lines(&stderr, target_rel),
                    }
                }
                RunTermination::Exited { ok, code } => {
                    if ok {
                        if runner_kind == RunnerKind::RustGpui {
                            log.push_str(&format!(
                                "✓ Type-check passed — opening interactive preview ({lesson_title})\n"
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
                        cancelled: false,
                        output: log,
                        error_lines,
                    }
                }
            }
        }
        Err(err) => SandboxCheckResult {
            ok: false,
            cancelled: false,
            output: format!("$ {cmd_label}\nerror: {err}\n"),
            error_lines: Vec::new(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_rustc_error_lines_filters_target_and_deduplicates() {
        let stderr = r#"
error[E0425]: cannot find value `x` in this scope
 --> src/main.rs:12:9
  |
12|         x
  |         ^ not found in this scope
 --> src/other.rs:4:1
 --> /tmp/sandbox/src/main.rs:12:10
 --> /tmp/sandbox/src/main.rs:27:5
"#;
        assert_eq!(parse_rustc_error_lines(stderr, "src/main.rs"), vec![12, 27]);
    }

    #[test]
    fn sanitize_extra_file_path_blocks_traversal_and_reserved() {
        assert!(sanitize_extra_file_path("../secret.rs").is_none());
        assert!(sanitize_extra_file_path("/etc/passwd").is_none());
        assert!(sanitize_extra_file_path("Cargo.toml").is_none());
        assert!(sanitize_extra_file_path("build.rs").is_none());
        assert!(sanitize_extra_file_path("src/main.rs").is_none());
        assert!(sanitize_extra_file_path(".cargo/config.toml").is_none());
        assert_eq!(
            sanitize_extra_file_path("src/theme.rs"),
            Some(PathBuf::from("src/theme.rs"))
        );
    }

    #[test]
    fn runner_none_succeeds_without_cargo() {
        let cancel = Arc::new(AtomicBool::new(false));
        let res = run_course_check(
            "demo",
            RunnerKind::None,
            &RunnerConfig::default(),
            "",
            true,
            "Intro",
            cancel,
        );
        assert!(res.ok);
        assert!(!res.cancelled);
        assert!(res.output.contains("Intro"));
    }

    #[test]
    fn invalid_slug_returns_error() {
        let cancel = Arc::new(AtomicBool::new(false));
        let res = run_course_check(
            "///",
            RunnerKind::RustCli,
            &RunnerConfig::default(),
            "fn main() {}",
            true,
            "Bad",
            cancel,
        );
        assert!(!res.ok);
        assert!(res.output.contains("Invalid empty course slug"));
    }

    #[test]
    fn run_command_honors_cancellation() {
        let cancel = Arc::new(AtomicBool::new(true));
        #[cfg(unix)]
        let cmd = {
            let mut c = Command::new("sh");
            c.args(["-c", "echo partial; sleep 5"]);
            c
        };
        #[cfg(windows)]
        let cmd = {
            let mut c = Command::new("cmd");
            c.args(["/C", "echo partial & ping -n 6 127.0.0.1 >nul"]);
            c
        };
        let (term, _stdout, _stderr) =
            run_command_with_timeout(cmd, Duration::from_secs(5), &cancel).unwrap();
        assert_eq!(term, RunTermination::Cancelled);
    }

    #[test]
    fn missing_binary_maps_to_cargo_not_found() {
        let cancel = Arc::new(AtomicBool::new(false));
        let cmd = Command::new("definitely-nonexistent-cargo-binary-xyz");
        let err = run_command_with_timeout(cmd, Duration::from_secs(1), &cancel).unwrap_err();
        assert_eq!(err, SandboxError::CargoNotFound);
        assert!(err.to_string().contains("https://rustup.rs"));
    }
}
