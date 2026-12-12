//! Transfer challenges for Chapters 11–16 of the Rust Book.

use super::{ChallengeKind, ChallengeSpec};

pub(super) static MIDDLE_PRACTICE: &[ChallengeSpec] = &[
    practice!(
        "rb_c11e01_practice",
        "rb_c11e01",
        r###"Catch a broken distance function"###,
        "Write an assertion in check_distance.",
        rules["The provided distance function should return the nonnegative distance between two i32 positions.", "Check a pair with the larger position first.", "The checker supplies both correct and faulty implementations."],
        example(
            "Positions 9 and 4",
            "A distance of 5 passes. A result of -5 fails."
        ),
        r###"Try a pair where reversing the arguments would make subtraction give the wrong sign."###,
        r###"fn check_distance(distance: fn(i32, i32) -> i32) {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn check_distance(distance: fn(i32, i32) -> i32) {
    assert_eq!(distance(9, 4), 5);
}
"###,
        [
            r####"// Observe which input order the learner actually checks.
thread_local! { static SAW_DESCENDING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
check_distance(|a, b| {
    if a > b { SAW_DESCENDING.set(true); }
    (a - b).abs()
});
assert!(SAW_DESCENDING.get(), "check at least one pair with the larger position first");
assert!(std::panic::catch_unwind(|| check_distance(|_, _| 0)).is_err());"####,
            r####"// Doubling a correct distance is still wrong for unequal positions.
    assert!(std::panic::catch_unwind(|| check_distance(|a, b| 2 * (a - b).abs())).is_err());"####,
            r###"assert!(std::panic::catch_unwind(|| check_distance(|a, b| b - a)).is_err());"###,
            r###"assert!(std::panic::catch_unwind(|| check_distance(|a, b| (a - b).abs() + 1)).is_err());"###,
        ],
    ),
    practice!(
        "rb_c11e01_rectangle_practice",
        "rb_c11e01_rectangle",
        r###"Test an edge that just fits"###,
        "Test the rule that a parcel fits when its width and height are each no larger than the locker.",
        rules["Your check must accept both a smaller parcel and an exact fit, and reject a parcel taller than the locker even if narrower.", "The checker passes alternate implementations of fits; write assertions that catch their faults."],
        example(
            "An exact fit: parcel 3 × 4, locker 3 × 4",
            "The correct fit function accepts it; the check rejects a function that requires spare room."
        ),
        r###"Choose a fixed locker, then vary one boundary condition per assert! call."###,
        r###"fn check_fit(fits: fn((u32, u32), (u32, u32)) -> bool) {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn check_fit(fits: fn((u32, u32), (u32, u32)) -> bool) {
    assert!(fits((4, 3), (8, 6)));
    assert!(fits((8, 6), (8, 6)));
    assert!(!fits((4, 7), (8, 6)));
}
"###,
        [
            r####"// An exact fit should pass, so reject an implementation requiring spare room.
check_fit(|(w, h), (x, y)| w <= x && h <= y);
assert!(std::panic::catch_unwind(|| check_fit(|(w, h), (x, y)| w < x && h < y)).is_err());"####,
            r####"// Ignoring height would misclassify some oversized parcels.
    assert!(std::panic::catch_unwind(|| check_fit(|(w, _), (x, _)| w <= x)).is_err());"####,
            r####"// A narrower parcel that is too tall must not pass.
    assert!(std::panic::catch_unwind(|| check_fit(|(w, h), (x, y)| w <= x && (h <= y || w < x))).is_err());"####,
            r###"assert!(std::panic::catch_unwind(|| check_fit(|(w, h), (x, y)| w == x && h == y)).is_err());"###,
        ],
    ),
    practice!(
        "rb_c11e01_equality_practice",
        "rb_c11e01_equality",
        r###"Assert a rollover"###,
        "Test a supplied next_hour function.",
        rules["It should advance one hour in 24-hour time, wrapping hour 23 to 0.", "Check hour 23 and at least one ordinary hour."],
        example("Hour 23", "The next hour must be 0."),
        r###"Use assert_eq! with the exact hour you expect for each input rather than a range check."###,
        r###"fn check_clock(next_hour: fn(u8) -> u8) {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn check_clock(next_hour: fn(u8) -> u8) {
    assert_eq!(next_hour(23), 0);
    assert_eq!(next_hour(12), 13);
}
"###,
        [
            r####"// A function that never wraps must fail the check at midnight.
check_clock(|n| (n + 1) % 24);
assert!(std::panic::catch_unwind(|| check_clock(|n| n + 1)).is_err());"####,
            r####"assert!(std::panic::catch_unwind(|| check_clock(|n| (n + 2) % 24)).is_err());"####,
            r###"assert!(std::panic::catch_unwind(|| check_clock(|_| 0)).is_err());"###,
            r###"assert!(std::panic::catch_unwind(|| check_clock(|n| n)).is_err());"###,
        ],
    ),
    practice!(
        "rb_c11e01_message_practice",
        "rb_c11e01_message",
        r###"Make a failed test explain itself"###,
        "Assert that the output contains the expected reference.",
        rules["On failure, the panic message must include both the complete output and the missing reference so a reader can diagnose the mismatch."],
        example(
            "Output \"Loaded FO-14.\", reference \"FO-14\"",
            "The assertion passes."
        ),
        r###"What would you need to see in a test failure to tell whether the reference or the output is wrong?"###,
        r###"fn check_reference(output: &str, reference: &str) {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn check_reference(output: &str, reference: &str) {
    assert!(
        output.contains(reference),
        "Missing {reference} in output: {output}"
    );
}
"###,
        [
            r####"check_reference("Loaded FO-14.", "FO-14");
assert!(std::panic::catch_unwind(|| check_reference("Loaded ZX-8.", "FO-14")).is_err());"####,
            r###"check_reference("OK", "OK");"###,
            r####"assert!(std::panic::catch_unwind(|| check_reference("", "V1")).is_err());"####,
            r###"let err = std::panic::catch_unwind(|| check_reference("loading AB4 failed", "ZX9")).unwrap_err();
        let msg = err
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| err.downcast_ref::<&str>().copied())
            .unwrap();
        assert!(msg.contains("loading AB4 failed") && msg.contains("ZX9"));"###,
        ],
    ),
    practice!(
        "rb_c11e01_panic_practice",
        "rb_c11e01_panic",
        r###"Verify the panic was intentional"###,
        "Write a check for a supplied reserve function.",
        rules["Reserving zero seats must panic and the panic message must contain \"positive\".", "If reserve returns normally or panics for a different reason, your check must fail.", "This exercise injects the function, so use catch_unwind to inspect the panic rather than marking the check #[should_panic]."],
        example(
            "reserve(0) panics with \"seat count must be positive\"",
            "The check passes."
        ),
        r###"catch_unwind returns Err when the closure panics. Pass a reference to that error into panic_message to inspect its text."###,
        r###"fn panic_message(error: &Box<dyn std::any::Any + Send>) -> &str {
    error
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| error.downcast_ref::<&str>().copied())
        .unwrap_or("")
}

fn check_zero(reserve: fn(u32)) {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn panic_message(error: &Box<dyn std::any::Any + Send>) -> &str {
    error
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| error.downcast_ref::<&str>().copied())
        .unwrap_or("")
}

