use course_validate::{
    CourseBundle, CourseFile, check_cli_lessons, check_gpui_lessons, check_wgpu_lessons,
    validate_bundle,
};
use std::path::{Path, PathBuf};

fn print_help() {
    println!(
        "course-validate — zero-GPUI validator for CodeStep course JSON files

USAGE:
    course-validate [--check-cli] [--check-gpui] [--check-wgpu] <course.json>...
    course-validate [--check-cli] [--check-gpui] [--check-wgpu] (validates all courses/*.json)

FLAGS:
    --check-cli     Compile every rust_cli lesson with `cargo check` in a temp sandbox
    --check-gpui    Compile every rust_gpui lesson with `cargo check` in a temp sandbox
    --check-wgpu    Compile every rust_wgpu lesson with `cargo check` in a temp sandbox
    -h, --help      Print this help message"
    );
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
    let mut check_gpui = false;
    let mut check_wgpu = false;
    let mut paths = Vec::new();
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "-h" | "--help" => {
                print_help();
                return;
            }
            "--check-cli" => check_cli = true,
            "--check-gpui" => check_gpui = true,
            "--check-wgpu" => check_wgpu = true,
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
        let mut compiled_parts = Vec::new();
        let mut compile_err = false;
        if check_cli {
            match check_cli_lessons(&bundle) {
                Ok(n) if n > 0 => compiled_parts.push(format!("{n} CLI lessons compiled")),
                Ok(_) => {}
                Err(err) => {
                    eprintln!("FAIL {}: {err}", path.display());
                    failed = true;
                    compile_err = true;
                }
            }
        }
        if !compile_err && check_gpui {
            match check_gpui_lessons(&bundle) {
                Ok(n) if n > 0 => compiled_parts.push(format!("{n} GPUI lessons compiled")),
                Ok(_) => {}
                Err(err) => {
                    eprintln!("FAIL {}: {err}", path.display());
                    failed = true;
                    compile_err = true;
                }
            }
        }
        if !compile_err && check_wgpu {
            match check_wgpu_lessons(&bundle) {
                Ok(n) if n > 0 => compiled_parts.push(format!("{n} wgpu lessons compiled")),
                Ok(_) => {}
                Err(err) => {
                    eprintln!("FAIL {}: {err}", path.display());
                    failed = true;
                    compile_err = true;
                }
            }
        }
        if !compile_err {
            if compiled_parts.is_empty() {
                println!(
                    "OK   {} ({} chapters, {} lessons)",
                    path.display(),
                    bundle.chapters.len(),
                    bundle.total_lessons()
                );
            } else {
                println!(
                    "OK   {} ({} chapters, {} lessons, {})",
                    path.display(),
                    bundle.chapters.len(),
                    bundle.total_lessons(),
                    compiled_parts.join(", ")
                );
            }
        }
    }

    if failed {
        std::process::exit(1);
    }
}
