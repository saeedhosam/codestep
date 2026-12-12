use super::{RunTermination, run_command_with_timeout};
use std::{
    fs, io,
    path::Path,
    process::Command,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

pub const COURSE_SLUG: &str = "rust-the-book";
pub const AFTER_LESSON_ID: &str = "rb_s2g04";
const BIN_NAME: &str = "codestep-guessing-game";
const BUILD_TIMEOUT: Duration = Duration::from_secs(20);
const CASE_TIMEOUT: Duration = Duration::from_secs(2);
pub const MAX_SOURCE_BYTES: usize = 64 * 1024;
const GUESS_PUBLIC: [(&str, &str); 3] = [
    ("25\n", "Too low"),
    ("50\n", "Correct"),
    ("75\n", "Too high"),
];
const GUESS_HIDDEN: [(&str, &str); 3] = [
    ("49\n", "Too low"),
    ("51\n", "Too high"),
    ("-12\n", "Too low"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChallengeKind {
    OneGuess,
    DeskSign,
    TotalMinutes,
    /// Trusted course-authored Rust bodies. The first is the public sample.
    Function {
        support: &'static str,
        cases: &'static [&'static str],
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckMode {
    Test,
    Submit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HiddenStatus {
    Passed,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublicCase {
    pub label: String,
    pub input: String,
    pub expected: Option<String>,
}

const PUBLIC_TEST_MODULE: &str = "__codestep_public_checks";
const HIDDEN_TEST_MODULE: &str = "__codestep_hidden_checks";
const DESK_SIGN: &str = "Departures desk\nOpen for check-in\n";
const MINUTE_PUBLIC: [(i32, i32, i32); 2] = [(1, 15, 75), (0, 45, 45)];
const MINUTE_HIDDEN: [(i32, i32, i32); 3] = [(0, 0, 0), (2, 0, 120), (3, 59, 239)];

pub fn public_cases(kind: ChallengeKind) -> Vec<PublicCase> {
    match kind {
        ChallengeKind::OneGuess => GUESS_PUBLIC
            .iter()
            .map(|(input, expected)| PublicCase {
                label: format!("Input {}", input.trim_end()),
                input: input.trim_end().to_owned(),
                expected: Some((*expected).into()),
            })
            .collect(),
        ChallengeKind::DeskSign => vec![PublicCase {
            label: "Desk sign".into(),
            input: "No input".into(),
            expected: Some(DESK_SIGN.into()),
        }],
        ChallengeKind::TotalMinutes => MINUTE_PUBLIC
            .iter()
            .map(|(hours, minutes, expected)| PublicCase {
                label: format!("Input {hours} hours and {minutes} minutes"),
                input: format!("{hours}, {minutes}"),
                expected: Some(expected.to_string()),
            })
            .collect(),
        // Function fixtures are Rust statements, not necessarily one assertion;
        // show the self-contained example rather than guessing its parameters.
        ChallengeKind::Function { cases, .. } => cases
            .first()
            .map(|case| {
                let pair = sample_assertion(case);
                PublicCase {
                    label: "Case 1".into(),
                    input: pair.map_or(*case, |(input, _)| input).into(),
                    expected: pair.map(|(_, expected)| expected.into()),
                }
            })
            .into_iter()
            .collect(),
    }
}

// Most simple samples are a two-argument assert_eq!. Split only an entire
// assertion with a single top-level comma; richer fixtures remain Rust code.
fn sample_assertion(case: &str) -> Option<(&str, &str)> {
    let arguments = case
        .trim()
        .strip_prefix("assert_eq!(")?
        .strip_suffix(");")?;
    let mut stack = Vec::new();
    let mut quote = None;
    let mut escaped = false;
    let mut comma = None;
    for (index, character) in arguments.char_indices() {
        if let Some(delimiter) = quote {
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == delimiter {
                quote = None;
            }
        } else {
            match character {
                '"' | '\'' => quote = Some(character),
                '(' => stack.push(')'),
                '[' => stack.push(']'),
                '{' => stack.push('}'),
                ')' | ']' | '}' if stack.pop() != Some(character) => return None,
                ',' if stack.is_empty() && comma.replace(index).is_some() => return None,
                ';' if stack.is_empty() => return None,
                '/' if arguments[index..].starts_with("//")
                    || arguments[index..].starts_with("/*") =>
                {
                    return None;
                }
                _ => {}
            }
        }
    }

    let comma = comma?;
    let (input, expected) = (arguments[..comma].trim(), arguments[comma + 1..].trim());
    (stack.is_empty() && quote.is_none() && !input.is_empty() && !expected.is_empty())
        .then_some((input, expected))
}

pub fn has_hidden_cases(kind: ChallengeKind) -> bool {
    match kind {
        ChallengeKind::OneGuess | ChallengeKind::TotalMinutes => true,
        ChallengeKind::DeskSign => false,
        ChallengeKind::Function { cases, .. } => cases.len() > 1,
    }
}

impl ChallengeKind {
    fn harness_counts(self, mode: CheckMode) -> Option<(usize, usize)> {
        let (public, hidden) = match self {
            Self::TotalMinutes => (MINUTE_PUBLIC.len(), MINUTE_HIDDEN.len()),
            Self::Function { cases, .. } => (cases.len().min(1), cases.len().saturating_sub(1)),
            Self::DeskSign | Self::OneGuess => return None,
        };
        Some((public, if mode == CheckMode::Submit { hidden } else { 0 }))
    }

    fn wrapped_source(self, source: &str, mode: CheckMode) -> String {
        let mut wrapped = source.to_string();
        match self {
            Self::TotalMinutes => {
                append_minute_cases(&mut wrapped, PUBLIC_TEST_MODULE, &MINUTE_PUBLIC);
                if mode == CheckMode::Submit {
                    append_minute_cases(&mut wrapped, HIDDEN_TEST_MODULE, &MINUTE_HIDDEN);
                }
            }
            Self::Function { support, cases } => {
                use std::fmt::Write as _;
                write!(wrapped, "\n\n{support}").expect("writing to String cannot fail");
                let (public, hidden) = cases.split_at(cases.len().min(1));
                append_function_cases(&mut wrapped, PUBLIC_TEST_MODULE, public);
                if mode == CheckMode::Submit && !hidden.is_empty() {
                    append_function_cases(&mut wrapped, HIDDEN_TEST_MODULE, hidden);
                }
            }
            Self::DeskSign | Self::OneGuess => {}
        }
        wrapped
    }
}

pub struct CheckResult {
    /// Whether every check requested by this action passed. Only Submit may
    /// convert that result into persisted challenge completion.
    pub passed: bool,
    pub message: String,
    pub comparisons: Vec<Comparison>,
    pub visible_passed: usize,
    pub visible_total: usize,
    pub hidden: Option<HiddenStatus>,
    pub compiler_diagnostics: Option<String>,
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
            visible_passed: 0,
            visible_total: 0,
            hidden: None,
            compiler_diagnostics: None,
            source_lines: None,
        }
    }

    pub fn diagnostic_location(&self, line: &str) -> Option<(usize, usize)> {
        learner_location(line, self.source_lines?)
    }
}

fn learner_location(line: &str, source_lines: usize) -> Option<(usize, usize)> {
    let (line, column) = line.trim().strip_prefix("--> main.rs:")?.split_once(':')?;
    let line: usize = line.parse().ok()?;
    let column: usize = column.parse().ok()?;
    (line <= source_lines).then_some((line.checked_sub(1)?, column.checked_sub(1)?))
}

/// Full-suite compatibility entry point.
pub fn check(source: &str, cancel: &AtomicBool) -> CheckResult {
    check_challenge(ChallengeKind::OneGuess, source, cancel)
}

pub fn check_challenge(kind: ChallengeKind, source: &str, cancel: &AtomicBool) -> CheckResult {
    check_challenge_for_mode(kind, source, cancel, CheckMode::Submit)
}

pub fn check_challenge_for_mode(
    kind: ChallengeKind,
    source: &str,
    cancel: &AtomicBool,
    mode: CheckMode,
) -> CheckResult {
    if source.trim().is_empty() {
        return CheckResult::fail("Write some Rust in main.rs before checking.");
    }
    if source.len() > MAX_SOURCE_BYTES {
        return CheckResult::fail("Keep this exercise under 64 KiB of source code.");
    }
    match check_in_temp_project(kind, source, cancel, mode) {
        Ok(result) => result,
        Err(error) => CheckResult::fail(format!("Could not check your code: {error}")),
    }
}

fn check_in_temp_project(
    kind: ChallengeKind,
    source: &str,
    cancel: &AtomicBool,
    mode: CheckMode,
) -> io::Result<CheckResult> {
    if cancel.load(Ordering::Relaxed) {
        return Ok(CheckResult::fail("Check cancelled."));
    }
    let temp = tempfile::Builder::new()
        .prefix("codestep-challenge-")
        .tempdir()?;
    let dir = std::path::absolute(temp.path())?;
    fs::write(dir.join("main.rs"), kind.wrapped_source(source, mode))?;
    let harness_counts = kind.harness_counts(mode);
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

    if harness_counts.is_some() {
        build.arg("--test");
    }

    match run_command_with_timeout(build, BUILD_TIMEOUT, cancel, None) {
        Ok((RunTermination::Exited { ok: true, .. }, _, _)) => {}
        Ok((RunTermination::Exited { .. }, _, stderr)) => {
            let source_lines = source.split('\n').count();
            let redacted = harness_counts.is_some_and(|(_, hidden)| hidden > 0);
            let diagnostics = if redacted {
                // Compiler diagnostics can quote generated fixtures. Retain
                // only coordinates in learner code, not snippets or messages.
                stderr
                    .lines()
                    .filter_map(|line| {
                        learner_location(line, source_lines)
                            .map(|(row, col)| format!(" --> main.rs:{}:{}", row + 1, col + 1))
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            } else {
                stderr
            };
            let mut result = CheckResult::fail(if redacted {
                "Your code didn't compile. Run Test for visible compiler details."
            } else {
                "Your code didn't compile."
            });
            if !diagnostics.is_empty() {
                result.message.push_str("\n\n");
                result.message.push_str(&diagnostics);
                result.compiler_diagnostics = Some(diagnostics);
            }
            result.source_lines = Some(source_lines);
            return Ok(result);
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

    let mut result = if let Some((public_count, _)) = harness_counts {
        run_visible_harness(&executable, &dir, kind, public_count, cancel)
    } else if kind == ChallengeKind::OneGuess {
        run_visible_guesses(&executable, &dir, cancel)
    } else {
        let mut command = Command::new(&executable);
        command.current_dir(&dir);
        match run_command_with_timeout(command, CASE_TIMEOUT, cancel, None) {
            Ok((RunTermination::Exited { ok: true, .. }, stdout, _)) => desk_sign_result(&stdout),
            Ok((RunTermination::Exited { code, .. }, _, stderr)) => {
                CheckResult::fail(format!("Your program exited with code {code}.\n{stderr}"))
            }
            Ok((RunTermination::TimedOut, _, _)) => CheckResult::fail(
                "The program timed out. Make sure it finishes without waiting for input.",
            ),
            Ok((RunTermination::Cancelled, _, _)) => CheckResult::fail("Check cancelled."),
            Err(error) => CheckResult::fail(error.to_string()),
        }
    };

    if cancel.load(Ordering::Relaxed) {
        return Ok(CheckResult::fail("Check cancelled."));
    }

    if mode == CheckMode::Submit && has_hidden_cases(kind) {
        let hidden_passed = if let Some((_, count)) = harness_counts {
            let mut command = Command::new(&executable);
            command
                .current_dir(&dir)
                .arg("--test-threads=1")
                .arg(format!("{HIDDEN_TEST_MODULE}::"));
            matches!(run_command_with_timeout(command, CASE_TIMEOUT, cancel, None),
                Ok((RunTermination::Exited { ok: true, .. }, stdout, _)) if harness_passed(count, &stdout))
        } else {
            // Check every hidden input without transferring any of these
            // results or diagnostic payloads to the UI.
            let mut all = true;
            for (input, expected) in GUESS_HIDDEN {
                if cancel.load(Ordering::Relaxed) {
                    return Ok(CheckResult::fail("Check cancelled."));
                }
                let mut command = Command::new(&executable);
                command.current_dir(&dir);
                all &= matches!(
                    run_command_with_timeout(command, CASE_TIMEOUT, cancel, Some(input)),
                    Ok((RunTermination::Exited { ok: true, .. }, stdout, _)) if stdout.trim() == expected
                );
            }
            all
        };
        if cancel.load(Ordering::Relaxed) {
            return Ok(CheckResult::fail("Check cancelled."));
        }
        result.hidden = Some(if hidden_passed {
            HiddenStatus::Passed
        } else {
            HiddenStatus::Failed
        });
        result.passed &= hidden_passed;
    }
    Ok(result)
}

fn run_visible_guesses(executable: &Path, dir: &Path, cancel: &AtomicBool) -> CheckResult {
    let mut passed = 0;
    let mut feedback = Vec::new();
    let mut comparisons = Vec::new();
    for (input, expected) in GUESS_PUBLIC {
        if cancel.load(Ordering::Relaxed) {
            return CheckResult::fail("Check cancelled.");
        }
        let mut command = Command::new(executable);
        command.current_dir(dir);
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
                feedback.push(format!("FAIL  {guess}: exit {code}\n{stderr}"))
            }
            Ok((RunTermination::TimedOut, _, _)) => feedback.push(format!(
                "FAIL  {guess}: timed out. Read one guess, print the result, and exit."
            )),
            Ok((RunTermination::Cancelled, _, _)) => return CheckResult::fail("Check cancelled."),
            Err(error) => return CheckResult::fail(error.to_string()),
        }
    }
    CheckResult {
        passed: passed == GUESS_PUBLIC.len(),
        comparisons,
        visible_passed: passed,
        visible_total: GUESS_PUBLIC.len(),
        ..CheckResult::fail(format!(
            "{passed}/{} checks passed\n\n{}",
            GUESS_PUBLIC.len(),
            feedback.join("\n")
        ))
    }
}

fn run_visible_harness(
    executable: &Path,
    dir: &Path,
    kind: ChallengeKind,
    count: usize,
    cancel: &AtomicBool,
) -> CheckResult {
    let mut command = Command::new(executable);
    command
        .current_dir(dir)
        .arg("--test-threads=1")
        .arg(format!("{PUBLIC_TEST_MODULE}::"));
    let mut result = match run_command_with_timeout(command, CASE_TIMEOUT, cancel, None) {
        Ok((RunTermination::Exited { ok: true, .. }, stdout, _))
            if harness_passed(count, &stdout) =>
        {
            CheckResult {
                passed: true,
                visible_passed: count,
                ..CheckResult::fail(format!("{count}/{count} checks passed"))
            }
        }
        Ok((RunTermination::Exited { ok: true, .. }, _, _)) => {
            CheckResult::fail("The program exited before all checks finished.")
        }
        Ok((RunTermination::Exited { .. }, stdout, stderr)) => CheckResult {
            visible_passed: stdout
                .lines()
                .filter(|line| {
                    line.starts_with(&format!("test {PUBLIC_TEST_MODULE}::"))
                        && line.ends_with(" ... ok")
                })
                .count()
                .min(count),
            comparisons: harness_comparisons(&stdout, kind),
            ..CheckResult::fail(format!(
                "Some checks failed.\n\n{}{stderr}",
                stdout
                    .lines()
                    .filter(|line| !line.starts_with("test result:"))
                    .collect::<Vec<_>>()
                    .join("\n")
            ))
        },
        Ok((RunTermination::TimedOut, _, _)) => CheckResult::fail(
            "The program timed out. Make sure it finishes without waiting for input.",
        ),
        Ok((RunTermination::Cancelled, _, _)) => return CheckResult::fail("Check cancelled."),
        Err(error) => CheckResult::fail(error.to_string()),
    };
    result.visible_total = count;
    result
}

fn harness_passed(count: usize, stdout: &str) -> bool {
    let summary = format!("test result: ok. {count} passed;");
    count > 0 && stdout.lines().any(|line| line.starts_with(&summary))
}

fn desk_sign_result(stdout: &str) -> CheckResult {
    let actual = stdout.replace("\r\n", "\n");
    if actual == DESK_SIGN {
        return CheckResult {
            passed: true,
            visible_passed: 1,
            visible_total: 1,
            ..CheckResult::fail("The desk sign matches both required lines.")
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
                visible_total: 1,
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

fn harness_comparisons(stdout: &str, kind: ChallengeKind) -> Vec<Comparison> {
    let prefix = format!("---- {PUBLIC_TEST_MODULE}::");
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
                    MINUTE_PUBLIC.iter().find_map(|(hours, minutes, _)| {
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

fn append_function_cases(source: &mut String, module: &str, cases: &[&str]) {
    use std::fmt::Write as _;

    write!(
        source,
        "\n\n#[cfg(test)]\nmod {module} {{\n    use super::*;\n"
    )
    .expect("writing to String cannot fail");
    for (index, case) in cases.iter().enumerate() {
        writeln!(
            source,
            "    #[test]\n    fn case_{}() {{\n        {case}\n    }}",
            index + 1,
        )
        .expect("writing to String cannot fail");
    }
    source.push_str("}\n");
}

fn append_minute_cases(source: &mut String, module: &str, cases: &[(i32, i32, i32)]) {
    use std::fmt::Write as _;

    write!(source, "\n\n#[cfg(test)]\nmod {module} {{\n").expect("writing to String cannot fail");
    for (hours, minutes, expected) in cases {
        writeln!(
            source,
            "    #[test]\n    fn input_{hours}h_{minutes}m() {{\n        let actual: i32 = super::total_minutes({hours}_i32, {minutes}_i32);\n        assert_eq!(actual, {expected}, \"For {hours} hours and {minutes} minutes\");\n    }}"
        )
        .expect("writing to String cannot fail");
    }
    source.push_str("}\n");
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
        assert_eq!((result.visible_passed, result.visible_total), (2, 2));
        assert_eq!(result.hidden, Some(HiddenStatus::Passed));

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
        assert_eq!((good.visible_passed, good.visible_total), (1, 1));
        assert_eq!(good.hidden, Some(HiddenStatus::Passed));

        let hardcoded = check_challenge(
            kind,
            "fn calculate(_: i32) -> i32 { 4 }",
            &AtomicBool::new(false),
        );
        assert!(!hardcoded.passed, "{}", hardcoded.message);
        assert_eq!(hardcoded.hidden, Some(HiddenStatus::Failed));
        assert_eq!((hardcoded.visible_passed, hardcoded.visible_total), (1, 1));
        assert!(hardcoded.comparisons.is_empty());
        assert!(!hardcoded.message.contains(HIDDEN_TEST_MODULE));

        let early_exit = check_challenge(
            kind,
            "fn calculate(_: i32) -> i32 { std::process::exit(0); }",
            &AtomicBool::new(false),
        );
        assert!(!early_exit.passed, "{}", early_exit.message);
        assert!(early_exit.message.contains("before all checks"));
    }

    #[test]
    fn example_display_splits_only_simple_assertions() {
        assert_eq!(
            sample_assertion(r#"assert_eq!(label("a,b", &[4, 5]), Some('x'));"#),
            Some((r#"label("a,b", &[4, 5])"#, "Some('x')"))
        );
        assert_eq!(
            sample_assertion("assert_eq!(map([1, 2]), [6, 7]);"),
            Some(("map([1, 2])", "[6, 7]"))
        );
        assert_eq!(
            sample_assertion("assert_eq!(f(1), 2); assert_eq!(f(3), 4);"),
            None
        );
        assert_eq!(sample_assertion(r#"assert_eq!(f(1), 2, "sample");"#), None);
        assert_eq!(
            sample_assertion("let value = f(3); assert_eq!(value, 4);"),
            None
        );
    }

    #[test]
    fn test_compiles_and_executes_only_the_public_fixture() {
        let kind = ChallengeKind::Function {
            support: "",
            cases: &[
                "assert_eq!(check_value(2), 4);",
                r#"compile_error!("PRIVATE_FIXTURE_DIAGNOSTIC");"#,
            ],
        };
        let code = "fn check_value(x: i32) -> i32 { x * 2 }";
        let cancel = AtomicBool::new(false);
        let test = check_challenge_for_mode(kind, code, &cancel, CheckMode::Test);
        assert!(test.passed, "{}", test.message);
        assert_eq!(test.visible_passed, 1);
        assert_eq!(test.hidden, None);

        let submit = check_challenge_for_mode(kind, code, &cancel, CheckMode::Submit);
        assert!(!submit.passed);
        assert!(!submit.message.contains("PRIVATE_FIXTURE_DIAGNOSTIC"));
        assert!(submit.comparisons.is_empty());
        assert!(
            submit
                .compiler_diagnostics
                .as_deref()
                .is_none_or(|text| !text.contains("PRIVATE_FIXTURE_DIAGNOSTIC"))
        );
    }

    #[test]
    fn submit_hides_private_panic_output_and_reports_only_aggregate() {
        let kind = ChallengeKind::Function {
            support: "",
            cases: &[
                "assert_eq!(check_value(2), 4);",
                "assert_eq!(check_value(98031), 196062);",
            ],
        };
        let code = r#"fn check_value(x: i32) -> i32 {
            assert!(x <= 10, "PRIVATE_ACTUAL_{x}");
            x * 2
        }"#;
        let cancel = AtomicBool::new(false);
        let examples = public_cases(kind);
        assert_eq!(examples.len(), 1);
        assert!(!examples[0].input.contains("98031"));
        let test = check_challenge_for_mode(kind, code, &cancel, CheckMode::Test);
        assert!(test.passed);
        assert_eq!(test.hidden, None);

        let submit = check_challenge_for_mode(kind, code, &cancel, CheckMode::Submit);
        assert!(!submit.passed);
        assert_eq!(submit.visible_passed, 1);
        assert_eq!(submit.hidden, Some(HiddenStatus::Failed));
        assert!(!submit.message.contains("PRIVATE_ACTUAL"));
        assert!(!submit.message.contains("98031"));
        assert!(!submit.message.contains("196062"));
        assert!(submit.comparisons.is_empty());
    }

    #[test]
    fn public_failure_on_submit_has_example_values_but_no_hidden_details() {
        let kind = ChallengeKind::Function {
            support: "",
            cases: &[
                "assert_eq!(check_value(2), 4);",
                "assert_eq!(check_value(98765), 197530);",
            ],
        };
        let result = check_challenge_for_mode(
            kind,
            "fn check_value(_: i32) -> i32 { 3 }",
            &AtomicBool::new(false),
            CheckMode::Submit,
        );
        assert!(!result.passed);
        assert_eq!(result.hidden, Some(HiddenStatus::Failed));
        assert_eq!(result.comparisons.len(), 1);
        assert_eq!(result.comparisons[0].case, "Case 1");
        assert_eq!(result.comparisons[0].actual, "3");
        assert_eq!(result.comparisons[0].expected, "4");
        for private in ["98765", "197530", HIDDEN_TEST_MODULE, "filtered out"] {
            assert!(!result.message.contains(private), "leaked {private}");
        }
    }

    #[test]
    fn legacy_checks_separate_sample_and_hidden_behavior() {
        let cancel = AtomicBool::new(false);
        let sample_specific = r#"fn main() {
            let mut line = String::new();
            std::io::stdin().read_line(&mut line).unwrap();
            match line.trim() {
                "25" => println!("Too low"),
                "50" => println!("Correct"),
                "75" => println!("Too high"),
                other => panic!("PRIVATE_INPUT_{other}"),
            }
        }"#;
        let test = check_challenge_for_mode(
            ChallengeKind::OneGuess,
            sample_specific,
            &cancel,
            CheckMode::Test,
        );
        assert!(test.passed);
        assert_eq!(test.hidden, None);
        let submit = check_challenge_for_mode(
            ChallengeKind::OneGuess,
            sample_specific,
            &cancel,
            CheckMode::Submit,
        );
        assert!(!submit.passed);
        assert_eq!(submit.hidden, Some(HiddenStatus::Failed));
        assert!(!submit.message.contains("PRIVATE_INPUT"));

        let fixed = r#"fn main() { println!("Departures desk\nOpen for check-in"); }"#;
        assert!(!has_hidden_cases(ChallengeKind::DeskSign));
        for mode in [CheckMode::Test, CheckMode::Submit] {
            let result = check_challenge_for_mode(ChallengeKind::DeskSign, fixed, &cancel, mode);
            assert!(result.passed);
            assert_eq!((result.visible_passed, result.visible_total), (1, 1));
            assert_eq!(result.hidden, None);
        }
    }

    #[test]
    fn cancelled_check_never_starts_the_build() {
        let result = check("fn main() {}", &AtomicBool::new(true));
        assert!(!result.passed);
        assert_eq!(result.message, "Check cancelled.");
    }
}