fn check_zero(reserve: fn(u32)) {
    let err = std::panic::catch_unwind(|| reserve(0)).expect_err("zero did not panic");
    assert!(panic_message(&err).contains("positive"));
}
"###,
        [
            r####"check_zero(|n| assert!(n > 0, "seat count must be positive"));
    assert!(std::panic::catch_unwind(|| check_zero(|_| {})).is_err());"####,
            r###"check_zero(|n| if n == 0 { panic!("count must be positive"); });"###,
            r####"// A differently worded panic still qualifies if it includes the promised word.
    check_zero(|n| if n == 0 { panic!("must be positive: {n}"); });"####,
            r###"assert!(std::panic::catch_unwind(|| check_zero(|_| panic!("database unavailable"))).is_err());"###,
        ],
    ),
    practice!(
        "rb_c11e01_result_practice",
        "rb_c11e01_result",
        r###"Use Result for a non-panicking check"###,
        "Verify that a receipt has the expected total.",
        rules["Return Ok(()) if both match, and Err with a message naming both values if they differ.", "Do not panic."],
        example("check_total(53, 53)", "Ok(())"),
        r###"Think of the error text as the diagnostic a caller can show without crashing."###,
        r###"fn check_total(actual: u32, expected: u32) -> Result<(), String> {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn check_total(actual: u32, expected: u32) -> Result<(), String> {
    if actual == expected {
        Ok(())
    } else {
        Err(format!("expected {expected}, got {actual}"))
    }
}
"###,
        [
            r###"assert_eq!(check_total(53, 53), Ok(()));"###,
            r###"assert_eq!(check_total(0, 0), Ok(()));"###,
            r###"let err = check_total(12, 366).unwrap_err();
        assert!(err.contains("12") && err.contains("366"));"###,
            r###"let err = check_total(90, 45).unwrap_err();
        assert!(err.contains("90") && err.contains("45"));"###,
        ],
    ),
    practice!(
        "rb_c11e02_selection_practice",
        "rb_c11e02_selection",
        r###"Select a small test run"###,
        "Implement the selection logic for a tiny test launcher.",
        rules["Each entry is (name, ignored).", "Keep entries whose name contains the filter, and run ignored entries only when include_ignored is true.", "Return names in input order.", "An empty filter matches all names."],
        example(
            "Filter \"queue\" with queue::push active and queue::pop ignored. Exclude ignored tests.",
            "[\"queue::push\"]"
        ),
        r###"Check both conditions separately: the name must contain filter, and either !ignored or include_ignored must hold."###,
        r###"fn select_tests<'a>(
    tests: &[(&'a str, bool)],
    filter: &str,
    include_ignored: bool,
) -> Vec<&'a str> {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn select_tests<'a>(
    tests: &[(&'a str, bool)],
    filter: &str,
    include_ignored: bool,
) -> Vec<&'a str> {
    tests
        .iter()
        .filter_map(|&(name, ignored)| {
            (name.contains(filter) && (!ignored || include_ignored)).then_some(name)
        })
        .collect()
}
"###,
        [
            r###"assert_eq!(
            select_tests(
                &[
                    ("queue::push", false),
                    ("queue::pop", true),
                    ("cache::read", false),
                ],
                "queue",
                false,
            ),
            ["queue::push"]
        );"###,
            r###"assert_eq!(
            select_tests(
                &[("beta", true), ("alpha", false), ("quiet", true)],
                "",
                true,
            ),
            ["beta", "alpha", "quiet"]
        );"###,
            r###"assert_eq!(
            select_tests(&[("beta", true), ("alpha", false)], "", false),
            ["alpha"]
        );"###,
            r###"assert!(select_tests(&[("zip", false)], "missing", true).is_empty());"###,
            r###"assert!(select_tests(&[], "alpha", true).is_empty());"###,
        ],
    ),
    practice!(
        "rb_c11e03_practice",
        "rb_c11e03",
        r###"Separate an internal rule from public behavior"###,
        "Inside fares, implement a private subtotal that multiplies price by unit count, and a public billed function that adds the service fee only for a nonempty order.",
        rules["The provided inner check calls subtotal; the outside checker calls billed.", "Inputs and totals fit in u32."],
        example("fares::billed(4, 12, 7)", "55"),
        r###"Keep subtotal private to fares, call it from billed when units > 0, and return 0 when units == 0."###,
        r###"mod fares {
    fn subtotal(units: u32, price: u32) -> u32 {
        todo!()
    }

    pub fn billed(units: u32, price: u32, fee: u32) -> u32 {
        todo!()
    }

    #[cfg(test)]
    pub fn check_private() {
        assert_eq!(subtotal(3, 9), 27);
        assert_eq!(subtotal(0, 18), 0);
    }
}
"###,
        "",
        r###"mod fares {
    fn subtotal(units: u32, price: u32) -> u32 {
        units * price
    }

    pub fn billed(units: u32, price: u32, fee: u32) -> u32 {
        if units == 0 {
            0
        } else {
            subtotal(units, price) + fee
        }
    }

    #[cfg(test)]
    pub fn check_private() {
        assert_eq!(subtotal(3, 9), 27);
        assert_eq!(subtotal(0, 18), 0);
    }
}
"###,
        [
            r###"assert_eq!(fares::billed(4, 12, 7), 55);"###,
            r###"assert_eq!(fares::billed(0, 500, 13), 0);"###,
            r###"assert_eq!(fares::billed(2, 0, 5), 5);"###,
            r###"fares::check_private();"###,
        ],
    ),
    practice!(
        "rb_c12e01_practice",
        "rb_c12e01",
        r###"Parse a borrowed CLI request"###,
        "Parse the program name followed by exactly a nonempty search term and nonempty filename.",
        rules["Return both from the original argument slice.", "Reject extra arguments, missing values, and empty term or filename."],
        example(
            "parse_args(&[\"search\", \"word\", \"notes.txt\"])",
            "Ok((\"word\", \"notes.txt\"))"
        ),
        r###"The executable name occupies the first slot. Match on the slice length before borrowing its arguments."###,
        r###"fn parse_args<'a>(args: &'a [&str]) -> Result<(&'a str, &'a str), &'static str> {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn parse_args<'a>(args: &'a [&str]) -> Result<(&'a str, &'a str), &'static str> {
    match args {
        [_, query, path] if !query.is_empty() && !path.is_empty() => Ok((query, path)),
        _ => Err("expected: search TERM FILE"),
    }
}
"###,
        [
            r###"assert_eq!(parse_args(&["search", "word", "notes.txt"]), Ok(("word", "notes.txt")));"###,
            r###"assert!(parse_args(&[]).is_err());
        assert!(parse_args(&["search", "word"]).is_err());"###,
            r###"assert!(parse_args(&["search", "word", "file", "extra"]).is_err());"###,
            r###"assert!(parse_args(&["search", "", "file"]).is_err());
        assert!(parse_args(&["search", "word", ""]).is_err());"###,
        ],
    ),
    practice!(
        "rb_c12e02_practice",
        "rb_c12e02",
        r###"Count nonblank lines in a file"###,
        "Read a UTF-8 text file at the given path and count its nonblank lines.",
        rules["A line containing only whitespace is blank.", "Return file or UTF-8 errors to the caller instead of panicking."],
        example("File containing \"first\\r\\n \\t\\r\\nlast\\n\"", "Ok(2)"),
        r###"read_to_string can return an io::Error. Use ? before processing lines."###,
        r###"fn count_nonblank(path: &std::path::Path) -> std::io::Result<usize> {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn count_nonblank(path: &std::path::Path) -> std::io::Result<usize> {
    let text = std::fs::read_to_string(path)?;
    Ok(text.lines().filter(|line| !line.trim().is_empty()).count())
}
"###,
        [
            r###"let p = std::path::Path::new("codestep_c12e02_mixed.txt");
        std::fs::write(p, "first\r\n \t\r\nlast\n").unwrap();
        let res = count_nonblank(p);
        assert_eq!(res.unwrap(), 2);"###,
            r###"let p = std::path::Path::new("codestep_c12e02_blank.txt");
        std::fs::write(p, "\n\t \n").unwrap();
        let res = count_nonblank(p);
        assert_eq!(res.unwrap(), 0);"###,
            r###"let p = std::path::Path::new("codestep_c12e02_missing.txt");
        assert_eq!(count_nonblank(p).unwrap_err().kind(), std::io::ErrorKind::NotFound);"###,
            r###"let p = std::path::Path::new("codestep_c12e02_invalid.txt");
        std::fs::write(p, [255]).unwrap();
        let res = count_nonblank(p);
        assert_eq!(res.unwrap_err().kind(), std::io::ErrorKind::InvalidData);"###,
        ],
    ),
    practice!(
        "rb_c12e03_practice",
        "rb_c12e03",
        r###"Validate configuration before doing I/O"###,
        "Construct CheckConfig only for a nonblank path and a positive limit.",
        rules["Validate the path first, then parse and validate the limit.", "Return exactly \"missing path\" or \"invalid limit\" for the respective failures.", "Preserve the supplied path unchanged when returning a valid config."],
        example(
            "build_config(\"report.txt\", \"5\")",
            "Ok(CheckConfig { path: \"report.txt\".into(), limit: 5 })"
        ),
        r###"Keep this a pure constructor. Use parse::<usize>() and turn its error into the configuration message."###,
        r###"#[derive(Debug, PartialEq)]
struct CheckConfig {
    path: String,
    limit: usize,
}

fn build_config(path: &str, limit: &str) -> Result<CheckConfig, &'static str> {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"#[derive(Debug, PartialEq)]
struct CheckConfig {
    path: String,
    limit: usize,
}

fn build_config(path: &str, limit: &str) -> Result<CheckConfig, &'static str> {
    if path.trim().is_empty() {
        return Err("missing path");
    }
    let limit = limit.parse::<usize>().map_err(|_| "invalid limit")?;
    if limit == 0 {
        return Err("invalid limit");
    }
    Ok(CheckConfig {
        path: path.to_owned(),
        limit,
    })
}
"###,
        [
            r###"assert_eq!(
            build_config("report.txt", "5"),
            Ok(CheckConfig {
                path: "report.txt".into(),
                limit: 5,
            })
        );"###,
            r###"assert_eq!(build_config("\t", "bad"), Err("missing path"));"###,
            r###"assert_eq!(build_config("foo", "0"), Err("invalid limit"));
        assert_eq!(build_config("foo", "-2"), Err("invalid limit"));"###,
            r###"assert_eq!(
            build_config("  report.txt", "123"),
            Ok(CheckConfig {
                path: "  report.txt".into(),
                limit: 123,
            })
        );"###,
        ],
    ),
    practice!(
        "rb_c12e04_practice",
        "rb_c12e04",
        r###"Search with exact line numbers"###,
        "First think of a test where a matching line follows a blank one.",
        rules["Then implement a case-sensitive search that returns each matching line and its 1-based line number.", "Keep duplicate matches and their order.", "An empty query returns no matches."],
        example(
            "find_lines(\"map\", \"map\\n\\nMAP\\nmap of routes\")",
            "[(1, \"map\"), (4, \"map of routes\")]"
        ),
        r###"The counter needs to see every line, including ones you later discard."###,
        r###"fn find_lines<'a>(query: &str, contents: &'a str) -> Vec<(usize, &'a str)> {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn find_lines<'a>(query: &str, contents: &'a str) -> Vec<(usize, &'a str)> {
    if query.is_empty() {
        return vec![];
    }
    contents
        .lines()
        .enumerate()
        .filter_map(|(index, line)| line.contains(query).then_some((index + 1, line)))
        .collect()
}
"###,
        [
            r###"assert_eq!(
            find_lines("map", "map\n\nMAP\nmap of routes"),
            [(1, "map"), (4, "map of routes")]
        );"###,
            r###"assert_eq!(find_lines("a", "\r\na\r\na\r\n"), [(2, "a"), (3, "a")]);"###,
            r###"assert!(find_lines("", "abc").is_empty());
        assert!(find_lines("late", "early").is_empty());
        assert!(find_lines("a", "").is_empty());"###,
        ],
    ),
    practice!(
        "rb_c12e05_practice",
        "rb_c12e05",
        r###"Read a setting without mutating the environment"###,
        "Given the optional value of CASE_MODE, choose search behavior.",
        rules["Missing or \"sensitive\" is case-sensitive; \"insensitive\" ignores ASCII letter case; any other value returns Err(\"invalid CASE_MODE\").", "Return whether text contains query with that behavior.", "The caller will read the real environment; your function has no global state."],
        example("matches_query(\"Gate 2\", \"gate\", None)", "Ok(false)"),
        r###"Decide the mode before transforming the strings. to_ascii_lowercase keeps non-ASCII letters unchanged."###,
        r###"fn matches_query(text: &str, query: &str, mode: Option<&str>) -> Result<bool, &'static str> {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn matches_query(text: &str, query: &str, mode: Option<&str>) -> Result<bool, &'static str> {
    match mode {
        None | Some("sensitive") => Ok(text.contains(query)),
        Some("insensitive") => Ok(text
            .to_ascii_lowercase()
            .contains(&query.to_ascii_lowercase())),
        _ => Err("invalid CASE_MODE"),
    }
}
"###,
        [
            r###"assert_eq!(matches_query("Gate 2", "gate", None), Ok(false));"###,
            r###"assert_eq!(matches_query("Gate 2", "gAtE", Some("insensitive")), Ok(true));"###,
            r###"assert_eq!(matches_query("Gate 2", "Gate", Some("sensitive")), Ok(true));"###,
            r###"assert_eq!(matches_query("Étage", "étage", Some("insensitive")), Ok(false));
        assert_eq!(matches_query("word", "word", Some("other")), Err("invalid CASE_MODE"));"###,
        ],
    ),
    practice!(
        "rb_c12e06_practice",
        "rb_c12e06",
        r###"Keep errors out of the result stream"###,
        "Write a result to one of two supplied writers.",
        rules["For Ok, write the value and a newline to results.", "For Err, write \"error: \" followed by the message and a newline to errors.", "The other writer must stay untouched, and writer errors must propagate."],
        example(
            "Ok(\"found 2\")",
            "Results receive \"found 2\\n\". Errors stay empty."
        ),
        r###"Pass either std::io::stdout or stderr in production. The checker passes in-memory writers."###,
        r###"fn report(
    result: Result<&str, &str>,
    results: &mut dyn std::io::Write,
    errors: &mut dyn std::io::Write,
) -> std::io::Result<()> {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn report(
    result: Result<&str, &str>,
    results: &mut dyn std::io::Write,
    errors: &mut dyn std::io::Write,
) -> std::io::Result<()> {
    match result {
        Ok(v) => writeln!(results, "{v}"),
        Err(e) => writeln!(errors, "error: {e}"),
    }
}
"###,
        [
            r###"let (mut out, mut err) = (vec![], vec![]);
        report(Ok("found 2"), &mut out, &mut err).unwrap();
        assert_eq!(out, b"found 2\n");
        assert!(err.is_empty());"###,
            r###"let (mut out, mut err) = (vec![], vec![]);
        report(Err("bad path"), &mut out, &mut err).unwrap();
        assert!(out.is_empty());
        assert_eq!(err, b"error: bad path\n");"###,
            r###"struct Fails;
        impl std::io::Write for Fails {
            fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
                Err(std::io::ErrorKind::BrokenPipe.into())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        assert_eq!(
            report(Ok("hit"), &mut Fails, &mut vec![])
                .unwrap_err()
                .kind(),
            std::io::ErrorKind::BrokenPipe
        );
        let mut out = vec![];
        assert_eq!(
            report(Err("bad path"), &mut out, &mut Fails)
                .unwrap_err()
                .kind(),
            std::io::ErrorKind::BrokenPipe
        );
        assert!(out.is_empty());"###,
        ],
    ),
    practice!(
        "rb_c13e01_practice",
        "rb_c13e01",
        r###"Call the fallback only when needed"###,
        "Return the preferred seat label when present, without calling fallback.",
        rules["Otherwise call fallback exactly once and return its label.", "Use Option's lazy default operation."],
        example(
            "Seat Some(\"12A\") and a fallback",
            "\"12A\" without calling the fallback"
        ),
        r###"Look for an Option method ending in _else that accepts a closure rather than an eagerly evaluated value."###,
        r###"fn choose_seat(
    preferred: Option<String>,
    fallback: impl FnOnce() -> String,
) -> String {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn choose_seat(
    preferred: Option<String>,
    fallback: impl FnOnce() -> String,
) -> String {
    preferred.unwrap_or_else(fallback)
}
"###,
        [
            r###"assert_eq!(choose_seat(Some("12A".into()), || panic!("fallback called")), "12A");"###,
            r###"assert_eq!(choose_seat(Some(String::new()), || panic!("fallback called")), "");"###,
            r###"let fallback = String::from("4C");
        assert_eq!(choose_seat(None, || fallback), "4C");"###,
            r###"let mut calls = 0;
        let seat = choose_seat(None, || {
            calls += 1;
            String::new()
        });
        assert_eq!(seat, "");
        assert_eq!(calls, 1);"###,
        ],
    ),
    practice!(
        "rb_c13e01_types_practice",
        "rb_c13e01_types",
        r###"Write a typed conversion closure"###,
        "Use a closure with an explicitly annotated input and output type to convert tenths of degrees to f64 degrees.",
        rules["Apply the same closure to each of the two inputs."],
        example("temperatures(125, -35)", "(12.5, -3.5)"),
        r###"Use the closure form |value: i32| -> f64 { ... } and convert the integer to f64 before dividing."###,
        r###"fn temperatures(first: i32, second: i32) -> (f64, f64) {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn temperatures(first: i32, second: i32) -> (f64, f64) {
    let degrees = |tenths: i32| -> f64 { f64::from(tenths) / 10.0 };
    (degrees(first), degrees(second))
}
"###,
        [
            r###"assert_eq!(temperatures(125, -35), (12.5, -3.5));"###,
            r###"assert_eq!(temperatures(0, 1), (0.0, 0.1));"###,
            r###"assert_eq!(temperatures(-5, 5), (-0.5, 0.5));"###,
            r###"assert_eq!(temperatures(100, -250), (10.0, -25.0));"###,
        ],
    ),
    practice!(
        "rb_c13e01_captures_practice",
        "rb_c13e01_captures",
        r###"Return a prefixing closure"###,
        "Return a reusable closure that prefixes an incoming tag with the given owned prefix.",
        rules["The closure must keep working after make_tagger returns, and it should support many calls without consuming its prefix."],
        example("Tag \"01\" with the prefix \"CAI-\"", "\"CAI-01\""),
        r###"Force the closure to take ownership of the prefix rather than borrowing a local parameter that will be dropped."###,
        r###"fn make_tagger(prefix: String) -> impl Fn(&str) -> String {
    move |_tag| todo!("Replace this placeholder closure")
}
"###,
        "",
        r###"fn make_tagger(prefix: String) -> impl Fn(&str) -> String {
    move |tag| format!("{prefix}{tag}")
}
"###,
        [
            r###"let tag = make_tagger("CAI-".into());
        assert_eq!(tag("01"), "CAI-01");
        assert_eq!(tag("02"), "CAI-02");"###,
            r###"let prefix = String::from("✈");
        let tag = make_tagger(prefix);
        assert_eq!(tag(""), "✈");"###,
            r###"let tag = make_tagger(String::new());
        assert_eq!(tag("plain"), "plain");"###,
        ],
    ),
    practice!(
        "rb_c13e01_sort_practice",
        "rb_c13e01_sort",
        r###"Sort by two fields"###,
        "Sort each (name, minutes) entry by duration, shortest first.",
        rules["If two durations are equal, sort those names alphabetically.", "Mutate the given slice."],
        example(
            "[(\"Zoe\", 8), (\"Ada\", 8), (\"Sam\", 2)]",
            "[(\"Sam\", 2), (\"Ada\", 8), (\"Zoe\", 8)]"
        ),
        r###"A tuple implements Ord in field order, so a key closure can return the primary key followed by the tie-breaker."###,
        r###"fn order_tickets(rows: &mut [(&str, u32)]) {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn order_tickets(rows: &mut [(&str, u32)]) {
    rows.sort_by_key(|&(name, minutes)| (minutes, name));
}
"###,
        [
            r###"let mut a = [("Zoe", 8), ("Ada", 8), ("Sam", 2)];
        order_tickets(&mut a);
        assert_eq!(a, [("Sam", 2), ("Ada", 8), ("Zoe", 8)]);"###,
            r###"let mut a = [("A", 99), ("A", 0), ("B", 1)];
        order_tickets(&mut a);
        assert_eq!(a, [("A", 0), ("B", 1), ("A", 99)]);"###,
            r###"let mut a = [("Mia", 4)];
        order_tickets(&mut a);
        assert_eq!(a, [("Mia", 4)]);"###,
            r###"order_tickets(&mut []);"###,
        ],
    ),
    practice!(
        "rb_c13e02_practice",
        "rb_c13e02",
        r###"Peek at one item, then consume the rest"###,
        "For a borrowed number slice, return its first item as an Option and the sum of all remaining items.",
        rules["Use the same iterator after extracting the first item; do not include the first item in the sum.", "The sum fits i32."],
        example("split_total(&[6, -2, 5, -4])", "(Some(6), -1)"),
        r###"Bind a mutable iterator, pull one item with next, and then consume the remaining items with sum."###,
        r###"fn split_total(values: &[i32]) -> (Option<i32>, i32) {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn split_total(values: &[i32]) -> (Option<i32>, i32) {
    let mut iter = values.iter().copied();
    let first = iter.next();
    (first, iter.sum())
}
"###,
        [
            r###"assert_eq!(split_total(&[6, -2, 5, -4]), (Some(6), -1));"###,
            r###"assert_eq!(split_total(&[]), (None, 0));"###,
            r###"assert_eq!(split_total(&[50]), (Some(50), 0));"###,
            r###"assert_eq!(split_total(&[5, 5, 5]), (Some(5), 10));"###,
        ],
    ),
    practice!(
        "rb_c13e02_map_practice",
        "rb_c13e02_map",
        r###"Return a genuinely lazy adapter"###,
        "Return an iterator of adjusted values.",
        rules["Apply adjust exactly when each value is pulled, including repeated inputs, and only once per pulled item.", "Do not collect first."],
        example(
            "[2, 4, 6] with an adjustment that triples each value",
            "The callback is not called at creation. The first pull yields 6 after one call."
        ),
        r###"Chain an iterator over copied slice elements directly into map and return that adapter."###,
        r###"fn adjusted<'a>(
    values: &'a [i32],
    adjust: impl FnMut(i32) -> i32 + 'a,
) -> impl Iterator<Item = i32> + 'a {
    std::iter::once_with(|| todo!("Replace this placeholder iterator"))
}
"###,
        "",
        r###"fn adjusted<'a>(
    values: &'a [i32],
    adjust: impl FnMut(i32) -> i32 + 'a,
) -> impl Iterator<Item = i32> + 'a {
    values.iter().copied().map(adjust)
}
"###,
        [
            r###"let calls = std::cell::Cell::new(0);
        let mut it = adjusted(&[2, 4, 6], |v| {
            calls.set(calls.get() + 1);
            v * 3
        });
        assert_eq!(calls.get(), 0);
        assert_eq!(it.next(), Some(6));
        assert_eq!(calls.get(), 1);"###,
            r###"let calls = std::cell::Cell::new(0);
        let it = adjusted(&[1, 1], |v| {
            calls.set(calls.get() + 1);
            v + 10
        });
        assert_eq!(calls.get(), 0);
        assert_eq!(it.collect::<Vec<_>>(), [11, 11]);
        assert_eq!(calls.get(), 2);"###,
            r###"assert_eq!(adjusted(&[], |_| panic!()).next(), None);"###,
        ],
    ),
    practice!(
        "rb_c13e02_filter_practice",
        "rb_c13e02_filter",
        r###"Retain matching owned records"###,
        "Take ownership of route records (destination, available seats).",
        rules["Return the original records with at least min seats, retaining order and duplicates.", "Move the kept strings rather than rebuilding them."],
        example("[(\"CAI\", 5), (\"ATH\", 1), (\"CAI\", 7)], minimum 5", "[(\"CAI\", 5), (\"CAI\", 7)]"),
        r###"Consume the vector with into_iter so filter inspects each borrowed item while collect gathers the owned pairs."###,
        r###"fn with_capacity(routes: Vec<(String, u32)>, min: u32) -> Vec<(String, u32)> {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn with_capacity(routes: Vec<(String, u32)>, min: u32) -> Vec<(String, u32)> {
    routes.into_iter().filter(|row| row.1 >= min).collect()
}
"###,
        [
            r###"let first = String::from("CAI");
        let p = first.as_ptr();
        let second = String::from("CAI");
        let q = second.as_ptr();
        let rows = vec![(first, 5), ("ATH".into(), 1), (second, 7)];
        let kept = with_capacity(rows, 5);
        assert_eq!(kept, [(String::from("CAI"), 5), (String::from("CAI"), 7)]);
        assert_eq!(kept[0].0.as_ptr(), p);
        assert_eq!(kept[1].0.as_ptr(), q);"###,
            r###"assert!(with_capacity(vec![("ASW".into(), 2)], 3).is_empty());"###,
            r###"assert_eq!(with_capacity(vec![("ASW".into(), 0)], 0).len(), 1);"###,
        ],
    ),
    practice!(
        "rb_c13e03_practice",
        "rb_c13e03",
        r###"Consume arguments without building a vector"###,
        "Read program, term, and path from an iterator that owns each String.",
        rules["Return (term, path) when exactly those three arguments exist; reject missing and extra values.", "Read only through the first unexpected argument; the input can be lazy."],
        example(
            "Arguments [\"find\", \"sea\", \"routes\"]",
            "Ok((\"sea\", \"routes\"))"
        ),
        r###"Pull the executable, term, and path with next, then check one more next call to reject trailing arguments."###,
        r###"fn read_arguments(
    mut args: impl Iterator<Item = String>,
) -> Result<(String, String), &'static str> {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn read_arguments(
    mut args: impl Iterator<Item = String>,
) -> Result<(String, String), &'static str> {
    let missing = "expected SEARCH TERM FILE";
    args.next().ok_or(missing)?;
    let term = args.next().ok_or(missing)?;
    let path = args.next().ok_or(missing)?;
    if args.next().is_some() {
        Err(missing)
    } else {
        Ok((term, path))
    }
}
"###,
        [
            r###"let args = ["find", "sea", "routes"].into_iter().map(String::from);
        assert_eq!(read_arguments(args), Ok(("sea".into(), "routes".into())));"###,
            r###"let args = ["find", "sea"].into_iter().map(String::from);
        assert!(read_arguments(args).is_err());"###,
            r###"assert!(read_arguments(std::iter::empty()).is_err());"###,
            r###"let extra = ["find", "sea", "routes", "extra"]
            .into_iter()
            .map(String::from)
            .chain(std::iter::from_fn(|| panic!("consumed after first extra")));
        assert!(read_arguments(extra).is_err());"###,
        ],
    ),
    practice!(
        "rb_c13e04_practice",
        "rb_c13e04",
        r###"Match an accumulator using an iterator"###,
        "Implement the same operation two ways: sum only values greater than a threshold, returning i64.",
        rules["Write one version as a loop and the other as an iterator chain.", "Both must work on every supplied slice, including sums beyond the i32 range."],
        example("loop_total(&[2, 5, 6, -1], 5)", "6"),
        r###"Widen each selected element to i64 before adding it to the running sum."###,
        r###"fn loop_total(values: &[i32], threshold: i32) -> i64 {
    todo!()
}

