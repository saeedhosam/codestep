use crate::curriculum::{
    DEFAULT_GPUI_CARGO_TOML, DEFAULT_WGPU_CARGO_TOML, RunnerConfig, RunnerKind,
};
use crate::storage::sandbox_root_dir;
use course_validate::{sync_sandbox_files, validate_lesson_file_set};
use std::collections::{BTreeMap, HashMap};
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use std::{fmt, fs};

pub mod guessing_game;
pub mod terminal;

const RUST_SETUP_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Debug)]
pub enum RustSetupError {
    Tool { name: &'static str, detail: String },
    Link(String),
    Probe(String),
}

pub fn check_rust_setup() -> Result<(), RustSetupError> {
    let temp = tempfile::tempdir().map_err(|err| RustSetupError::Probe(err.to_string()))?;
    for name in ["cargo", "rustc"] {
        let mut command = Command::new(name);
        command.current_dir(temp.path()).arg("--version");
        setup_command(command).map_err(|detail| RustSetupError::Tool { name, detail })?;
    }

    let manifest = temp.path().join("Cargo.toml");
    let source = temp.path().join("src");
    let write_probe_error = |err: std::io::Error| RustSetupError::Probe(err.to_string());
    fs::create_dir(&source).map_err(write_probe_error)?;
    fs::write(source.join("main.rs"), "fn main() {}\n").map_err(write_probe_error)?;
    fs::write(
        &manifest,
        "[package]\nname = \"codestep-setup-check\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
    )
    .map_err(write_probe_error)?;

    let mut command = Command::new("cargo");
    command
        .current_dir(temp.path())
        .args(["build", "--offline", "--manifest-path"])
        .arg(manifest)
        .arg("--target-dir")
        .arg(temp.path().join("target"));
    setup_command(command).map_err(RustSetupError::Link)
}

fn setup_command(command: Command) -> Result<(), String> {
    match run_command_with_timeout(command, RUST_SETUP_TIMEOUT, &AtomicBool::new(false), None) {
        Ok((RunTermination::Exited { ok: true, .. }, _, _)) => Ok(()),
        Ok((RunTermination::Exited { code, .. }, stdout, stderr)) => {
            let detail = if stderr.trim().is_empty() {
                &stdout
            } else {
                &stderr
            };
            Err(format!("Exited with code {code}. {}", detail.trim()))
        }
        Ok((RunTermination::TimedOut, _, _)) => Err("The command timed out.".into()),
        Ok((RunTermination::Cancelled, _, _)) => Err("The check was cancelled.".into()),
        Err(err) => Err(err.to_string()),
    }
}

const CARGO_COLD_BUILD_TIMEOUT: Duration = Duration::from_secs(180);
const CARGO_RUN_TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SandboxError {
    InvalidSlug,
    InvalidPath(String),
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
            Self::InvalidPath(msg)
            | Self::Io(msg)
            | Self::SpawnFailed(msg)
            | Self::PollFailed(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for SandboxError {}

pub struct SandboxCheckResult {
    pub ok: bool,
    pub cancelled: bool,
    pub output: String,
    pub error_lines: Vec<usize>,
    pub error_map: BTreeMap<String, Vec<usize>>,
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

/// The exact manifest a Cargo-backed lesson runs with, including defaults.
pub fn effective_cargo_toml(
    course_slug: &str,
    runner_kind: RunnerKind,
    runner_config: &RunnerConfig,
) -> Option<String> {
    match (runner_kind, &runner_config.cargo_toml) {
        (RunnerKind::None, _) => None,
        (_, Some(custom)) => Some(custom.clone()),
        (RunnerKind::RustGpui, None) => Some(DEFAULT_GPUI_CARGO_TOML.to_string()),
        (RunnerKind::RustWgpu, None) => Some(DEFAULT_WGPU_CARGO_TOML.to_string()),
        (RunnerKind::RustCli, None) => Some(default_rust_cli_cargo_toml(
            runner_config.project_name.as_deref().unwrap_or(course_slug),
        )),
    }
}

pub struct CargoLockSnapshot {
    manifest: String,
    contents: String,
}

impl CargoLockSnapshot {
    pub fn for_manifest(&self, expected: &str) -> Option<&str> {
        (self.manifest == expected).then_some(self.contents.as_str())
    }
}

fn read_project_file(path: &Path) -> Option<String> {
    const MAX_PROJECT_FILE_BYTES: u64 = 1024 * 1024;
    let metadata = std::fs::symlink_metadata(path).ok()?;
    if !metadata.is_file() || metadata.len() > MAX_PROJECT_FILE_BYTES {
        return None;
    }
    let mut contents = String::new();
    std::fs::File::open(path)
        .ok()?
        .take(MAX_PROJECT_FILE_BYTES + 1)
        .read_to_string(&mut contents)
        .ok()?;
    (contents.len() as u64 <= MAX_PROJECT_FILE_BYTES).then_some(contents)
}

fn read_cargo_lock_from_project(dir: &Path, manifest: String) -> Option<CargoLockSnapshot> {
    if !std::fs::symlink_metadata(dir).ok()?.is_dir()
        || read_project_file(&dir.join("Cargo.toml"))? != manifest
    {
        return None;
    }
    let contents = read_project_file(&dir.join("Cargo.lock"))?;
    Some(CargoLockSnapshot { manifest, contents })
}

/// Capture the resolved lockfile after a successful Cargo run while the
/// caller still holds the sandbox run lock.
pub fn capture_cargo_lock(
    course_slug: &str,
    runner_kind: RunnerKind,
    runner_config: &RunnerConfig,
) -> Option<CargoLockSnapshot> {
    let manifest = effective_cargo_toml(course_slug, runner_kind, runner_config)?;
    read_cargo_lock_from_project(&sandbox_dir(course_slug).ok()?, manifest)
}

/// Ensures the sandbox project directory, `Cargo.toml`, `extra_files`, and `lesson_files` are up
/// to date, pruning all stale non-reserved files/directories under `dir` (preserving ONLY
/// `target/`, `Cargo.toml`, and `Cargo.lock`).
///
/// Returns `Ok(toml_changed)` so callers know whether an existing `Cargo.lock` may be stale.
fn ensure_sandbox_project(
    dir: &Path,
    cargo_toml: &str,
    extra_files: &HashMap<String, String>,
    lesson_files: &BTreeMap<String, String>,
) -> Result<bool, SandboxError> {
    validate_lesson_file_set(lesson_files).map_err(SandboxError::InvalidPath)?;
    sync_sandbox_files(dir, cargo_toml, extra_files, lesson_files).map_err(|msg| {
        if msg.starts_with("failed to ") {
            SandboxError::Io(msg)
        } else {
            SandboxError::InvalidPath(msg)
        }
    })
}

fn normalize_rustc_location_file(raw_file: &str) -> Option<String> {
    let normalized = raw_file.trim().replace('\\', "/");
    let stripped = normalized.strip_prefix("./").unwrap_or(&normalized);
    if stripped.is_empty() {
        return None;
    }
    // Skip diagnostics pointing into external registry/stdlib sources.
    if stripped.contains("/.cargo/") || stripped.contains("/rustc/") {
        return None;
    }
    let is_abs = stripped.starts_with('/')
        || (stripped.len() >= 3
            && stripped.as_bytes()[0].is_ascii_alphabetic()
            && stripped.as_bytes()[1] == b':'
            && stripped.as_bytes()[2] == b'/');
    if is_abs {
        if let Some(idx) = stripped.rfind("/src/") {
            return Some(stripped[idx + 1..].to_string());
        }
        if let Some(idx) = stripped.rfind("/tests/") {
            return Some(stripped[idx + 1..].to_string());
        }
        return None;
    }
    Some(stripped.to_string())
}

/// Parses 1-based line numbers from real `rustc` diagnostic locations (`--> src/theme.rs:16:5`)
/// across all project files, returning a map of `rel_path -> deduplicated 1-based line numbers`.
pub fn parse_rustc_error_map(stderr: &str) -> BTreeMap<String, Vec<usize>> {
    let mut map: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for line in stderr.lines() {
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
        let Ok(ln) = ln_str.trim().parse::<usize>() else {
            continue;
        };
        let Some(rel_file) = normalize_rustc_location_file(file_part) else {
            continue;
        };
        let entry = map.entry(rel_file).or_default();
        if !entry.contains(&ln) {
            entry.push(ln);
        }
    }
    map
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

/// Managed native GPUI sandbox child process.
///
/// Terminates the entire child process tree on [`Drop`] so relaunches, lesson
/// switches, Stop actions, and app exit never leave orphan processes behind.
pub struct ManagedAppChild {
    child: std::process::Child,
    stderr: Arc<Mutex<Vec<u8>>>,
    stderr_reader: Option<std::thread::JoinHandle<()>>,
}

impl ManagedAppChild {
    fn spawn(mut command: Command) -> std::io::Result<Self> {
        command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        configure_process_group(&mut command);
        let mut child = command.spawn()?;
        let stderr = Arc::new(Mutex::new(Vec::new()));
        let stderr_reader = child.stderr.take().map(|mut pipe| {
            let captured = stderr.clone();
            std::thread::spawn(move || {
                // Keep draining even if the learner app prints continuously.
                let mut buf = [0; 8192];
                while let Ok(n) = pipe.read(&mut buf) {
                    if n == 0 {
                        break;
                    }
                    let mut captured = captured.lock().unwrap_or_else(|err| err.into_inner());
                    let keep = n.min((64 * 1024_usize).saturating_sub(captured.len()));
                    captured.extend_from_slice(&buf[..keep]);
                }
            })
        });
        Ok(Self {
            child,
            stderr,
            stderr_reader,
        })
    }

    pub fn stderr_drained(&self) -> bool {
        self.stderr_reader
            .as_ref()
            .is_none_or(std::thread::JoinHandle::is_finished)
    }

    pub fn stderr(&self) -> String {
        let captured = self.stderr.lock().unwrap_or_else(|err| err.into_inner());
        String::from_utf8_lossy(&captured).into_owned()
    }

    pub fn try_wait(&mut self) -> std::io::Result<Option<std::process::ExitStatus>> {
        self.child.try_wait()
    }

    fn terminate(&mut self) {
        kill_child_process_tree(&mut self.child);
        let _ = self.child.wait();
    }
}

impl Drop for ManagedAppChild {
    fn drop(&mut self) {
        self.terminate();
    }
}

pub struct GpuiAppLaunchResult {
    pub ok: bool,
    pub cancelled: bool,
    pub output: String,
    pub child: Option<ManagedAppChild>,
    pub error_lines: Vec<usize>,
    pub error_map: BTreeMap<String, Vec<usize>>,
}

fn configure_process_group(cmd: &mut Command) {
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
}

fn kill_process_tree(pid: u32) {
    #[cfg(unix)]
    {
        let _ = Command::new("kill")
            .args(["-9", "--", &format!("-{pid}")])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = Command::new("taskkill")
            .args(["/F", "/T", "/PID", &pid.to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .status();
    }
}

fn kill_child_process_tree(child: &mut std::process::Child) {
    kill_process_tree(child.id());
    let _ = child.kill();
}

// Drain the child pipes even after the display limit, so a runaway print loop
// can't exhaust memory or deadlock the process while the timeout is enforced.
fn capture_output(mut pipe: impl Read) -> String {
    const LIMIT: u64 = 256 * 1024;
    let mut buf = Vec::new();
    let _ = (&mut pipe).take(LIMIT + 1).read_to_end(&mut buf);
    let truncated = buf.len() as u64 > LIMIT;
    buf.truncate(LIMIT as usize);
    let _ = std::io::copy(&mut pipe, &mut std::io::sink());
    let mut output = String::from_utf8_lossy(&buf).into_owned();
    if truncated {
        output.push_str("\n[output truncated]\n");
    }
    output
}

fn capture_cargo_executables(pipe: impl Read) -> String {
    let mut artifacts = String::new();
    for line in BufReader::new(pipe).lines().map_while(Result::ok) {
        // Cargo sends dependency metadata to stdout too. Keep only binary
        // artifact messages, so the final executable isn't lost in the log cap.
        if line.contains("\"reason\":\"compiler-artifact\"")
            && let Ok(artifact) = serde_json::from_str::<serde_json::Value>(&line)
            && artifact["executable"].is_string()
            && artifact["target"]["kind"]
                .as_array()
                .is_some_and(|kinds| kinds.iter().any(|kind| kind == "bin"))
        {
            artifacts.push_str(&line);
            artifacts.push('\n');
        }
    }
    artifacts
}

fn cargo_executable(messages: &str, bin_name: &str) -> Option<PathBuf> {
    messages
        .lines()
        .rev()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .find_map(|artifact| {
            if artifact["reason"] != "compiler-artifact"
                || artifact["target"]["name"] != bin_name
                || !artifact["target"]["kind"]
                    .as_array()
                    .is_some_and(|kinds| kinds.iter().any(|kind| kind == "bin"))
            {
                return None;
            }
            artifact["executable"].as_str().map(PathBuf::from)
        })
}

fn run_command_with_timeout(
    mut cmd: Command,
    timeout: Duration,
    cancel: &AtomicBool,
    stdin: Option<&str>,
) -> Result<(RunTermination, String, String), SandboxError> {
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    cmd.stdin(if stdin.is_some() {
        Stdio::piped()
    } else {
        Stdio::null()
    });
    configure_process_group(&mut cmd);
    let capture_artifacts = cmd
        .get_args()
        .any(|arg| arg == "--message-format=json-render-diagnostics");
    let program = cmd.get_program().to_string_lossy().into_owned();
    let mut child = cmd.spawn().map_err(|e| {
        if e.kind() == ErrorKind::NotFound && program == "cargo" {
            SandboxError::CargoNotFound
        } else {
            SandboxError::SpawnFailed(format!("Could not start {program}: {e}"))
        }
    })?;

    // Feed scripted input from a helper thread so a large payload can never deadlock the poll loop
    // (the child might not read stdin until after `cargo` finishes compiling).
    if let Some(input) = stdin
        && let Some(mut pipe) = child.stdin.take()
    {
        let input = input.to_string();
        std::thread::spawn(move || {
            let _ = pipe.write_all(input.as_bytes());
        });
    }

    let stdout_pipe = child.stdout.take();
    let stderr_pipe = child.stderr.take();
    let stdout_thread = std::thread::spawn(move || {
        stdout_pipe.map_or_else(String::new, |pipe| {
            if capture_artifacts {
                capture_cargo_executables(pipe)
            } else {
                capture_output(pipe)
            }
        })
    });
    let stderr_thread =
        std::thread::spawn(move || stderr_pipe.map(capture_output).unwrap_or_default());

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
                    "failed polling {program}: {e}"
                )));
            }
        }
    };

    // Always join reader threads so partial output is preserved and threads never leak.
    let stdout = stdout_thread.join().unwrap_or_default();
    let stderr = stderr_thread.join().unwrap_or_default();
    Ok((termination, stdout, stderr))
}

/// Runs the course's configured compiler/runner on a multi-file lesson workspace in an isolated
/// user-data sandbox directory, pruning all stale non-reserved files/directories before compiling.
fn is_offline_dependency_error(stderr: &str) -> bool {
    stderr.contains("--offline")
        || stderr.contains("no matching package named")
        || stderr.contains("failed to download")
        || stderr.contains("attempting to make an HTTP request")
}

pub fn run_course_check_files(
    course_slug: &str,
    runner_kind: RunnerKind,
    runner_config: &RunnerConfig,
    files: &BTreeMap<String, String>,
    is_bin: bool,
    lesson_title: &str,
    cancel: Arc<AtomicBool>,
) -> SandboxCheckResult {
    run_course_inner(
        course_slug,
        runner_kind,
        runner_config,
        files,
        is_bin,
        lesson_title,
        (cancel, None),
    )
}

pub fn run_course_interactive(
    course_slug: &str,
    runner_config: &RunnerConfig,
    files: &BTreeMap<String, String>,
    lesson_title: &str,
    cancel: Arc<AtomicBool>,
    terminal: &terminal::LessonTerminal,
) -> SandboxCheckResult {
    let result = run_course_inner(
        course_slug,
        RunnerKind::RustCli,
        runner_config,
        files,
        true,
        lesson_title,
        (cancel, Some(terminal)),
    );
    terminal.finish_view();
    result
}

struct PreparedSandbox {
    dir: PathBuf,
    bin_name: String,
    has_lock: bool,
    effective_files: BTreeMap<String, String>,
}

fn prepare_sandbox_workspace(
    course_slug: &str,
    runner_kind: RunnerKind,
    runner_config: &RunnerConfig,
    files: &BTreeMap<String, String>,
    is_bin: bool,
) -> Result<PreparedSandbox, String> {
    validate_lesson_file_set(files)?;
    let dir = sandbox_dir(course_slug).map_err(|e| e.to_string())?;
    let project_name = runner_config.project_name.as_deref().unwrap_or(course_slug);
    let bin_name = runner_config
        .bin_name
        .as_deref()
        .unwrap_or(project_name)
        .to_string();
    let cargo_toml = effective_cargo_toml(course_slug, runner_kind, runner_config)
        .expect("non-Cargo runner returned before creating the sandbox");

    // For legacy single-file lessons whose active_file is neither src/main.rs nor src/lib.rs
    // (e.g. src/components.rs), route that file to src/main.rs or src/lib.rs for Cargo.
    let mut effective_files = files.clone();
    if effective_files.len() == 1
        && !effective_files.contains_key("src/main.rs")
        && !effective_files.contains_key("src/lib.rs")
    {
        let only_src = effective_files.values().next().cloned().unwrap_or_default();
        effective_files.clear();
        effective_files.insert(
            if is_bin {
                "src/main.rs".to_string()
            } else {
                "src/lib.rs".to_string()
            },
            only_src,
        );
    }

    let toml_changed = ensure_sandbox_project(
        &dir,
        &cargo_toml,
        &runner_config.extra_files,
        &effective_files,
    )
    .map_err(|e| e.to_string())?;
    let has_lock = !toml_changed && dir.join("Cargo.lock").exists();

    Ok(PreparedSandbox {
        dir,
        bin_name,
        has_lock,
        effective_files,
    })
}

fn build_cargo_command(
    dir: &Path,
    subcmd: &str,
    offline: bool,
    is_bin: bool,
    target_flag: &str,
    bin_name: &str,
) -> Command {
    let manifest = dir.join("Cargo.toml");
    let target_dir = dir.join("target");
    let mut cmd = Command::new("cargo");
    cmd.arg(subcmd)
        .arg("--manifest-path")
        .arg(&manifest)
        .arg("--target-dir")
        .arg(&target_dir);
    if offline {
        cmd.arg("--offline");
    }
    if subcmd == "build" {
        cmd.arg("--message-format=json-render-diagnostics");
    }
    if is_bin {
        cmd.arg(target_flag).arg(bin_name);
    } else {
        cmd.arg(target_flag);
    }
    cmd.current_dir(dir);
    cmd
}

fn run_cargo_with_offline_fallback(
    prepared: &PreparedSandbox,
    subcmd: &str,
    is_bin: bool,
    target_flag: &str,
    cancel: &Arc<AtomicBool>,
    stdin: Option<&str>,
    live_terminal: Option<&terminal::LessonTerminal>,
) -> (
    Result<(RunTermination, String, String), SandboxError>,
    bool,
    Duration,
) {
    let timeout = if prepared.has_lock && live_terminal.is_none() {
        CARGO_RUN_TIMEOUT
    } else {
        CARGO_COLD_BUILD_TIMEOUT
    };
    let run = |offline: bool, timeout: Duration| match live_terminal {
        Some(terminal) => terminal::run_in_terminal(
            build_cargo_command(
                &prepared.dir,
                subcmd,
                offline,
                is_bin,
                target_flag,
                &prepared.bin_name,
            ),
            terminal,
            timeout,
            cancel,
        ),
        None => run_command_with_timeout(
            build_cargo_command(
                &prepared.dir,
                subcmd,
                offline,
                is_bin,
                target_flag,
                &prepared.bin_name,
            ),
            timeout,
            cancel,
            stdin,
        ),
    };

    // A restored Cargo.lock does not prove the registry cache is warm. If the offline attempt
    // fails because a dependency is missing (or times out while building it), retry once with
    // network access and the cold-build timeout instead of stranding the learner.
    let mut used_offline = prepared.has_lock;
    let mut run_timeout = timeout;
    let mut result = run(used_offline, run_timeout);
    if prepared.has_lock {
        let retry = match &result {
            Ok((RunTermination::TimedOut, _, _)) => live_terminal.is_none(),
            Ok((RunTermination::Exited { ok: false, .. }, _, stderr)) => {
                is_offline_dependency_error(stderr)
            }
            _ => false,
        };
        if retry {
            used_offline = false;
            run_timeout = CARGO_COLD_BUILD_TIMEOUT;
            result = run(false, run_timeout);
        }
    }
    (result, used_offline, run_timeout)
}

fn run_course_inner(
    course_slug: &str,
    runner_kind: RunnerKind,
    runner_config: &RunnerConfig,
    files: &BTreeMap<String, String>,
    is_bin: bool,
    lesson_title: &str,
    execution: (Arc<AtomicBool>, Option<&terminal::LessonTerminal>),
) -> SandboxCheckResult {
    let (cancel, live_terminal) = execution;
    if runner_kind == RunnerKind::None {
        return SandboxCheckResult {
            ok: true,
            cancelled: false,
            output: format!(
                "✓ Verified lesson \"{lesson_title}\" (no external compiler required).\n"
            ),
            error_lines: Vec::new(),
            error_map: BTreeMap::new(),
        };
    }

    let prepared =
        match prepare_sandbox_workspace(course_slug, runner_kind, runner_config, files, is_bin) {
            Ok(p) => p,
            Err(err) => {
                return SandboxCheckResult {
                    ok: false,
                    cancelled: false,
                    output: format!("error: {err}\n"),
                    error_lines: Vec::new(),
                    error_map: BTreeMap::new(),
                };
            }
        };

    let (target_rel, target_flag, subcmd, cmd_label) = match (runner_kind, is_bin) {
        (RunnerKind::RustCli, true) => (
            "src/main.rs",
            "--bin",
            "run",
            format!("cargo run --bin {}", prepared.bin_name),
        ),
        (_, true) => (
            "src/main.rs",
            "--bin",
            "check",
            format!("cargo check --bin {}", prepared.bin_name),
        ),
        (_, false) => (
            "src/lib.rs",
            "--lib",
            "check",
            "cargo check --lib".to_string(),
        ),
    };

    let (result, used_offline, run_timeout) = run_cargo_with_offline_fallback(
        &prepared,
        subcmd,
        is_bin,
        target_flag,
        &cancel,
        runner_config.stdin.as_deref(),
        live_terminal,
    );

    match result {
        Ok((termination, stdout, stderr)) => {
            let mut log = format!("> {cmd_label}\n{stdout}{stderr}");
            match termination {
                RunTermination::Cancelled => SandboxCheckResult {
                    ok: false,
                    cancelled: true,
                    output: format!("{log}note: previous run cancelled.\n"),
                    error_lines: Vec::new(),
                    error_map: BTreeMap::new(),
                },
                RunTermination::TimedOut => {
                    let hint = if used_offline {
                        "possible infinite loop or slow build"
                    } else {
                        "dependency download/build exceeded timeout; check your internet connection and re-run"
                    };
                    log.push_str(&format!(
                        "error: command timed out after {}s ({hint})\n",
                        run_timeout.as_secs()
                    ));
                    SandboxCheckResult {
                        ok: false,
                        cancelled: false,
                        output: log,
                        error_lines: parse_rustc_error_lines(&stderr, target_rel),
                        error_map: parse_rustc_error_map(&stderr),
                    }
                }
                RunTermination::Exited { ok, code } => {
                    if ok {
                        if runner_kind.supports_live_preview() {
                            log.push_str(&format!(
                                "✓ Type-check passed — opening interactive preview ({lesson_title})\n"
                            ));
                        }
                    } else {
                        log.push_str(&format!("cargo exited with code {code}\n"));
                    }
                    let (error_lines, error_map) = if ok {
                        (Vec::new(), BTreeMap::new())
                    } else {
                        (
                            parse_rustc_error_lines(&stderr, target_rel),
                            parse_rustc_error_map(&stderr),
                        )
                    };
                    SandboxCheckResult {
                        ok,
                        cancelled: false,
                        output: log,
                        error_lines,
                        error_map,
                    }
                }
            }
        }
        Err(err) => SandboxCheckResult {
            ok: false,
            cancelled: false,
            output: format!("> {cmd_label}\nerror: {err}\n"),
            error_lines: Vec::new(),
            error_map: BTreeMap::new(),
        },
    }
}

/// Builds the GPUI or wgpu lesson and launches the exact Cargo binary artifact as a
/// managed child process.
///
/// Compiles first with `--offline` fallback when `Cargo.lock` exists, then spawns the
/// native window in its own process group so callers can cleanly terminate it via [`ManagedAppChild`].
pub fn launch_native_sandbox_app(
    course_slug: &str,
    runner_kind: RunnerKind,
    runner_config: &RunnerConfig,
    files: &BTreeMap<String, String>,
    lesson_title: &str,
    cancel: Arc<AtomicBool>,
) -> GpuiAppLaunchResult {
    if !runner_kind.supports_live_preview() {
        return GpuiAppLaunchResult {
            ok: false,
            cancelled: false,
            output: "error: native app launch is only supported for GPUI and wgpu courses.\n"
                .to_string(),
            child: None,
            error_lines: Vec::new(),
            error_map: BTreeMap::new(),
        };
    }

    let prepared =
        match prepare_sandbox_workspace(course_slug, runner_kind, runner_config, files, true) {
            Ok(p) => p,
            Err(err) => {
                return GpuiAppLaunchResult {
                    ok: false,
                    cancelled: false,
                    output: format!("error: {err}\n"),
                    child: None,
                    error_lines: Vec::new(),
                    error_map: BTreeMap::new(),
                };
            }
        };

    let has_main = prepared.effective_files.contains_key("src/main.rs")
        && prepared
            .effective_files
            .values()
            .any(|src| src.contains("fn main("));
    if !has_main {
        return GpuiAppLaunchResult {
            ok: false,
            cancelled: false,
            output: "error: this lesson has no `fn main()` binary target to launch.\n".to_string(),
            child: None,
            error_lines: Vec::new(),
            error_map: BTreeMap::new(),
        };
    }

    let build_label = format!("cargo build --bin {}", prepared.bin_name);
    let (build_result, used_offline, run_timeout) =
        run_cargo_with_offline_fallback(&prepared, "build", true, "--bin", &cancel, None, None);

    let (mut log, executable) = match build_result {
        Ok((termination, stdout, stderr)) => {
            let mut out = format!("> {build_label}\n{stderr}");
            match termination {
                RunTermination::Cancelled => {
                    out.push_str("note: native app launch cancelled.\n");
                    return GpuiAppLaunchResult {
                        ok: false,
                        cancelled: true,
                        output: out,
                        child: None,
                        error_lines: Vec::new(),
                        error_map: BTreeMap::new(),
                    };
                }
                RunTermination::TimedOut => {
                    let hint = if used_offline {
                        "possible slow build"
                    } else {
                        "dependency download/build exceeded timeout; check your internet connection and re-run"
                    };
                    out.push_str(&format!(
                        "error: command timed out after {}s ({hint})\n",
                        run_timeout.as_secs()
                    ));
                    return GpuiAppLaunchResult {
                        ok: false,
                        cancelled: false,
                        output: out,
                        child: None,
                        error_lines: parse_rustc_error_lines(&stderr, "src/main.rs"),
                        error_map: parse_rustc_error_map(&stderr),
                    };
                }
                RunTermination::Exited { ok: false, code } => {
                    out.push_str(&format!("cargo exited with code {code}\n"));
                    return GpuiAppLaunchResult {
                        ok: false,
                        cancelled: false,
                        output: out,
                        child: None,
                        error_lines: parse_rustc_error_lines(&stderr, "src/main.rs"),
                        error_map: parse_rustc_error_map(&stderr),
                    };
                }
                RunTermination::Exited { ok: true, .. } => {
                    (out, cargo_executable(&stdout, &prepared.bin_name))
                }
            }
        }
        Err(err) => {
            return GpuiAppLaunchResult {
                ok: false,
                cancelled: false,
                output: format!("> {build_label}\nerror: {err}\n"),
                child: None,
                error_lines: Vec::new(),
                error_map: BTreeMap::new(),
            };
        }
    };

    if cancel.load(Ordering::Relaxed) {
        log.push_str("note: native app launch cancelled.\n");
        return GpuiAppLaunchResult {
            ok: false,
            cancelled: true,
            output: log,
            child: None,
            error_lines: Vec::new(),
            error_map: BTreeMap::new(),
        };
    }

    let Some(executable) = executable.filter(|path| path.is_absolute() && path.is_file()) else {
        log.push_str("error: cargo didn't report an executable for this lesson.\n");
        return GpuiAppLaunchResult {
            ok: false,
            cancelled: false,
            output: log,
            child: None,
            error_lines: Vec::new(),
            error_map: BTreeMap::new(),
        };
    };
    let mut command = Command::new(&executable);
    command.current_dir(&prepared.dir);
    let managed = match ManagedAppChild::spawn(command) {
        Ok(child) => child,
        Err(err) => {
            log.push_str(&format!(
                "error: could not start native app {}: {err}\n",
                prepared.bin_name
            ));
            return GpuiAppLaunchResult {
                ok: false,
                cancelled: false,
                output: log,
                child: None,
                error_lines: Vec::new(),
                error_map: BTreeMap::new(),
            };
        }
    };

    if cancel.load(Ordering::Relaxed) {
        drop(managed);
        log.push_str("note: native app launch cancelled.\n");
        return GpuiAppLaunchResult {
            ok: false,
            cancelled: true,
            output: log,
            child: None,
            error_lines: Vec::new(),
            error_map: BTreeMap::new(),
        };
    }

    log.push_str(&format!(
        "> Started native process ({}) — {lesson_title}\n",
        prepared.bin_name
    ));
    GpuiAppLaunchResult {
        ok: true,
        cancelled: false,
        output: log,
        child: Some(managed),
        error_lines: Vec::new(),
        error_map: BTreeMap::new(),
    }
}

/// Backward-compatible GPUI wrapper around [`launch_native_sandbox_app`].
pub fn launch_gpui_sandbox_app(
    course_slug: &str,
    runner_config: &RunnerConfig,
    files: &BTreeMap<String, String>,
    lesson_title: &str,
    cancel: Arc<AtomicBool>,
) -> GpuiAppLaunchResult {
    launch_native_sandbox_app(
        course_slug,
        RunnerKind::RustGpui,
        runner_config,
        files,
        lesson_title,
        cancel,
    )
}

/// Backward-compatible single-file wrapper around [`run_course_check_files`].
pub fn run_course_check(
    course_slug: &str,
    runner_kind: RunnerKind,
    runner_config: &RunnerConfig,
    source: &str,
    is_bin: bool,
    lesson_title: &str,
    cancel: Arc<AtomicBool>,
) -> SandboxCheckResult {
    let mut files = BTreeMap::new();
    files.insert(
        if is_bin {
            "src/main.rs".to_string()
        } else {
            "src/lib.rs".to_string()
        },
        source.to_string(),
    );
    run_course_check_files(
        course_slug,
        runner_kind,
        runner_config,
        &files,
        is_bin,
        lesson_title,
        cancel,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rust_setup_finds_the_toolchain_and_links_a_binary() {
        check_rust_setup().unwrap();
    }

    #[test]
    fn detects_offline_dependency_failures() {
        assert!(is_offline_dependency_error(
            "error: no matching package named `futures` found"
        ));
        assert!(is_offline_dependency_error(
            "attempting to make an HTTP request, but --offline was specified"
        ));
        assert!(!is_offline_dependency_error(
            "error[E0308]: mismatched types"
        ));
    }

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
    fn parse_rustc_error_map_captures_multi_file_diagnostics() {
        let stderr = r#"
error[E0425]: cannot find value `x` in this scope
 --> src/main.rs:12:9
 --> src/theme/colors.rs:4:1
 --> /tmp/codestep-sandbox/demo/src/main.rs:12:10
 --> /tmp/codestep-sandbox/demo/src/main.rs:27:5
 --> C:\Users\dev\sandbox\src\theme\colors.rs:19:3
 --> /home/dev/.cargo/registry/src/index.crates.io/foo-1.0/src/lib.rs:99:1
 --> /rustc/abcdef/library/core/src/fmt/mod.rs:42:1
"#;
        let map = parse_rustc_error_map(stderr);
        assert_eq!(map.get("src/main.rs"), Some(&vec![12, 27]));
        assert_eq!(map.get("src/theme/colors.rs"), Some(&vec![4, 19]));
        assert_eq!(map.len(), 2, "external cargo/rustc frames must be excluded");
    }

    #[test]
    fn ensure_sandbox_project_prunes_stale_files_and_rejects_invalid_paths() {
        let dir = std::env::temp_dir().join(format!(
            "codestep-sandbox-prune-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("target/debug")).unwrap();
        std::fs::write(dir.join("target/debug/stamp"), "ok").unwrap();
        std::fs::write(dir.join("Cargo.lock"), "# lock").unwrap();
        std::fs::create_dir_all(dir.join("src/legacy")).unwrap();
        std::fs::write(dir.join("src/legacy/old.rs"), "old").unwrap();
        std::fs::write(dir.join("extra_stale.txt"), "old").unwrap();

        let toml = default_rust_cli_cargo_toml("demo");
        std::fs::write(dir.join("Cargo.toml"), &toml).unwrap();

        let mut files = BTreeMap::new();
        files.insert("src/main.rs".to_string(), "fn main() {}".to_string());
        files.insert("src/util.rs".to_string(), "pub fn a() {}".to_string());

        let changed = ensure_sandbox_project(&dir, &toml, &HashMap::new(), &files).unwrap();
        assert!(!changed);
        assert!(dir.join("target/debug/stamp").exists());
        assert!(dir.join("Cargo.lock").exists());
        assert!(dir.join("src/main.rs").exists());
        assert!(dir.join("src/util.rs").exists());
        assert!(!dir.join("src/legacy").exists());
        assert!(!dir.join("extra_stale.txt").exists());

        // Invalid path in lesson_files returns Err (never silent continue)
        let mut bad = BTreeMap::new();
        bad.insert("Cargo.toml".to_string(), "evil".to_string());
        let err = ensure_sandbox_project(&dir, &toml, &HashMap::new(), &bad).unwrap_err();
        assert!(matches!(err, SandboxError::InvalidPath(_)));

        // Invalid path in extra_files also returns Err
        let mut bad_extra = HashMap::new();
        bad_extra.insert("build.rs".to_string(), "fn main() {}".to_string());
        let err = ensure_sandbox_project(&dir, &toml, &bad_extra, &files).unwrap_err();
        assert!(matches!(err, SandboxError::InvalidPath(_)));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn run_course_check_files_rejects_invalid_paths() {
        let cancel = Arc::new(AtomicBool::new(false));
        let mut bad = BTreeMap::new();
        bad.insert("../escape.rs".to_string(), "fn main() {}".to_string());
        let res = run_course_check_files(
            "demo",
            RunnerKind::RustCli,
            &RunnerConfig::default(),
            &bad,
            true,
            "Bad Path",
            cancel,
        );
        assert!(!res.ok);
        assert!(res.output.contains(".."));
    }

    #[test]
    fn effective_manifest_matches_the_runner_configuration() {
        let mut config = RunnerConfig::default();
        assert!(effective_cargo_toml("demo", RunnerKind::None, &config).is_none());
        assert_eq!(
            effective_cargo_toml("demo", RunnerKind::RustGpui, &config).as_deref(),
            Some(DEFAULT_GPUI_CARGO_TOML)
        );
        assert_eq!(
            effective_cargo_toml("demo", RunnerKind::RustWgpu, &config).as_deref(),
            Some(DEFAULT_WGPU_CARGO_TOML)
        );
        config.project_name = Some("custom-project".into());
        assert!(
            effective_cargo_toml("demo", RunnerKind::RustCli, &config)
                .unwrap()
                .contains("name = \"custom-project\"")
        );
        config.cargo_toml = Some("[package]\nname = \"authored\"\n".into());
        assert_eq!(
            effective_cargo_toml("demo", RunnerKind::RustCli, &config),
            config.cargo_toml
        );
    }

    #[test]
    fn project_lock_is_only_visible_with_a_matching_manifest() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let manifest = default_rust_cli_cargo_toml("demo");
        std::fs::write(dir.join("Cargo.toml"), &manifest).unwrap();
        assert!(read_cargo_lock_from_project(dir, manifest.clone()).is_none());
        std::fs::write(dir.join("Cargo.lock"), "version = 4\n").unwrap();
        let snapshot = read_cargo_lock_from_project(dir, manifest.clone()).unwrap();
        assert_eq!(snapshot.for_manifest(&manifest), Some("version = 4\n"));
        let other = default_rust_cli_cargo_toml("other");
        assert!(snapshot.for_manifest(&other).is_none());
        assert!(read_cargo_lock_from_project(dir, other).is_none());
    }

    #[cfg(unix)]
    #[test]
    fn project_lock_does_not_follow_a_symlink() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let manifest = default_rust_cli_cargo_toml("demo");
        std::fs::write(dir.join("Cargo.toml"), &manifest).unwrap();
        std::fs::write(dir.join("elsewhere"), "not the project's lockfile").unwrap();
        std::os::unix::fs::symlink(dir.join("elsewhere"), dir.join("Cargo.lock")).unwrap();
        assert!(read_cargo_lock_from_project(dir, manifest).is_none());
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
        assert!(res.error_map.is_empty());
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
            run_command_with_timeout(cmd, Duration::from_secs(5), &cancel, None).unwrap();
        assert_eq!(term, RunTermination::Cancelled);
    }

    #[test]
    fn command_output_is_bounded_and_drained() {
        let mut input = std::io::Cursor::new(vec![b'x'; 300 * 1024]);
        let output = capture_output(&mut input);
        assert!(output.ends_with("[output truncated]\n"));
        assert!(output.len() < 270 * 1024);
        assert_eq!(input.position(), 300 * 1024);
    }

    #[test]
    #[cfg(unix)]
    fn run_command_receives_scripted_stdin() {
        let cancel = Arc::new(AtomicBool::new(false));
        let mut cmd = Command::new("sh");
        cmd.args(["-c", "read line; echo \"got:$line\""]);
        let (term, stdout, stderr) =
            run_command_with_timeout(cmd, Duration::from_secs(5), &cancel, Some("hello\n"))
                .unwrap();
        assert!(matches!(term, RunTermination::Exited { ok: true, .. }));
        assert!(
            stdout.contains("got:hello"),
            "stdout: {stdout}\nstderr: {stderr}"
        );
    }

    #[test]
    fn missing_binary_identifies_the_command() {
        let cancel = Arc::new(AtomicBool::new(false));
        let cmd = Command::new("definitely-nonexistent-cargo-binary-xyz");
        let err = run_command_with_timeout(cmd, Duration::from_secs(1), &cancel, None).unwrap_err();
        assert!(matches!(err, SandboxError::SpawnFailed(_)));
        assert!(
            err.to_string()
                .contains("definitely-nonexistent-cargo-binary-xyz")
        );
    }

    #[test]
    fn cargo_executable_selects_the_requested_bin_artifact() {
        let messages = r#"
{"reason":"build-script-executed"}
{"reason":"compiler-artifact","target":{"kind":["bin"],"name":"other"},"executable":"different"}
{"reason":"compiler-artifact","target":{"kind":["bin"],"name":"lesson"},"executable":"actual-binary"}
{"reason":"compiler-artifact","target":{"kind":["example"],"name":"lesson"},"executable":"not-a-bin"}
{"reason":"build-finished","success":true}
"#;
        let captured = capture_cargo_executables(messages.as_bytes());
        assert_eq!(
            cargo_executable(&captured, "lesson"),
            Some(PathBuf::from("actual-binary"))
        );
        assert_eq!(cargo_executable(&captured, "missing"), None);
    }

    #[test]
    fn launch_gpui_runner_executes_artifact_and_captures_nonzero_exit() {
        let slug = format!("codestep-native-launch-test-{}", std::process::id());
        let dir = sandbox_dir(&slug).unwrap();
        let cfg = RunnerConfig {
            cargo_toml: Some(format!(
                "[package]\nname = \"{slug}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n"
            )),
            ..Default::default()
        };
        let files = BTreeMap::from([(
            "src/main.rs".to_owned(),
            r#"fn main() { eprintln!("native launch fixture"); std::process::exit(42); }"#
                .to_owned(),
        )]);
        let result = launch_gpui_sandbox_app(
            &slug,
            &cfg,
            &files,
            "native smoke fixture",
            Arc::new(AtomicBool::new(false)),
        );
        assert!(result.ok, "{}", result.output);
        let mut child = result.child.expect("built binary was not spawned");
        let start = Instant::now();
        let status = loop {
            if let Some(status) = child.try_wait().unwrap() {
                break status;
            }
            assert!(start.elapsed() < Duration::from_secs(5));
            std::thread::sleep(Duration::from_millis(20));
        };
        assert_eq!(status.code(), Some(42));
        while !child.stderr().contains("native launch fixture") {
            assert!(start.elapsed() < Duration::from_secs(5));
            std::thread::sleep(Duration::from_millis(20));
        }
        drop(child);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn launch_gpui_sandbox_app_rejects_invalid_paths() {
        let cancel = Arc::new(AtomicBool::new(false));
        let mut bad = BTreeMap::new();
        bad.insert("../escape.rs".to_string(), "fn main() {}".to_string());
        let res =
            launch_gpui_sandbox_app("demo", &RunnerConfig::default(), &bad, "Bad Path", cancel);
        assert!(!res.ok);
        assert!(res.child.is_none());
        assert!(res.output.contains(".."));
    }

    #[test]
    fn launch_gpui_sandbox_app_requires_main_binary() {
        let cancel = Arc::new(AtomicBool::new(false));
        let mut lib_only = BTreeMap::new();
        lib_only.insert("src/lib.rs".to_string(), "pub fn widget() {}".to_string());
        let res = launch_gpui_sandbox_app(
            "demo-lib-only",
            &RunnerConfig::default(),
            &lib_only,
            "Lib Only",
            cancel,
        );
        assert!(!res.ok);
        assert!(res.child.is_none());
        assert!(res.output.contains("fn main()"));
    }

    #[test]
    #[cfg(unix)]
    fn managed_app_child_terminates_process_on_drop() {
        let mut cmd = Command::new("sh");
        cmd.args(["-c", "sleep 30"]);
        let managed = ManagedAppChild::spawn(cmd).unwrap();
        let pid = managed.child.id();
        drop(managed);
        // Verify the process is no longer alive (kill -0 returns non-zero).
        let alive = Command::new("kill")
            .args(["-0", &pid.to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        assert!(!alive, "ManagedAppChild must terminate process on drop");
    }

    #[test]
    fn sync_sandbox_files_syncs_and_prunes_wgsl_shaders() {
        let dir = std::env::temp_dir().join(format!(
            "codestep-sandbox-wgsl-sync-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("src/stale.wgsl"), "// old shader").unwrap();

        let toml = DEFAULT_WGPU_CARGO_TOML;
        let files = BTreeMap::from([
            (
                "src/main.rs".to_string(),
                "const WGSL: &str = include_str!(\"shader.wgsl\");\nfn main() { let _ = WGSL; }"
                    .to_string(),
            ),
            (
                "src/shader.wgsl".to_string(),
                "@vertex fn vs_main() -> @builtin(position) vec4<f32> { return vec4<f32>(0.0); }"
                    .to_string(),
            ),
        ]);

        let changed = ensure_sandbox_project(&dir, toml, &HashMap::new(), &files).unwrap();
        assert!(changed);
        assert!(dir.join("src/main.rs").exists());
        assert_eq!(
            std::fs::read_to_string(dir.join("src/shader.wgsl")).unwrap(),
            files["src/shader.wgsl"]
        );
        assert!(
            !dir.join("src/stale.wgsl").exists(),
            "stale .wgsl shader must be pruned"
        );

        let changed_again = ensure_sandbox_project(&dir, toml, &HashMap::new(), &files).unwrap();
        assert!(!changed_again);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(target_os = "linux")]
    #[test]
    #[ignore = "requires X11, ImageMagick, and a Vulkan adapter; CI runs it under Xvfb"]
    fn bundled_wgpu_triangle_renders_pixels() {
        let bundle = crate::courses::bundled_course(crate::curriculum::DEFAULT_WGPU_COURSE_SLUG)
            .expect("bundled wgpu course");
        let lesson = bundle
            .chapters
            .iter()
            .flat_map(|chapter| &chapter.lessons)
            .find(|lesson| lesson.id == "w2e02")
            .expect("triangle lesson");
        let slug = format!("codestep-wgpu-triangle-test-{}", std::process::id());
        let files = lesson
            .resolved_files()
            .into_iter()
            .map(|(path, source)| (path, crate::syntax::strip_source_annotations(&source)))
            .collect();
        let res = launch_native_sandbox_app(
            &slug,
            bundle.runner_kind,
            &bundle.runner_config,
            &files,
            &lesson.title,
            Arc::new(AtomicBool::new(false)),
        );
        assert!(res.ok, "{}", res.output);
        let mut child = res.child.expect("triangle process did not launch");
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            assert!(
                child.try_wait().unwrap().is_none(),
                "triangle exited: {}",
                child.stderr()
            );
            let window = Command::new("xwininfo")
                .args(["-name", "Shader Bay"])
                .output()
                .expect("xwininfo must be installed");
            if !window.status.success() {
                assert!(
                    Instant::now() < deadline,
                    "triangle window did not map: {}",
                    child.stderr()
                );
                std::thread::sleep(Duration::from_millis(80));
                continue;
            }
            // A mapped window alone is not proof of drawing. Compare its
            // center (cyan fragment shader) with the clear color at a corner.
            let pixels = Command::new("convert")
                .args([
                    "-limit",
                    "time",
                    "5",
                    "x:Shader Bay",
                    "-gravity",
                    "Center",
                    "-crop",
                    "1x1+0+0",
                    "+repage",
                    "-alpha",
                    "off",
                    "-depth",
                    "8",
                    "rgb:-",
                ])
                .output()
                .expect("ImageMagick's convert must be installed");
            let corner = Command::new("convert")
                .args([
                    "-limit",
                    "time",
                    "5",
                    "x:Shader Bay",
                    "-gravity",
                    "NorthWest",
                    "-crop",
                    "1x1+0+0",
                    "+repage",
                    "-alpha",
                    "off",
                    "-depth",
                    "8",
                    "rgb:-",
                ])
                .output()
                .expect("ImageMagick's convert must be installed");
            if let ([r, g, b], [br, bg, bb]) = (pixels.stdout.as_slice(), corner.stdout.as_slice())
                && pixels.status.success()
                && corner.status.success()
                && *g > 170
                && *b > 170
                && *g > r.saturating_add(55)
                && *br < 110
                && *bg < 110
                && *bb < 125
            {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "triangle never drew expected pixels: {}",
                child.stderr()
            );
            std::thread::sleep(Duration::from_millis(80));
        }
        drop(child);
        let _ = std::fs::remove_dir_all(sandbox_dir(&slug).unwrap());
    }

    #[test]
    fn launch_native_sandbox_app_supports_wgpu_and_rejects_cli() {
        let cancel = Arc::new(AtomicBool::new(false));
        let files = BTreeMap::from([("src/main.rs".to_string(), "fn main() {}".to_string())]);
        let rejected = launch_native_sandbox_app(
            "demo-cli",
            RunnerKind::RustCli,
            &RunnerConfig::default(),
            &files,
            "CLI",
            cancel.clone(),
        );
        assert!(!rejected.ok);
        assert!(rejected.output.contains("GPUI and wgpu"));

        let slug = format!("codestep-wgpu-launch-test-{}", std::process::id());
        let dir = sandbox_dir(&slug).unwrap();
        let cfg = RunnerConfig {
            cargo_toml: Some(format!(
                "[package]\nname = \"{slug}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n"
            )),
            ..Default::default()
        };
        let wgpu_files = BTreeMap::from([
            (
                "src/main.rs".to_string(),
                r#"fn main() { let _ = include_str!("shader.wgsl"); eprintln!("wgpu launch ok"); }"#
                    .to_string(),
            ),
            (
                "src/shader.wgsl".to_string(),
                "@vertex fn vs_main() -> @builtin(position) vec4<f32> { return vec4<f32>(0.0); }"
                    .to_string(),
            ),
        ]);
        let res = launch_native_sandbox_app(
            &slug,
            RunnerKind::RustWgpu,
            &cfg,
            &wgpu_files,
            "wgpu smoke",
            cancel,
        );
        assert!(res.ok, "{}", res.output);
        let mut child = res.child.expect("wgpu binary was not spawned");
        let start = Instant::now();
        let status = loop {
            if let Some(status) = child.try_wait().unwrap() {
                break status;
            }
            assert!(start.elapsed() < Duration::from_secs(5));
            std::thread::sleep(Duration::from_millis(20));
        };
        assert!(status.success());
        while !child.stderr().contains("wgpu launch ok") {
            assert!(start.elapsed() < Duration::from_secs(5));
            std::thread::sleep(Duration::from_millis(20));
        }
        drop(child);
        let _ = std::fs::remove_dir_all(dir);
    }
}
