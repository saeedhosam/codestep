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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChallengeKind {
    OneGuess,
    DeskSign,
    TotalMinutes,
    /// A short function exercise with trusted, course-authored Rust test bodies.
    Function {
        support: &'static str,
        cases: &'static [&'static str],
    },
}

const FUNCTION_TEST_MODULE: &str = "__codestep_function_checks";
const MINUTES_TEST_MODULE: &str = "__codestep_total_minutes_checks";

impl ChallengeKind {
    fn test_harness(self) -> Option<(&'static str, usize)> {
        match self {
            Self::TotalMinutes => Some((MINUTES_TEST_MODULE, MINUTE_CASES.len())),
            Self::Function { cases, .. } => Some((FUNCTION_TEST_MODULE, cases.len())),
            Self::DeskSign | Self::OneGuess => None,
        }
    }

    fn wrapped_source(self, source: &str) -> String {
        match self {
            Self::TotalMinutes => total_minutes_test_source(source),
            Self::Function { support, cases } => function_test_source(source, support, cases),
            Self::DeskSign | Self::OneGuess => source.to_owned(),
        }
    }
}

const DESK_SIGN: &str = "Departures desk\nOpen for check-in\n";
const MINUTE_CASES: [(i32, i32, i32); 5] = [
    (1, 15, 75),
    (0, 45, 45),
    (0, 0, 0),
    (2, 0, 120),
    (3, 59, 239),
];

pub struct CheckResult {
    pub passed: bool,
    pub message: String,
    pub comparisons: Vec<Comparison>,
    source_lines: Option<usize>,
}

pub struct Comparison {
    pub case: String,
    pub actual: String,
    pub expected: String,
}

impl CheckResult {
    fn fail(message: impl Into<String>) -> Self {
        Self {
            passed: false,
            message: message.into(),
            comparisons: Vec::new(),
            source_lines: None,
        }
    }

    pub fn diagnostic_location(&self, line: &str) -> Option<(usize, usize)> {
        let source_lines = self.source_lines?;
        let (line, column) = line.trim().strip_prefix("--> main.rs:")?.split_once(':')?;
        let line: usize = line.parse().ok()?;
        let column: usize = column.parse().ok()?;
        (line <= source_lines).then_some((line.checked_sub(1)?, column.checked_sub(1)?))
    }
}

/// Compile the learner's own file once, then run a fresh process for each input.
pub fn check(source: &str, cancel: &AtomicBool) -> CheckResult {
    check_challenge(ChallengeKind::OneGuess, source, cancel)
}

pub fn check_challenge(kind: ChallengeKind, source: &str, cancel: &AtomicBool) -> CheckResult {
    if source.trim().is_empty() {
        return CheckResult::fail("Write some Rust in main.rs before checking.");
    }
    if source.len() > MAX_SOURCE_BYTES {
        return CheckResult::fail("Keep this exercise under 64 KiB of source code.");
    }
    match check_in_temp_project(kind, source, cancel) {
        Ok(result) => result,
        Err(error) => CheckResult::fail(format!("Could not check your code: {error}")),
    }
}

fn check_in_temp_project(
    kind: ChallengeKind,
    source: &str,
    cancel: &AtomicBool,
) -> io::Result<CheckResult> {
    if cancel.load(Ordering::Relaxed) {
        return Ok(CheckResult::fail("Check cancelled."));
    }
    let temp = tempfile::Builder::new()
        .prefix("codestep-guessing-game-")
        .tempdir()?;
    let dir = std::path::absolute(temp.path())?;
    let main = dir.join("main.rs");
    fs::write(&main, kind.wrapped_source(source))?;
    let test_harness = kind.test_harness();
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

    if test_harness.is_some() {
        build.arg("--test");
    }

    match run_command_with_timeout(build, BUILD_TIMEOUT, cancel, None) {
        Ok((RunTermination::Exited { ok: true, .. }, _, _)) => {}
        Ok((RunTermination::Exited { .. }, _, stderr)) => {
            return Ok(CheckResult {
                source_lines: Some(source.split('\n').count()),
                ..CheckResult::fail(format!("Your code didn't compile.\n\n{stderr}"))
            });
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

    if kind != ChallengeKind::OneGuess {
        let mut command = Command::new(&executable);
        command.current_dir(&dir);
        if let Some((module, _)) = test_harness {
            command.arg("--test-threads=1").arg(format!("{module}::"));
        }
        return Ok(
            match run_command_with_timeout(command, CASE_TIMEOUT, cancel, None) {
                Ok((RunTermination::Exited { ok: true, .. }, stdout, _))
                    if kind == ChallengeKind::DeskSign =>
                {
                    desk_sign_result(&stdout)
                }
                Ok((RunTermination::Exited { ok: true, .. }, stdout, _)) => {
                    let count = test_harness.map_or(0, |(_, count)| count);
                    harness_result(count, &stdout)
                }
                Ok((RunTermination::Exited { code, .. }, stdout, stderr)) => {
                    if test_harness.is_some() {
                        CheckResult {
                            comparisons: harness_comparisons(&stdout, kind),
                            ..CheckResult::fail(format!("Some checks failed.\n\n{stdout}{stderr}"))
                        }
                    } else {
                        CheckResult::fail(format!(
                            "Your program exited with code {code}.\n{stderr}"
                        ))
                    }
                }
                Ok((RunTermination::TimedOut, _, _)) => CheckResult::fail(
                    "The program timed out. Make sure it finishes without waiting for input.",
                ),
                Ok((RunTermination::Cancelled, _, _)) => CheckResult::fail("Check cancelled."),
                Err(error) => CheckResult::fail(error.to_string()),
            },
        );
    }

    let mut passed = 0;
    let mut feedback = Vec::new();
    let mut comparisons = Vec::new();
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
                comparisons.push(Comparison {
                    case: format!("Input {guess}"),
                    actual: format!("{shown:?}"),
                    expected: format!("{expected:?}"),
                });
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
        comparisons,
        source_lines: None,
    })
}