fn iterator_total(values: &[i32], threshold: i32) -> i64 {
    todo!()
}
"###,
        "",
        r###"fn loop_total(values: &[i32], threshold: i32) -> i64 {
    let mut total = 0;
    for &v in values {
        if v > threshold {
            total += i64::from(v);
        }
    }
    total
}

fn iterator_total(values: &[i32], threshold: i32) -> i64 {
    values
        .iter()
        .copied()
        .filter(|&v| v > threshold)
        .map(i64::from)
        .sum()
}
"###,
        [
            r###"assert_eq!(loop_total(&[2, 5, 6, -1], 5), 6);
        assert_eq!(iterator_total(&[2, 5, 6, -1], 5), 6);"###,
            r###"assert_eq!(loop_total(&[], -1), 0);
        assert_eq!(iterator_total(&[], -1), 0);"###,
            r###"let v = [i32::MAX, i32::MAX, -1];
        assert_eq!(loop_total(&v, 0), 4_294_967_294);
        assert_eq!(iterator_total(&v, 0), 4_294_967_294);"###,
            r###"assert_eq!(loop_total(&[-2, -1], -3), -3);
        assert_eq!(iterator_total(&[-2, -1], -3), -3);"###,
        ],
    ),
    practice!(
        "rb_c14e01_practice",
        "rb_c14e01",
        r###"Choose build-mode diagnostics"###,
        "Return \"items={items}\" when the binary was compiled with debug assertions enabled, or \"ready\" otherwise.",
        rules["Use compile-time configuration rather than runtime environment variables or invoking cargo."],
        example("12 items with debug assertions enabled", "\"items=12\""),
        r###"Check Rust's compile-time configuration macro for debug assertions—it evaluates to a boolean during compilation."###,
        r###"fn diagnostics(items: usize) -> String {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn diagnostics(items: usize) -> String {
    if cfg!(debug_assertions) {
        format!("items={items}")
    } else {
        String::from("ready")
    }
}
"###,
        [
            r###"let expected = if cfg!(debug_assertions) {
    "items=12"
} else {
    "ready"
};
assert_eq!(diagnostics(12), expected);"###,
            r###"let expected = if cfg!(debug_assertions) {
    "items=0"
} else {
    "ready"
};
assert_eq!(diagnostics(0), expected);"###,
            r###"assert_eq!(diagnostics(9876).contains("9876"), cfg!(debug_assertions));"###,
            r###"let expected = if cfg!(debug_assertions) {
    "items=1"
} else {
    "ready"
};
assert_eq!(diagnostics(1), expected);"###,
        ],
    ),
    practice!(
        "rb_c14e02_practice",
        "rb_c14e02",
        r###"Expose a small API without duplicating it"###,
        "Re-export the existing Timer as crate::Duration and hours as crate::hours while keeping the units module private.",
        rules["Add a short doc comment to the public API if helpful.", "Both public names must point to the exact existing type and function rather than wrappers."],
        example("crate::hours(2)", "A Duration containing 120 minutes"),
        r###"You can re-export and rename an item from a private module at the crate root without changing the module's visibility."###,
        r###"mod units {
    #[derive(Debug, PartialEq)]
    pub struct Timer {
        pub minutes: u32,
    }

    pub fn hours(count: u32) -> Timer {
        Timer {
            minutes: count * 60,
        }
    }
}

