use super::{RunTermination, run_command_with_timeout};
use std::{
    fs, io,
    process::Command,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

pub const COURSE_SLUG: &str = "rust-the-book";
pub const AFTER_LESSON_ID: &str = "rb_s2g04";
const BIN_NAME: &str = "codestep-guessing-game";
const BUILD_TIMEOUT: Duration = Duration::from_secs(20);
const CASE_TIMEOUT: Duration = Duration::from_secs(2);
const MAX_SOURCE_BYTES: usize = 64 * 1024;
const CASES: [(&str, &str); 3] = [
    ("25\n", "Too low"),
    ("50\n", "Correct"),
    ("75\n", "Too high"),
];

pub struct CheckResult {
    pub passed: bool,
    pub message: String,
}

impl CheckResult {
    fn fail(message: impl Into<String>) -> Self {
        Self {
            passed: false,
            message: message.into(),
        }
    }
}

/// Compile the learner's own file once, then run a fresh process for each input.
pub fn check(source: &str, cancel: &AtomicBool) -> CheckResult {
    if source.trim().is_empty() {
        return CheckResult::fail("Write some Rust in main.rs before checking.");
    }
    if source.len() > MAX_SOURCE_BYTES {
        return CheckResult::fail("Keep this exercise under 64 KiB of source code.");
    }
    match check_in_temp_project(source, cancel) {
        Ok(result) => result,
        Err(error) => CheckResult::fail(format!("Could not check your code: {error}")),
    }
}

fn check_in_temp_project(source: &str, cancel: &AtomicBool) -> io::Result<CheckResult> {
    if cancel.load(Ordering::Relaxed) {
        return Ok(CheckResult::fail("Check cancelled."));
    }
    let temp = tempfile::Builder::new()
        .prefix("codestep-guessing-game-")
        .tempdir()?;
    let dir = std::path::absolute(temp.path())?;
    let main = dir.join("main.rs");
    fs::write(&main, source)?;
    let executable = dir.join(format!("{BIN_NAME}{}", std::env::consts::EXE_SUFFIX));
    let mut build = Command::new("rustc");
    build
        .current_dir(&dir)
        .args([
            "--edition=2024",
            "--crate-name",
            "guessing_game",
            "main.rs",
            "-o",
        ])
        .arg(&executable);

    match run_command_with_timeout(build, BUILD_TIMEOUT, cancel, None) {
        Ok((RunTermination::Exited { ok: true, .. }, _, _)) => {}
        Ok((RunTermination::Exited { .. }, _, stderr)) => {
            return Ok(CheckResult::fail(format!(
                "Your code didn't compile.\n\n{stderr}"
            )));
        }
        Ok((RunTermination::Cancelled, _, _)) => return Ok(CheckResult::fail("Check cancelled.")),
        Ok((RunTermination::TimedOut, _, _)) => {
            return Ok(CheckResult::fail("The build timed out."));
        }
        Err(error) => {
            return Ok(CheckResult::fail(format!(
                "{error}\nMake sure the Rust toolchain is installed and rustc is on your PATH."
            )));
        }
    }

    let mut passed = 0;
    let mut feedback = Vec::new();
    for (input, expected) in CASES {
        if cancel.load(Ordering::Relaxed) {
            return Ok(CheckResult::fail("Check cancelled."));
        }
        let mut command = Command::new(&executable);
        command.current_dir(&dir);
        let guess = input.trim();
        match run_command_with_timeout(command, CASE_TIMEOUT, cancel, Some(input)) {
            Ok((RunTermination::Exited { ok: true, .. }, stdout, _))
                if stdout.trim() == expected =>
            {
                passed += 1;
                feedback.push(format!("PASS  {guess} → {expected}"));
            }
            Ok((RunTermination::Exited { ok: true, .. }, stdout, _)) => {
                let shown: String = stdout.trim().chars().take(120).collect();
                feedback.push(format!(
                    "FAIL  {guess}: expected {expected:?}, got {shown:?}"
                ));
            }
            Ok((RunTermination::Exited { code, .. }, _, stderr)) => {
                feedback.push(format!("FAIL  {guess}: exit {code}\n{stderr}"));
            }
            Ok((RunTermination::TimedOut, _, _)) => {
                feedback.push(format!(
                    "FAIL  {guess}: timed out. Read one guess, print the result, and exit."
                ));
            }
            Ok((RunTermination::Cancelled, _, _)) => {
                return Ok(CheckResult::fail("Check cancelled."));
            }
            Err(error) => return Ok(CheckResult::fail(error.to_string())),
        }
    }
    Ok(CheckResult {
        passed: passed == CASES.len(),
        message: format!(
            "{passed}/{} checks passed\n\n{}",
            CASES.len(),
            feedback.join("\n")
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(source: &str) -> CheckResult {
        check(source, &AtomicBool::new(false))
    }

    #[test]
    fn correct_code_can_use_its_own_structure() {
        let result = run(r#"
fn main() {
    let mut buf = String::new();
    std::io::stdin().read_line(&mut buf).unwrap();
    let guess: i32 = buf.trim().parse().unwrap();
    let response = if guess == 50 { "Correct" }
        else if guess > 50 { "Too high" }
        else { "Too low" };
    println!("{response}");
}
"#);
        assert!(result.passed, "{}", result.message);
        assert!(result.message.contains("3/3 checks passed"));
    }

    #[test]
    fn compiling_code_can_fail_the_behavior_checks() {
        let result = run(r#"fn main() { println!("Correct"); }"#);
        assert!(!result.passed);
        assert!(
            result.message.contains("1/3 checks passed"),
            "{}",
            result.message
        );
        assert!(result.message.contains("FAIL  75"));
    }

    #[test]
    fn empty_and_invalid_code_get_actionable_feedback() {
        assert!(run("   ").message.contains("Write some Rust"));
        let result = run("fn main() {");
        assert!(!result.passed);
        assert!(
            result.message.contains("didn't compile"),
            "{}",
            result.message
        );
        assert!(result.message.contains("main.rs"));
    }

    #[test]
    fn long_running_solution_times_out() {
        let result = run(r#"
fn main() {
    let mut buf = String::new();
    std::io::stdin().read_line(&mut buf).unwrap();
    match buf.trim() {
        "25" => std::thread::sleep(std::time::Duration::from_secs(60)),
        "50" => println!("Correct"),
        _ => println!("Too high"),
    }
}
"#);
        assert!(!result.passed);
        assert!(
            result.message.contains("2/3 checks passed"),
            "{}",
            result.message
        );
        assert!(result.message.contains("25: timed out"));
    }

    #[test]
    fn cancelled_check_never_starts_the_build() {
        let result = check("fn main() {}", &AtomicBool::new(true));
        assert!(!result.passed);
        assert_eq!(result.message, "Check cancelled.");
    }
}
