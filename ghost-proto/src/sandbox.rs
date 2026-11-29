use crate::storage::progress_path;
use std::path::{Path, PathBuf};
use std::process::Command;

const SANDBOX_CARGO_TOML: &str = r#"[package]
name = "helio-os"
version = "0.1.0"
edition = "2024"

[dependencies]
gpui = { git = "https://github.com/zed-industries/zed", rev = "ed8dc1b6ca115f3ce70117ebb448dfb61ea030bf" }
gpui_platform = { git = "https://github.com/zed-industries/zed", rev = "ed8dc1b6ca115f3ce70117ebb448dfb61ea030bf", features = ["font-kit", "wayland", "x11"] }
"#;

pub struct SandboxCheckResult {
    pub ok: bool,
    pub output: String,
    pub error_lines: Vec<usize>,
}

fn sandbox_dir() -> PathBuf {
    progress_path()
        .and_then(|p| p.parent().map(|d| d.join("sandbox")))
        .unwrap_or_else(|| std::env::temp_dir().join("learn-gpui-sandbox"))
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn ensure_sandbox_project(dir: &Path) -> Result<(), String> {
    let src_dir = dir.join("src");
    std::fs::create_dir_all(&src_dir).map_err(|e| format!("failed to create sandbox dir: {e}"))?;

    let toml_path = dir.join("Cargo.toml");
    let needs_toml = std::fs::read_to_string(&toml_path)
        .map(|existing| existing != SANDBOX_CARGO_TOML)
        .unwrap_or(true);
    if needs_toml {
        std::fs::write(&toml_path, SANDBOX_CARGO_TOML)
            .map_err(|e| format!("failed to write sandbox Cargo.toml: {e}"))?;
    }

    let lock_dst = dir.join("Cargo.lock");
    if !lock_dst.exists() {
        let lock_src = workspace_root().join("Cargo.lock");
        if lock_src.exists() {
            let _ = std::fs::copy(lock_src, lock_dst);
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

/// Writes the learner's real code to the sandbox Cargo project and runs real `cargo check`.
pub fn run_real_cargo_check(source: &str, is_bin: bool, ep_title: &str) -> SandboxCheckResult {
    let dir = sandbox_dir();
    if let Err(err) = ensure_sandbox_project(&dir) {
        return SandboxCheckResult {
            ok: false,
            output: format!("error: {err}\n"),
            error_lines: Vec::new(),
        };
    }

    let main_path = dir.join("src/main.rs");
    let lib_path = dir.join("src/lib.rs");
    let (target_path, other_path, target_flag, cmd_label) = if is_bin {
        (&main_path, &lib_path, "--bin", "cargo run --bin helio-os")
    } else {
        (&lib_path, &main_path, "--lib", "cargo check --lib")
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
    let target_dir = workspace_root().join("target");

    let mut cmd = Command::new("cargo");
    cmd.arg("check")
        .arg("--offline")
        .arg("--manifest-path")
        .arg(&manifest)
        .arg("--target-dir")
        .arg(&target_dir);
    if is_bin {
        cmd.arg(target_flag).arg("helio-os");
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
                log.push_str(&format!(
                    "     Running `target/debug/helio-os` ({ep_title})\n"
                ));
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