// Export the two public names here.
"###,
        "",
        r###"mod units {
    #[derive(Debug, PartialEq)]
    pub struct Timer {
        pub minutes: u32,
    }

    pub fn hours(count: u32) -> Timer {
        Timer {
            minutes: count * 60,
        }
    }
}

/// Re-exported public API from `units`.
pub use units::{Timer as Duration, hours};
"###,
        [
            r###"let duration: crate::Duration = crate::hours(2);
    assert_eq!(duration, crate::units::Timer { minutes: 120 });"###,
            r###"assert_eq!(crate::hours(0).minutes, 0);"###,
            r###"pub use crate::{Duration, hours};
fn same_item<T>(_: T, _: T) {}
same_item(crate::units::hours, hours);"###,
            r###"pub use crate::Duration;
let direct = Duration { minutes: 45 };
let via_mod: crate::units::Timer = direct;
assert_eq!(via_mod.minutes, 45);"###,
        ],
    ),
    practice!(
        "rb_c14e05_practice",
        "rb_c14e05",
        r###"Discover Cargo-style extensions"###,
        "Extract Cargo subcommand names from a slice of executable names.",
        rules["Keep only entries starting with \"cargo-\" followed by a non-empty suffix, strip the prefix, and return the unique subcommand names sorted alphabetically.", "Do not spawn any executables."],
        example(
            "[\"cargo-watch\", \"cargo-edit\", \"cargo-watch\"]",
            "[\"edit\", \"watch\"]"
        ),
        r###"Strip the "cargo-" prefix only when something follows it, keeping any internal hyphens, then sort and deduplicate the results."###,
        r###"fn list_plugins<'a>(executables: &[&'a str]) -> Vec<&'a str> {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn list_plugins<'a>(executables: &[&'a str]) -> Vec<&'a str> {
    let mut plugins: Vec<&'a str> = executables
        .iter()
        .filter_map(|name| name.strip_prefix("cargo-"))
        .filter(|suffix| !suffix.is_empty())
        .collect();
    plugins.sort_unstable();
    plugins.dedup();
    plugins
}
"###,
        [
            r###"assert_eq!(
    list_plugins(&["cargo-watch", "cargo", "cargo-edit", "cargo-watch", "cargo-"]),
    ["edit", "watch"]
);"###,
            r###"assert_eq!(
    list_plugins(&["not-cargo-check", "cargo-bin-tools"]),
    ["bin-tools"]
);"###,
            r###"assert!(list_plugins(&["gcc", "cargo-", "cargo"]).is_empty());"###,
            r###"assert!(list_plugins(&[]).is_empty());"###,
        ],
    ),
    practice!(
        "rb_c15e01_practice",
        "rb_c15e01",
        r###"Box a recursive tree branch"###,
        "The recursive tree enum is already defined.",
        rules["Implement Node::split to wrap the lower and upper subtrees in separate boxes, in that order.", "Then implement Node::total to sum every leaf value; test totals fit in i64."],
        example(
            "Node::split(Node::Leaf(2), Node::Leaf(7))",
            "A tree with total 9"
        ),
        r###"Wrap each child Node in Box::new inside split, and pattern-match on self in total."###,
        r###"enum Node {
    Leaf(i64),
    Split(Box<Node>, Box<Node>),
}