fn desk_sign_result(stdout: &str) -> CheckResult {
    let actual = stdout.replace("\r\n", "\n");
    if actual == DESK_SIGN {
        return CheckResult {
            passed: true,
            message: "The desk sign matches both required lines.".into(),
            comparisons: Vec::new(),
            source_lines: None,
        };
    }
    let expected: Vec<_> = DESK_SIGN.split('\n').collect();
    let shown: Vec<_> = actual.split('\n').collect();
    for i in 0..expected.len().max(shown.len()) {
        let expected = expected.get(i).copied();
        let shown = shown.get(i).copied();
        if expected != shown {
            let show = |line: Option<&str>| {
                line.map_or_else(
                    || "<missing>".into(),
                    |line| format!("{:?}", line.chars().take(120).collect::<String>()),
                )
            };
            return CheckResult {
                comparisons: vec![Comparison {
                    case: format!("Output line {}", i + 1),
                    actual: show(shown),
                    expected: show(expected),
                }],
                ..CheckResult::fail(format!(
                    "Line {}: expected {}, got {}. Print exactly the two requested lines.",
                    i + 1,
                    show(expected),
                    show(shown),
                ))
            };
        }
    }
    unreachable!("unequal output must differ on one line")
}

fn harness_result(count: usize, stdout: &str) -> CheckResult {
    let summary = format!("test result: ok. {count} passed;");
    if count > 0 && stdout.lines().any(|line| line.starts_with(&summary)) {
        CheckResult {
            passed: true,
            message: format!("{count}/{count} checks passed"),
            comparisons: Vec::new(),
            source_lines: None,
        }
    } else {
        CheckResult::fail("The program exited before all checks finished.")
    }
}

fn harness_comparisons(stdout: &str, kind: ChallengeKind) -> Vec<Comparison> {
    let Some((module, _)) = kind.test_harness() else {
        return Vec::new();
    };
    let prefix = format!("---- {module}::");
    stdout
        .split(&prefix)
        .skip(1)
        .filter_map(|section| {
            let (name, output) = section.split_once(" stdout ----")?;
            let mut lines = output.lines().map(str::trim_start);
            lines.find(|line| line.starts_with("assertion `left == right` failed"))?;
            let actual = lines.next()?.strip_prefix("left: ")?;
            let expected = lines.next()?.strip_prefix("right: ")?;
            let case = match kind {
                ChallengeKind::TotalMinutes => {
                    MINUTE_CASES.iter().find_map(|(hours, minutes, _)| {
                        (name == format!("input_{hours}h_{minutes}m"))
                            .then(|| format!("Input {hours} hours and {minutes} minutes"))
                    })?
                }
                _ => format!("Case {}", name.strip_prefix("case_")?),
            };
            Some(Comparison {
                case,
                actual: actual.into(),
                expected: expected.into(),
            })
        })
        .collect()
}

fn function_test_source(source: &str, support: &str, cases: &[&str]) -> String {
    use std::fmt::Write as _;

    let mut test_source = format!(
        "{source}\n\n{support}\n\n#[cfg(test)]\nmod {FUNCTION_TEST_MODULE} {{\n    use super::*;\n"
    );
    for (index, case) in cases.iter().enumerate() {
        writeln!(
            test_source,
            "    #[test]\n    fn case_{}() {{\n        {case}\n    }}",
            index + 1,
        )
        .expect("writing to String cannot fail");
    }
    test_source.push_str("}\n");
    test_source
}