impl Node {
    fn split(low: Node, high: Node) -> Node {
        todo!()
    }

    fn total(&self) -> i64 {
        todo!()
    }
}
"###,
        "",
        r###"enum Node {
    Leaf(i64),
    Split(Box<Node>, Box<Node>),
}

impl Node {
    fn split(low: Node, high: Node) -> Node {
        Node::Split(Box::new(low), Box::new(high))
    }

    fn total(&self) -> i64 {
        match self {
            Self::Leaf(n) => *n,
            Self::Split(low, high) => low.total() + high.total(),
        }
    }
}
"###,
        [
            r###"let t = Node::split(Node::Leaf(2), Node::Leaf(7));
let Node::Split(low, high) = t else {
    panic!("expected a split");
};
let _: &Box<Node> = &low;
let _: &Box<Node> = &high;
assert_eq!(low.total(), 2);
assert_eq!(high.total(), 7);"###,
            r###"let t = Node::split(Node::split(Node::Leaf(-9), Node::Leaf(14)), Node::Leaf(-3));
    assert_eq!(t.total(), 2);"###,
            r###"assert_eq!(Node::Leaf(0).total(), 0);"###,
            r###"let deep = Node::split(Node::Leaf(10), Node::split(Node::Leaf(-4), Node::Leaf(6)));
    assert_eq!(deep.total(), 12);"###,
        ],
    ),
    practice!(
        "rb_c15e02_practice",
        "rb_c15e02",
        r###"Make a wrapper transparently borrow its value"###,
        r###"Implement Deref and DerefMut for Slot<T> so callers can borrow or mutate the contained value through dereferencing and deref coercion, without replacing or cloning it."###,
        example(
            "Append \" A\" through a slot holding \"gate\".",
            "\"gate A\""
        ),
        r###"Deref sets type Target = T and returns an immutable reference to field .0; DerefMut returns a mutable reference to the same field."###,
        r###"use std::ops::{Deref, DerefMut};

struct Slot<T>(T);

impl<T> Deref for Slot<T> {
    type Target = T;

    fn deref(&self) -> &T {
        todo!()
    }
}

impl<T> DerefMut for Slot<T> {
    fn deref_mut(&mut self) -> &mut T {
        todo!()
    }
}
"###,
        "",
        r###"use std::ops::{Deref, DerefMut};

struct Slot<T>(T);

impl<T> Deref for Slot<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T> DerefMut for Slot<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.0
    }
}
"###,
        [
            r###"let mut slot = Slot(String::from("gate"));
let borrowed: &str = &slot;
assert_eq!(borrowed, "gate");
slot.push_str(" A");
assert_eq!(&**slot, "gate A");"###,
            r###"let mut n = Slot(4);
*n += 3;
assert_eq!(*n, 7);"###,
            r###"let slot = Slot(vec![2, 4, 8]);
let values: &[i32] = &slot;
assert_eq!(values, [2, 4, 8]);"###,
            r###"let fixed = Slot(42);
assert_eq!(*fixed, 42);"###,
        ],
    ),
    practice!(
        "rb_c15e03_practice",
        "rb_c15e03",
        r###"Record cleanup exactly when a lease drops"###,
        "Implement Drop for Lease so dropping a Lease calls self.log.record(self.name) exactly once.",
        rules["Keep the log untouched until cleanup occurs, and do not call the trait's drop method manually."],
        example(
            "Drop a lease named \"packet\".",
            "One log entry for \"packet\""
        ),
        r###"Implement Drop for Lease<'_> using fn drop(&mut self), and forward self.name to self.log.record inside it."###,
        r###"struct Lease<'a> {
    name: &'static str,
    log: &'a DropLog,
}

// Implement Drop here.
"###,
        r###"struct DropLog(std::cell::RefCell<Vec<&'static str>>);

impl DropLog {
    fn new() -> Self {
        Self(std::cell::RefCell::new(Vec::new()))
    }

    fn with(items: &[&'static str]) -> Self {
        Self(std::cell::RefCell::new(items.to_vec()))
    }

    fn record(&self, name: &'static str) {
        self.0.borrow_mut().push(name);
    }

    fn entries(&self) -> Vec<&'static str> {
        self.0.borrow().clone()
    }
}
"###,
        r###"struct Lease<'a> {
    name: &'static str,
    log: &'a DropLog,
}

impl Drop for Lease<'_> {
    fn drop(&mut self) {
        self.log.record(self.name);
    }
}
"###,
        [
            r###"let log = DropLog::new();
let lease = Lease {
    name: "packet",
    log: &log,
};
assert!(log.entries().is_empty());
drop(lease);
assert_eq!(log.entries(), ["packet"]);"###,
            r###"let log = DropLog::new();
{
    let _outer = Lease {
        name: "first",
        log: &log,
    };
    let _inner = Lease {
        name: "second",
        log: &log,
    };
}
assert_eq!(log.entries(), ["second", "first"]);"###,
            r###"let log = DropLog::with(&["existing"]);
{
    let _lease = Lease {
        name: "",
        log: &log,
    };
}
assert_eq!(log.entries(), ["existing", ""]);"###,
        ],
    ),
    practice!(
        "rb_c15e04_practice",
        "rb_c15e04",
        r###"Share one allocation by identity"###,
        "Return count new Rc handles that all share ownership of the same String allocation as source, leaving the caller's handle usable.",
        rules["When count is zero, do not change the reference count."],
        example(
            "One owner of \"route\", request 3 more handles.",
            "4 strong owners of the same allocation"
        ),
        r###"Clone the Rc handle rather than cloning the String behind it so every returned handle keeps the same pointer identity."###,
        r###"fn share(source: &std::rc::Rc<String>, count: usize) -> Vec<std::rc::Rc<String>> {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn share(source: &std::rc::Rc<String>, count: usize) -> Vec<std::rc::Rc<String>> {
    (0..count).map(|_| std::rc::Rc::clone(source)).collect()
}
"###,
        [
            r###"let source = std::rc::Rc::new(String::from("route"));
let shared = share(&source, 3);
assert_eq!(shared.len(), 3);
assert!(shared.iter().all(|s| std::rc::Rc::ptr_eq(s, &source)));
assert_eq!(std::rc::Rc::strong_count(&source), 4);
drop(shared);
assert_eq!(std::rc::Rc::strong_count(&source), 1);"###,
            r###"let source = std::rc::Rc::new(String::new());
assert!(share(&source, 0).is_empty());
assert_eq!(std::rc::Rc::strong_count(&source), 1);"###,
            r###"let source = std::rc::Rc::new(String::from("other"));
let shared = share(&source, 1);
assert!(std::rc::Rc::ptr_eq(&shared[0], &source));
assert_eq!(*shared[0], "other");"###,
        ],
    ),
    practice!(
        "rb_c15e05_practice",
        "rb_c15e05",
        r###"Record calls through an immutable interface"###,
        "Implement EventSink for Capture.",
        rules["The trait's record method takes &self, so use the RefCell to append an owned copy of each message in call order, preserving duplicates."],
        example(
            "Record \"start\", \"start\", \"stop\".",
            "[\"start\", \"start\", \"stop\"]"
        ),
        r###"Take a short mutable borrow of self.events when pushing an owned String; do not hold the borrow across calls."###,
        r###"use std::cell::RefCell;

trait EventSink {
    fn record(&self, message: &str);
}

#[derive(Default)]
struct Capture {
    events: RefCell<Vec<String>>,
}

impl EventSink for Capture {
    fn record(&self, message: &str) {
        todo!()
    }
}
"###,
        "",
        r###"use std::cell::RefCell;

trait EventSink {
    fn record(&self, message: &str);
}

#[derive(Default)]
struct Capture {
    events: RefCell<Vec<String>>,
}

impl EventSink for Capture {
    fn record(&self, message: &str) {
        self.events.borrow_mut().push(message.to_owned());
    }
}
"###,
        [
            r###"let c = Capture::default();
c.record("start");
c.record("start");
c.record("stop");
assert_eq!(*c.events.borrow(), ["start", "start", "stop"]);"###,
            r###"let c = Capture::default();
let msg = String::from("queued");
c.record(&msg);
drop(msg);
assert_eq!(*c.events.borrow(), ["queued"]);"###,
            r###"let c = Capture::default();
c.record("");
assert_eq!(*c.events.borrow(), [""]);"###,
        ],
    ),
    practice!(
        "rb_c15e06_practice",
        "rb_c15e06",
        r###"Break an ownership loop"###,
        "Implement disconnect for two Link handles that may point strongly to each other.",
        rules["Clear both stored peer links while leaving the caller's handles intact so the nodes drop once external handles go out of scope.", "Missing links and two handles to the same node must also work."],
        example(
            "Disconnect two nodes that point to each other.",
            "Both peers become None."
        ),
        r###"Take and immediately drop a mutable borrow on each node's RefCell in turn so aliasing handles never double-borrow at runtime."###,
        r###"struct Link {
    peer: std::cell::RefCell<Option<std::rc::Rc<Link>>>,
}