fn total_minutes_test_source(source: &str) -> String {
    use std::fmt::Write as _;

    let mut test_source = format!("{source}\n\n#[cfg(test)]\nmod {MINUTES_TEST_MODULE} {{\n");
    for (hours, minutes, expected) in MINUTE_CASES {
        writeln!(
            test_source,
            "    #[test]\n    fn input_{hours}h_{minutes}m() {{\n        let actual: i32 = super::total_minutes({hours}_i32, {minutes}_i32);\n        assert_eq!(actual, {expected}, \"For {hours} hours and {minutes} minutes\");\n    }}"
        )
        .expect("writing to String cannot fail");
    }
    test_source.push_str("}\n");
    test_source
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(source: &str) -> CheckResult {
        check(source, &AtomicBool::new(false))
    }

    #[test]
    fn compiler_locations_only_link_to_the_learner_file() {
        let result = run("fn main() { let n: u32 = \"bad\"; }");
        assert!(
            result
                .message
                .lines()
                .any(|line| result.diagnostic_location(line).is_some())
        );
        assert_eq!(result.diagnostic_location(" --> main.rs:1:4"), Some((0, 3)));
        assert_eq!(result.diagnostic_location(" --> main.rs:2:4"), None);
        assert_eq!(result.diagnostic_location(" --> helper.rs:1:4"), None);
    }

    #[test]
    fn harness_feedback_shows_failed_input_and_both_values() {
        let result = check_challenge(
            ChallengeKind::TotalMinutes,
            "fn total_minutes(_: i32, _: i32) -> i32 { 0 }",
            &AtomicBool::new(false),
        );
        let failed = result
            .comparisons
            .iter()
            .find(|case| case.case == "Input 1 hours and 15 minutes")
            .unwrap();
        assert_eq!(failed.actual, "0");
        assert_eq!(failed.expected, "75");
        assert!(result.message.contains("Some checks failed."));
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
    fn desk_sign_requires_exact_lines_and_accepts_windows_newlines() {
        let ok = check_challenge(
            ChallengeKind::DeskSign,
            r#"fn main() { print!("Departures desk\r\nOpen for check-in\r\n"); }"#,
            &AtomicBool::new(false),
        );
        assert!(ok.passed, "{}", ok.message);

        let extra = desk_sign_result("Departures desk\nOpen for check-in\nextra\n");
        assert!(!extra.passed);
        assert!(extra.message.contains("Line 3"), "{}", extra.message);
        assert!(!desk_sign_result("Departures desk\nOpen for check-in").passed);
    }

    #[test]
    fn minutes_harness_checks_values_without_running_main() {
        let result = check_challenge(
            ChallengeKind::TotalMinutes,
            "fn main() { panic!(\"Do not run main\"); }\nfn total_minutes(h: i32, m: i32) -> i32 { m + 60 * h }",
            &AtomicBool::new(false),
        );
        assert!(result.passed, "{}", result.message);
        assert!(result.message.contains("5/5"));

        let result = check_challenge(
            ChallengeKind::TotalMinutes,
            "fn total_minutes(_: i32, m: i32) -> i32 { m }",
            &AtomicBool::new(false),
        );
        assert!(!result.passed);
        assert!(
            result.message.contains("For 1 hours and 15 minutes"),
            "{}",
            result.message
        );
    }

    #[test]
    fn function_harness_checks_multiple_inputs_without_running_main() {
        let kind = ChallengeKind::Function {
            support: "const SHIFT: i32 = 4;",
            cases: &[
                "assert_eq!(calculate(0), 4);",
                "assert_eq!(calculate(2), 6);",
                "assert_eq!(calculate(-4), 0);",
            ],
        };
        let good = check_challenge(
            kind,
            "fn main() { panic!(\"must not run\"); } fn calculate(input: i32) -> i32 { input + SHIFT }",
            &AtomicBool::new(false),
        );
        assert!(good.passed, "{}", good.message);
        assert!(good.message.contains("3/3 checks passed"));

        let hardcoded = check_challenge(
            kind,
            "fn calculate(_: i32) -> i32 { 4 }",
            &AtomicBool::new(false),
        );
        assert!(!hardcoded.passed, "{}", hardcoded.message);
        assert!(
            hardcoded.message.contains("case_2"),
            "{}",
            hardcoded.message
        );

        let early_exit = check_challenge(
            kind,
            "fn calculate(_: i32) -> i32 { std::process::exit(0); }",
            &AtomicBool::new(false),
        );
        assert!(!early_exit.passed, "{}", early_exit.message);
        assert!(early_exit.message.contains("before all checks"));
    }

    #[test]
    fn cancelled_check_never_starts_the_build() {
        let result = check("fn main() {}", &AtomicBool::new(true));
        assert!(!result.passed);
        assert_eq!(result.message, "Check cancelled.");
    }
}