fn disconnect(a: &std::rc::Rc<Link>, b: &std::rc::Rc<Link>) {
    todo!("Replace this with your code");
}
"###,
        r###"fn new_link() -> std::rc::Rc<Link> {
    std::rc::Rc::new(Link {
        peer: std::cell::RefCell::new(None),
    })
}
"###,
        r###"struct Link {
    peer: std::cell::RefCell<Option<std::rc::Rc<Link>>>,
}

fn disconnect(a: &std::rc::Rc<Link>, b: &std::rc::Rc<Link>) {
    a.peer.borrow_mut().take();
    b.peer.borrow_mut().take();
}
"###,
        [
            r###"let a = new_link();
let b = new_link();
*a.peer.borrow_mut() = Some(b.clone());
*b.peer.borrow_mut() = Some(a.clone());
let weak = std::rc::Rc::downgrade(&a);
disconnect(&a, &b);
assert!(a.peer.borrow().is_none() && b.peer.borrow().is_none());
assert_eq!(std::rc::Rc::strong_count(&a), 1);
drop(a);
drop(b);
assert!(weak.upgrade().is_none());"###,
            r###"let a = new_link();
*a.peer.borrow_mut() = Some(a.clone());
disconnect(&a, &a);
assert!(a.peer.borrow().is_none());
assert_eq!(std::rc::Rc::strong_count(&a), 1);"###,
            r###"let a = new_link();
let b = new_link();
*b.peer.borrow_mut() = Some(a.clone());
disconnect(&a, &b);
assert!(b.peer.borrow().is_none());"###,
        ],
    ),
    practice!(
        "rb_c15e06_weak_parent_practice",
        "rb_c15e06_weak_parent",
        r###"Install a non-owning parent link"###,
        "Implement attach to store a weak reference to parent inside child.",
        rules["Replacing an existing parent must drop the old weak link, and upgrading the child's link after the parent's last strong handle drops must return None even while child remains alive."],
        example(
            "Attach a child, then drop the last parent handle.",
            "Upgrading the parent link returns None."
        ),
        r###"Use Rc::downgrade to create a non-owning Weak handle, then store it inside the child's RefCell."###,
        r###"struct Node {
    parent: std::cell::RefCell<std::rc::Weak<Node>>,
}

fn attach(child: &std::rc::Rc<Node>, parent: &std::rc::Rc<Node>) {
    todo!("Replace this with your code");
}
"###,
        r###"fn node() -> std::rc::Rc<Node> {
    std::rc::Rc::new(Node {
        parent: std::cell::RefCell::new(std::rc::Weak::new()),
    })
}
"###,
        r###"struct Node {
    parent: std::cell::RefCell<std::rc::Weak<Node>>,
}

fn attach(child: &std::rc::Rc<Node>, parent: &std::rc::Rc<Node>) {
    *child.parent.borrow_mut() = std::rc::Rc::downgrade(parent);
}
"###,
        [
            r###"let parent = node();
let child = node();
attach(&child, &parent);
let current = child.parent.borrow().upgrade().unwrap();
assert!(std::rc::Rc::ptr_eq(&current, &parent));
drop(current);
assert_eq!(std::rc::Rc::strong_count(&parent), 1);
drop(parent);
assert!(child.parent.borrow().upgrade().is_none());"###,
            r###"let a = node();
let b = node();
let child = node();
attach(&child, &a);
attach(&child, &b);
assert_eq!(std::rc::Rc::weak_count(&a), 0);
assert_eq!(std::rc::Rc::weak_count(&b), 1);
assert!(std::rc::Rc::ptr_eq(
    &child.parent.borrow().upgrade().unwrap(),
    &b,
));"###,
            r###"let a = node();
attach(&a, &a);
assert_eq!(std::rc::Rc::strong_count(&a), 1);"###,
        ],
    ),
    practice!(
        "rb_c16e01_practice",
        "rb_c16e01",
        r###"Join a worker and keep its result"###,
        "Run `job` on a new thread, wait for that worker, and return the `Result` from joining it.",
        rules["If the worker panics, return the join error to the caller instead of panicking yourself."],
        example("finish_job(|| 31).unwrap()", "31"),
        r###"Call `std::thread::spawn` to get a `JoinHandle`, then return the result of calling its `join` method."###,
        r###"fn finish_job(job: fn() -> u32) -> std::thread::Result<u32> {
    todo!("Replace this with your code");
}
"###,
        r###"std::thread_local! {
    static THREAD_MARK: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}
"###,
        r###"fn finish_job(job: fn() -> u32) -> std::thread::Result<u32> {
    std::thread::spawn(job).join()
}
"###,
        [
            r###"static CALLER: std::sync::OnceLock<std::thread::ThreadId> = std::sync::OnceLock::new();
CALLER.set(std::thread::current().id()).unwrap();
assert_eq!(finish_job(|| {
    assert_ne!(Some(&std::thread::current().id()), CALLER.get());
    31
}).unwrap(), 31);"###,
            r###"assert_eq!(finish_job(|| 0).unwrap(), 0);"###,
            r###"fn worker() -> u32 {
    let n = THREAD_MARK.with(|mark| mark.get());
    n as u32
}
THREAD_MARK.with(|mark| mark.set(91));
assert_eq!(finish_job(worker).unwrap(), 0);"###,
            r###"assert!(finish_job(|| panic!("worker failed")).is_err());"###,
        ],
    ),
    practice!(
        "rb_c16e01_move_practice",
        "rb_c16e01_move",
        r###"Move a batch into a worker"###,
        "Move the owned `batch` into a new thread and return its `JoinHandle`.",
        rules["The worker should consume `batch` and return the total UTF-8 byte length of all strings without cloning."],
        example(
            "measure(vec![\"CAI\".into(), \"AMS\".into()])",
            "Joining the worker yields 6."
        ),
        r###"Use a `move` closure with `std::thread::spawn`. `String::len` counts UTF-8 bytes rather than `chars().count()`."###,
        r###"fn measure(batch: Vec<String>) -> std::thread::JoinHandle<usize> {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn measure(batch: Vec<String>) -> std::thread::JoinHandle<usize> {
    std::thread::spawn(move || batch.into_iter().map(|s| s.len()).sum())
}
"###,
        [
            r###"let h = measure(vec!["CAI".into(), "AMS".into()]);
assert_eq!(h.join().unwrap(), 6);"###,
            r###"assert_eq!(measure(vec![]).join().unwrap(), 0);"###,
            r###"assert_eq!(measure(vec!["é".into(), "🚀".into(), "".into()]).join().unwrap(), 6);"###,
            r###"assert_eq!(
    measure(vec!["rust".into(), "book".into(), "16".into()])
        .join()
        .unwrap(),
    10
);"###,
        ],
    ),
    practice!(
        "rb_c16e02_practice",
        "rb_c16e02",
        r###"Produce owned messages over a channel"###,
        "Start a producer thread and return the receiving end of an `mpsc` channel.",
        rules["The producer must send the owned `labels` in input order and close the channel when finished.", "If the receiver goes away early, end the producer quietly without panicking."],
        example(
            "Stream [\"first\", \"second\"].",
            "Receive \"first\", then \"second\", then disconnect."
        ),
        r###"Move both the sender and `labels` into the worker thread. Return the receiver immediately without waiting for the caller to read from it."###,
        r###"fn stream_labels(labels: Vec<String>) -> std::sync::mpsc::Receiver<String> {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn stream_labels(labels: Vec<String>) -> std::sync::mpsc::Receiver<String> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for entry in labels {
            if tx.send(entry).is_err() {
                break;
            }
        }
    });
    rx
}
"###,
        [
            r###"let first = String::from("first");
let pointer = first.as_ptr();
let rx = stream_labels(vec![first, "last".into()]);
let label = rx.recv().unwrap();
assert_eq!(label, "first");
assert_eq!(label.as_ptr(), pointer);
assert_eq!(rx.recv().unwrap(), "last");
assert!(rx.recv().is_err());"###,
            r###"assert!(stream_labels(vec![]).recv().is_err());"###,
            r###"let mut r = stream_labels(vec!["é".into(), "é".into()]).into_iter();
assert_eq!(r.next().as_deref(), Some("é"));
assert_eq!(r.next().as_deref(), Some("é"));
assert_eq!(r.next(), None);"###,
            r###"let dropped_rx = stream_labels(vec!["a".into(), "b".into()]);
drop(dropped_rx);
let items: Vec<String> = (0..12).map(|i| format!("msg-{i}")).collect();
let got: Vec<String> = stream_labels(items.clone()).into_iter().collect();
assert_eq!(got, items);"###,
        ],
    ),
    practice!(
        "rb_c16e02_two_senders_practice",
        "rb_c16e02_two_senders",
        r###"Combine two producers without relying on timing"###,
        "Spawn two workers that send `(label, value)` pairs through one channel: label values from `first` with `1` and values from `second` with `2`.",
        rules["Return the collected pairs sorted by label, then by number, keeping duplicates.", "Do not assume either worker sends before the other."],
        example(
            "merge_reports(vec![7, 2, 7], vec![3, 2])",
            "[(1, 2), (1, 7), (1, 7), (2, 2), (2, 3)]"
        ),
        r###"Clone the sending handle so each worker owns one. Collecting `rx` finishes once all senders drop; join both workers before sorting."###,
        r###"fn merge_reports(first: Vec<u32>, second: Vec<u32>) -> Vec<(u8, u32)> {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn merge_reports(first: Vec<u32>, second: Vec<u32>) -> Vec<(u8, u32)> {
    let (tx, rx) = std::sync::mpsc::channel();
    let extra = tx.clone();
    let a = std::thread::spawn(move || {
        for value in first {
            tx.send((1, value)).unwrap();
        }
    });
    let b = std::thread::spawn(move || {
        for value in second {
            extra.send((2, value)).unwrap();
        }
    });
    let mut values = rx.into_iter().collect::<Vec<_>>();
    a.join().unwrap();
    b.join().unwrap();
    values.sort_unstable();
    values
}
"###,
        [
            r###"assert_eq!(
    merge_reports(vec![7, 2, 7], vec![3, 2]),
    [(1, 2), (1, 7), (1, 7), (2, 2), (2, 3)]
);"###,
            r###"assert_eq!(merge_reports(vec![], vec![5]), [(2, 5)]);"###,
            r###"assert_eq!(
    merge_reports(vec![10, 1, 10], vec![]),
    [(1, 1), (1, 10), (1, 10)]
);"###,
            r###"assert!(merge_reports(vec![], vec![]).is_empty());"###,
        ],
    ),
    practice!(
        "rb_c16e03_practice",
        "rb_c16e03",
        r###"Spend from a locked balance"###,
        "Lock the shared `balance`, subtract `cost` only if there is enough, and return `Some(updated_balance)`.",
        rules["An insufficient balance must leave the value unchanged and return `None`. `cost` may be `0`; the checker will not provide a poisoned lock."],
        example("Balance 9, spend 5", "Some(4), with 4 remaining"),
        r###"The `MutexGuard` dereferences to the stored `u32`. Check and update it while the same guard is held."###,
        r###"fn spend(balance: &std::sync::Mutex<u32>, cost: u32) -> Option<u32> {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn spend(balance: &std::sync::Mutex<u32>, cost: u32) -> Option<u32> {
    let mut bound = balance.lock().unwrap();
    if *bound < cost {
        return None;
    }
    *bound -= cost;
    Some(*bound)
}
"###,
        [
            r###"let balance = std::sync::Mutex::new(9);
assert_eq!(spend(&balance, 5), Some(4));
assert_eq!(*balance.try_lock().unwrap(), 4);"###,
            r###"let balance = std::sync::Mutex::new(3);
assert_eq!(spend(&balance, 4), None);
assert_eq!(*balance.try_lock().unwrap(), 3);"###,
            r###"let balance = std::sync::Mutex::new(2);
assert_eq!(spend(&balance, 2), Some(0));
assert_eq!(spend(&balance, 0), Some(0));"###,
            r###"let balance = std::sync::Mutex::new(0);
assert_eq!(spend(&balance, 0), Some(0));
assert_eq!(spend(&balance, 1), None);
assert_eq!(*balance.try_lock().unwrap(), 0);"###,
        ],
    ),
    practice!(
        "rb_c16e03_shared_counter_practice",
        "rb_c16e03_shared_counter",
        r###"Combine counters from every worker"###,
        "Give each worker its assigned group of signed adjustments so all workers update the same `Arc<Mutex<i64>>` balance.",
        rules["Start at `initial`, join all workers, and return the final balance.", "The supplied totals fit in `i64`."],
        example("Start at 20 with batches [-5, 3], [8, -2] and [].", "24"),
        r###"Clone the `Arc` into each thread, lock inside the loop to apply each adjustment, and join all handles before reading the final balance."###,
        r###"fn joined_balance(initial: i64, groups: Vec<Vec<i64>>) -> i64 {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn joined_balance(initial: i64, groups: Vec<Vec<i64>>) -> i64 {
    let balance = std::sync::Arc::new(std::sync::Mutex::new(initial));
    let handles: Vec<_> = groups
        .into_iter()
        .map(|group| {
            let balance = balance.clone();
            std::thread::spawn(move || {
                for delta in group {
                    *balance.lock().unwrap() += delta;
                }
            })
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }
    *balance.lock().unwrap()
}
"###,
        [
            r###"assert_eq!(
    joined_balance(20, vec![vec![-5, 3], vec![8, -2], vec![]]),
    24
);"###,
            r###"assert_eq!(joined_balance(-9, vec![]), -9);"###,
            r###"assert_eq!(joined_balance(100, vec![vec![1; 1000]; 8]), 8100);"###,
            r###"assert_eq!(
    joined_balance(-10, vec![vec![-5; 200], vec![5; 200], vec![3, -1]]),
    -8
);"###,
        ],
    ),
    practice!(
        "rb_c16e04_practice",
        "rb_c16e04",
        r###"Share one generic input across scoped workers"###,
        "Use two scoped threads (`std::thread::scope`) to run `read` on two shared borrows of the same `value` and return the pair of results.",
        rules["Keep the `Sync` and `Send` bounds, and do not require `T` to be `Clone` or `'static`."],
        example("Read the length of \"sector\" twice.", "(6, 6)"),
        r###"`std::thread::scope` lets spawned closures borrow `value` and `read` because the scope joins them before returning. A shared `&T` can cross threads whenever `T: Sync`."###,
        r###"fn read_twice<T: Sync, R: Send>(value: &T, read: impl Fn(&T) -> R + Sync) -> (R, R) {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn read_twice<T: Sync, R: Send>(value: &T, read: impl Fn(&T) -> R + Sync) -> (R, R) {
    std::thread::scope(|scope| {
        let a = scope.spawn(|| read(value));
        let b = scope.spawn(|| read(value));
        (a.join().unwrap(), b.join().unwrap())
    })
}
"###,
        [
            r###"let s = String::from("sector");
assert_eq!(read_twice(&s, |v| v.len()), (6, 6));"###,
            r###"let caller = std::thread::current().id();
let (a, b) = read_twice(&42, |_| std::thread::current().id());
assert_ne!(a, caller);
assert_ne!(b, caller);
assert_ne!(a, b);"###,
            r###"let test = std::sync::Mutex::new(4);
let (a, b) = read_twice(&test, |v| {
    let mut n = v.lock().unwrap();
    *n += 2;
    *n
});
assert_eq!(a + b, 14);
assert_eq!(*test.lock().unwrap(), 8);"###,
            r###"struct Packet(i32);
let packet = Packet(11);
assert_eq!(read_twice(&packet, |p| p.0 * 2), (22, 22));"###,
        ],
    ),
];
