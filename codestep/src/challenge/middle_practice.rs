//! Transfer challenges for Chapters 11–16 of the Rust Book.

use super::{ChallengeKind, ChallengeSpec};

macro_rules! practice {
    ($id:literal, $after:literal, $title:literal, $prompt:literal, $hint:literal,
     $starter:literal, $support:literal, $solution:literal, [$($case:literal),+ $(,)?] $(,)?) => {
        ChallengeSpec {
            id: $id,
            after_lesson: $after,
            kind: ChallengeKind::Function {
                support: $support,
                cases: &[$($case),+],
            },
            title: $title,
            starter: $starter,
            prompt: $prompt,
            hints: &[$hint],
            #[cfg(test)]
            reference_solution: Some($solution),
        }
    };
}

pub(super) static MIDDLE_PRACTICE: &[ChallengeSpec] = &[
    practice!(
        "rb_c11e01_practice",
        "rb_c11e01",
        r###"Catch a broken distance function"###,
        r###"Write an assertion in check_distance. The provided distance function should return the nonnegative distance between two i32 positions. Check a pair with the larger position first. The checker supplies both correct and faulty implementations."###,
        r###"Pick two different positions and calculate the expected distance before calling the function."###,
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
            r###"check_distance(|a, b| (a-b).abs());"###,
            r###"assert!(std::panic::catch_unwind(|| check_distance(|_, _| 0)).is_err());"###,
            r###"assert!(std::panic::catch_unwind(|| check_distance(|a,b| b-a)).is_err());"###,
        ],
    ),
    practice!(
        "rb_c11e01_rectangle_practice",
        "rb_c11e01_rectangle",
        r###"Test an edge that just fits"###,
        r###"Test the rule that a parcel fits when its width and height are each no larger than the locker. Your check must accept both a smaller parcel and an exact fit, and reject a parcel taller than the locker even if narrower. The checker passes alternate implementations of fits; write assertions that catch their faults."###,
        r###"Choose a fixed locker, then change only the condition you are testing."###,
        r###"fn check_fit(fits: fn((u32, u32), (u32, u32)) -> bool) {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn check_fit(fits: fn((u32, u32), (u32, u32)) -> bool) {
    assert!(fits((4, 3), (8, 6))); assert!(fits((8, 6), (8, 6))); assert!(!fits((4, 7), (8, 6)));
}
"###,
        [
            r###"check_fit(|(w,h),(x,y)| w<=x && h<=y);"###,
            r###"assert!(std::panic::catch_unwind(|| check_fit(|(w,h),(x,y)| w<x && h<y)).is_err());"###,
            r###"assert!(std::panic::catch_unwind(|| check_fit(|(w,_),(x,_)| w<=x)).is_err());"###,
            r###"assert!(std::panic::catch_unwind(|| check_fit(|(w,h),(x,y)| w==x && h==y)).is_err());"###,
        ],
    ),
    practice!(
        "rb_c11e01_equality_practice",
        "rb_c11e01_equality",
        r###"Assert a rollover"###,
        r###"Test a supplied next_hour function. It should advance one hour in 24-hour time, wrapping hour 23 to 0. Check hour 23 and at least one ordinary hour."###,
        r###"Use assert_eq! with the number you expect for each input, not just an assertion on the result range."###,
        r###"fn check_clock(next_hour: fn(u8) -> u8) {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn check_clock(next_hour: fn(u8) -> u8) {
    assert_eq!(next_hour(23), 0); assert_eq!(next_hour(12), 13);
}
"###,
        [
            r###"check_clock(|n| (n+1)%24);"###,
            r###"assert!(std::panic::catch_unwind(|| check_clock(|n| n+1)).is_err());"###,
            r###"assert!(std::panic::catch_unwind(|| check_clock(|_| 0)).is_err());"###,
        ],
    ),
    practice!(
        "rb_c11e01_message_practice",
        "rb_c11e01_message",
        r###"Make a failed test explain itself"###,
        r###"Assert that the output contains the expected reference. On failure, the panic message must include both the complete output and the missing reference so a reader can diagnose the mismatch."###,
        r###"The format arguments of assert! are only needed when the condition is false."###,
        r###"fn check_reference(output: &str, reference: &str) {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn check_reference(output: &str, reference: &str) {
    assert!(output.contains(reference), "Missing {reference} in output: {output}");
}
"###,
        [
            r###"check_reference("Loaded FO-14.", "FO-14");"###,
            r###"assert!(std::panic::catch_unwind(|| check_reference("Loaded ZX-8.", "FO-14")).is_err());"###,
            r###"let e=std::panic::catch_unwind(|| check_reference("loading AB4 failed", "ZX9")).unwrap_err(); let s=e.downcast_ref::<String>().map(String::as_str).or_else(||e.downcast_ref::<&str>().copied()).unwrap(); assert!(s.contains("loading AB4 failed") && s.contains("ZX9"));"###,
        ],
    ),
    practice!(
        "rb_c11e01_panic_practice",
        "rb_c11e01_panic",
        r###"Verify the panic was intentional"###,
        r###"Write a check for a supplied reserve function. Reserving zero seats must panic and the panic message must contain "positive". If reserve returns normally or panics for a different reason, your check must fail. This exercise injects the function, so use catch_unwind to inspect the panic rather than marking the check #[should_panic]."###,
        r###"catch_unwind returns an Err when the closure panics. Pass a reference to that error to the provided panic_message helper to read its text."###,
        r###"fn panic_message(error: &Box<dyn std::any::Any + Send>) -> &str { error.downcast_ref::<String>().map(String::as_str).or_else(||error.downcast_ref::<&str>().copied()).unwrap_or("") }

fn check_zero(reserve: fn(u32)) {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn panic_message(error: &Box<dyn std::any::Any + Send>) -> &str { error.downcast_ref::<String>().map(String::as_str).or_else(||error.downcast_ref::<&str>().copied()).unwrap_or("") }

fn check_zero(reserve: fn(u32)) {
    let err = std::panic::catch_unwind(|| reserve(0)).expect_err("zero did not panic"); assert!(panic_message(&err).contains("positive"));
}
"###,
        [
            r###"check_zero(|n| assert!(n > 0, "seat count must be positive"));"###,
            r###"assert!(std::panic::catch_unwind(|| check_zero(|_| {})).is_err());"###,
            r###"assert!(std::panic::catch_unwind(|| check_zero(|_| panic!("database unavailable"))).is_err());"###,
        ],
    ),
    practice!(
        "rb_c11e01_result_practice",
        "rb_c11e01_result",
        r###"Use Result for a non-panicking check"###,
        r###"Verify that a receipt has the expected total. Return Ok(()) if both match, and Err with a message naming both values if they differ. Do not panic."###,
        r###"An if expression can produce Ok or Err; interpolate both numbers in the error message."###,
        r###"fn check_total(actual: u32, expected: u32) -> Result<(), String> {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn check_total(actual: u32, expected: u32) -> Result<(), String> {
    if actual == expected { Ok(()) } else { Err(format!("expected {expected}, got {actual}")) }
}
"###,
        [
            r###"assert_eq!(check_total(53,53),Ok(()));"###,
            r###"assert_eq!(check_total(0,0),Ok(()));"###,
            r###"let e=check_total(12,366).unwrap_err(); assert!(e.contains("12")&&e.contains("366"));"###,
        ],
    ),
    practice!(
        "rb_c11e02_selection_practice",
        "rb_c11e02_selection",
        r###"Select a small test run"###,
        r###"Implement the selection logic for a tiny test launcher. Each entry is (name, ignored). Keep entries whose name contains the filter, and run ignored entries only when include_ignored is true. Return names in input order. An empty filter matches all names."###,
        r###"Separate the name condition from the ignored condition. An ignored test is not automatically included just because its name matches."###,
        r###"fn select_tests<'a>(tests: &[(&'a str, bool)], filter: &str, include_ignored: bool) -> Vec<&'a str> {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn select_tests<'a>(tests: &[(&'a str, bool)], filter: &str, include_ignored: bool) -> Vec<&'a str> {
    tests.iter().filter_map(|&(name, ignored)| (name.contains(filter) && (!ignored || include_ignored)).then_some(name)).collect()
}
"###,
        [
            r###"assert_eq!(select_tests(&[("queue::push",false),("queue::pop",true),("cache::read",false)],"queue",false),["queue::push"]);"###,
            r###"assert_eq!(select_tests(&[("beta",true),("alpha",false),("quiet",true)],"",true),["beta","alpha","quiet"]);"###,
            r###"assert!(select_tests(&[("zip",false)],"missing",true).is_empty());"###,
        ],
    ),
    practice!(
        "rb_c11e03_practice",
        "rb_c11e03",
        r###"Separate an internal rule from public behavior"###,
        r###"Inside fares, implement a private subtotal that multiplies price by unit count, and a public billed function that adds the service fee only for a nonempty order. The provided inner check calls subtotal; the outside checker calls billed. Inputs and totals fit in u32."###,
        r###"A child module can call a private function defined in its parent. The entry point outside the module needs pub."###,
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
    fn subtotal(units: u32, price: u32) -> u32 { units * price }
    pub fn billed(units: u32, price: u32, fee: u32) -> u32 {
        if units == 0 { 0 } else { subtotal(units,price) + fee }
    }
    #[cfg(test)]
    pub fn check_private() { assert_eq!(subtotal(3,9),27); assert_eq!(subtotal(0,18),0); }
}
"###,
        [
            r###"assert_eq!(fares::billed(4,12,7),55);"###,
            r###"assert_eq!(fares::billed(0,500,13),0);"###,
            r###"assert_eq!(fares::billed(2,0,5),5);"###,
            r###"fares::check_private();"###,
        ],
    ),
    practice!(
        "rb_c12e01_practice",
        "rb_c12e01",
        r###"Parse a borrowed CLI request"###,
        r###"Parse the program name followed by exactly a nonempty search term and nonempty filename. Return both from the original argument slice. Reject extra arguments, missing values, and empty term or filename."###,
        r###"The executable name occupies the first slot. Match on the slice length before borrowing its arguments."###,
        r###"fn parse_args<'a>(args: &'a [&str]) -> Result<(&'a str, &'a str), &'static str> {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn parse_args<'a>(args: &'a [&str]) -> Result<(&'a str, &'a str), &'static str> {
    match args { [_, query, path] if !query.is_empty() && !path.is_empty() => Ok((query,path)), _ => Err("expected: search TERM FILE") }
}
"###,
        [
            r###"assert_eq!(parse_args(&["search","word","notes.txt"]),Ok(("word","notes.txt")));"###,
            r###"assert!(parse_args(&["search","word"]).is_err());"###,
            r###"assert!(parse_args(&["search","word","file","extra"]).is_err());"###,
            r###"assert!(parse_args(&["search","","file"]).is_err()); assert!(parse_args(&["search","word",""]).is_err());"###,
        ],
    ),
    practice!(
        "rb_c12e02_practice",
        "rb_c12e02",
        r###"Count nonblank lines in a file"###,
        r###"Read a UTF-8 text file at the given path and count its nonblank lines. A line containing only whitespace is blank. Return file or UTF-8 errors to the caller instead of panicking."###,
        r###"read_to_string can return an io::Error. Use ? before processing lines."###,
        r###"fn count_nonblank(path: &std::path::Path) -> std::io::Result<usize> {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn count_nonblank(path: &std::path::Path) -> std::io::Result<usize> {
    let text = std::fs::read_to_string(path)?; Ok(text.lines().filter(|line| !line.trim().is_empty()).count())
}
"###,
        [
            r###"let p=std::path::Path::new("mixed-lines.txt"); std::fs::write(p,"first\r\n \t\r\nlast\n").unwrap(); assert_eq!(count_nonblank(p).unwrap(),2);"###,
            r###"let p=std::path::Path::new("blank-lines.txt"); std::fs::write(p,"\n\t \n").unwrap(); assert_eq!(count_nonblank(p).unwrap(),0);"###,
            r###"assert_eq!(count_nonblank(std::path::Path::new("missing-file.txt")).unwrap_err().kind(),std::io::ErrorKind::NotFound);"###,
            r###"let p=std::path::Path::new("invalid-text.txt"); std::fs::write(p,[255]).unwrap(); assert_eq!(count_nonblank(p).unwrap_err().kind(),std::io::ErrorKind::InvalidData);"###,
        ],
    ),
    practice!(
        "rb_c12e03_practice",
        "rb_c12e03",
        r###"Validate configuration before doing I/O"###,
        r###"Construct CheckConfig only for a nonblank path and a positive limit. Validate the path first, then parse and validate the limit. Return exactly "missing path" or "invalid limit" for the respective failures. Preserve the supplied path unchanged when returning a valid config."###,
        r###"Keep this a pure constructor. Use parse::<usize>() and turn its error into the configuration message."###,
        r###"#[derive(Debug, PartialEq)] struct CheckConfig { path: String, limit: usize }

fn build_config(path: &str, limit: &str) -> Result<CheckConfig, &'static str> {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"#[derive(Debug, PartialEq)] struct CheckConfig { path: String, limit: usize }

fn build_config(path: &str, limit: &str) -> Result<CheckConfig, &'static str> {
    if path.trim().is_empty() { return Err("missing path"); } let limit = limit.parse::<usize>().map_err(|_| "invalid limit")?; if limit == 0 { return Err("invalid limit"); } Ok(CheckConfig { path: path.to_owned(), limit })
}
"###,
        [
            r###"assert_eq!(build_config("report.txt","5"),Ok(CheckConfig { path:"report.txt".into(),limit:5 }));"###,
            r###"assert_eq!(build_config("\t","bad"),Err("missing path"));"###,
            r###"assert_eq!(build_config("foo","0"),Err("invalid limit")); assert_eq!(build_config("foo","-2"),Err("invalid limit"));"###,
            r###"assert_eq!(build_config("  report.txt","123"),Ok(CheckConfig { path:"  report.txt".into(),limit:123 }));"###,
        ],
    ),
    practice!(
        "rb_c12e04_practice",
        "rb_c12e04",
        r###"Search with exact line numbers"###,
        r###"First think of a test where a matching line follows a blank one. Then implement a case-sensitive search that returns each matching line and its 1-based line number. Keep duplicate matches and their order. An empty query returns no matches."###,
        r###"The counter needs to see every line, including ones you later discard."###,
        r###"fn find_lines<'a>(query: &str, contents: &'a str) -> Vec<(usize, &'a str)> {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn find_lines<'a>(query: &str, contents: &'a str) -> Vec<(usize, &'a str)> {
    if query.is_empty() { return vec![]; } contents.lines().enumerate().filter_map(|(index,line)| line.contains(query).then_some((index+1,line))).collect()
}
"###,
        [
            r###"assert_eq!(find_lines("map","map\n\nMAP\nmap of routes"),[(1,"map"),(4,"map of routes")]);"###,
            r###"assert_eq!(find_lines("a","\r\na\r\na\r\n"),[(2,"a"),(3,"a")]);"###,
            r###"assert!(find_lines("","abc").is_empty()); assert!(find_lines("late","early").is_empty());"###,
        ],
    ),
    practice!(
        "rb_c12e05_practice",
        "rb_c12e05",
        r###"Read a setting without mutating the environment"###,
        r###"Given the optional value of CASE_MODE, choose search behavior. Missing or "sensitive" is case-sensitive; "insensitive" ignores ASCII letter case; any other value returns Err("invalid CASE_MODE"). Return whether text contains query with that behavior. The caller will read the real environment; your function has no global state."###,
        r###"Decide the mode before transforming the strings. to_ascii_lowercase keeps non-ASCII letters unchanged."###,
        r###"fn matches_query(text: &str, query: &str, mode: Option<&str>) -> Result<bool, &'static str> {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn matches_query(text: &str, query: &str, mode: Option<&str>) -> Result<bool, &'static str> {
    match mode { None | Some("sensitive") => Ok(text.contains(query)), Some("insensitive") => Ok(text.to_ascii_lowercase().contains(&query.to_ascii_lowercase())), _ => Err("invalid CASE_MODE") }
}
"###,
        [
            r###"assert_eq!(matches_query("Gate 2","gate",None),Ok(false));"###,
            r###"assert_eq!(matches_query("Gate 2","gAtE",Some("insensitive")),Ok(true));"###,
            r###"assert_eq!(matches_query("Gate 2","Gate",Some("sensitive")),Ok(true));"###,
            r###"assert_eq!(matches_query("Étage","étage",Some("insensitive")),Ok(false)); assert_eq!(matches_query("word","word",Some("other")),Err("invalid CASE_MODE"));"###,
        ],
    ),
    practice!(
        "rb_c12e06_practice",
        "rb_c12e06",
        r###"Keep errors out of the result stream"###,
        r###"Write a result to one of two supplied writers. For Ok, write the value and a newline to results. For Err, write "error: " followed by the message and a newline to errors. The other writer must stay untouched, and writer errors must propagate."###,
        r###"Pass either std::io::stdout or stderr in production. The checker passes in-memory writers."###,
        r###"fn report(result: Result<&str, &str>, results: &mut dyn std::io::Write, errors: &mut dyn std::io::Write) -> std::io::Result<()> {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn report(result: Result<&str, &str>, results: &mut dyn std::io::Write, errors: &mut dyn std::io::Write) -> std::io::Result<()> {
    match result { Ok(v) => writeln!(results,"{v}"), Err(e) => writeln!(errors,"error: {e}") }
}
"###,
        [
            r###"let(mut out,mut err)=(vec![],vec![]); report(Ok("found 2"), &mut out, &mut err).unwrap(); assert_eq!(out,b"found 2\n"); assert!(err.is_empty());"###,
            r###"let(mut out,mut err)=(vec![],vec![]); report(Err("bad path"), &mut out, &mut err).unwrap(); assert!(out.is_empty()); assert_eq!(err,b"error: bad path\n");"###,
            r###"struct Fails; impl std::io::Write for Fails {fn write(&mut self,_:&[u8])->std::io::Result<usize>{Err(std::io::ErrorKind::BrokenPipe.into())} fn flush(&mut self)->std::io::Result<()>{Ok(())}} assert_eq!(report(Ok("hit"), &mut Fails, &mut vec![]).unwrap_err().kind(),std::io::ErrorKind::BrokenPipe);"###,
        ],
    ),
    practice!(
        "rb_c13e01_practice",
        "rb_c13e01",
        r###"Call the fallback only when needed"###,
        r###"Return the preferred seat label when present, without calling fallback. Otherwise call fallback exactly once and return its label. Use Option's lazy default operation."###,
        r###"A method ending in _else receives a closure instead of an already evaluated value."###,
        r###"fn choose_seat(preferred: Option<String>, fallback: impl FnOnce() -> String) -> String {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn choose_seat(preferred: Option<String>, fallback: impl FnOnce() -> String) -> String {
    preferred.unwrap_or_else(fallback)
}
"###,
        [
            r###"assert_eq!(choose_seat(Some("12A".into()),|| panic!("fallback was called")),"12A");"###,
            r###"let fallback=String::from("4C"); assert_eq!(choose_seat(None, || fallback),"4C");"###,
            r###"let mut calls=0; assert_eq!(choose_seat(None,||{calls+=1; String::new()}),""); assert_eq!(calls,1);"###,
        ],
    ),
    practice!(
        "rb_c13e01_types_practice",
        "rb_c13e01_types",
        r###"Write a typed conversion closure"###,
        r###"Use a closure with an explicitly annotated input and output type to convert tenths of degrees to f64 degrees. Apply the same closure to each of the two inputs."###,
        r###"Try the closure form |value: i32| -> f64 { ... }. Convert the integer before dividing."###,
        r###"fn temperatures(first: i32, second: i32) -> (f64, f64) {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn temperatures(first: i32, second: i32) -> (f64, f64) {
    let degrees = |tenths: i32| -> f64 { f64::from(tenths) / 10.0 }; (degrees(first), degrees(second))
}
"###,
        [
            r###"assert_eq!(temperatures(125,-35),(12.5,-3.5));"###,
            r###"assert_eq!(temperatures(0,1),(0.0,0.1));"###,
            r###"assert_eq!(temperatures(100,-250),(10.0,-25.0));"###,
        ],
    ),
    practice!(
        "rb_c13e01_captures_practice",
        "rb_c13e01_captures",
        r###"Return a prefixing closure"###,
        r###"Return a reusable closure that prefixes an incoming tag with the given owned prefix. The closure must keep working after make_tagger returns, and it should support many calls without consuming its prefix."###,
        r###"Use move to move the prefix into the closure rather than leaving it borrowed from a returning function."###,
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
            r###"let tag=make_tagger("CAI-".into()); assert_eq!(tag("01"),"CAI-01"); assert_eq!(tag("02"),"CAI-02");"###,
            r###"let prefix=String::from("✈"); let tag=make_tagger(prefix); assert_eq!(tag(""),"✈");"###,
            r###"let tag=make_tagger(String::new()); assert_eq!(tag("plain"),"plain");"###,
        ],
    ),
    practice!(
        "rb_c13e01_sort_practice",
        "rb_c13e01_sort",
        r###"Sort by two fields"###,
        r###"Sort each (name, minutes) entry by duration, shortest first. If two durations are equal, sort those names alphabetically. Mutate the given slice."###,
        r###"A tuple can be an ordered key from a closure; place the primary key first."###,
        r###"fn order_tickets(rows: &mut [(&str, u32)]) {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn order_tickets(rows: &mut [(&str, u32)]) {
    rows.sort_by_key(|&(name, minutes)| (minutes,name));
}
"###,
        [
            r###"let mut a=[("Zoe",8),("Ada",8),("Sam",2)]; order_tickets(&mut a); assert_eq!(a,[("Sam",2),("Ada",8),("Zoe",8)]);"###,
            r###"let mut a=[("A",99),("A",0),("B",1)]; order_tickets(&mut a); assert_eq!(a,[("A",0),("B",1),("A",99)]);"###,
            r###"order_tickets(&mut []);"###,
        ],
    ),
    practice!(
        "rb_c13e02_practice",
        "rb_c13e02",
        r###"Peek at one item, then consume the rest"###,
        r###"For a borrowed number slice, return its first item as an Option and the sum of all remaining items. Use the same iterator after extracting the first item; do not include the first item in the sum. The sum fits i32."###,
        r###"Call next on a mutable iterator before calling sum on what remains."###,
        r###"fn split_total(values: &[i32]) -> (Option<i32>, i32) {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn split_total(values: &[i32]) -> (Option<i32>, i32) {
    let mut iter=values.iter().copied(); let first=iter.next(); (first,iter.sum())
}
"###,
        [
            r###"assert_eq!(split_total(&[]),(None,0));"###,
            r###"assert_eq!(split_total(&[50]),(Some(50),0));"###,
            r###"assert_eq!(split_total(&[6,-2,5,-4]),(Some(6),-1));"###,
        ],
    ),
    practice!(
        "rb_c13e02_map_practice",
        "rb_c13e02_map",
        r###"Return a genuinely lazy adapter"###,
        r###"Return an iterator of adjusted values. Apply adjust exactly when each value is pulled, including repeated inputs, and only once per pulled item. Do not collect first."###,
        r###"Use map as the returned iterator rather than collecting into a temporary vector."###,
        r###"fn adjusted<'a>(values: &'a [i32], adjust: impl FnMut(i32) -> i32 + 'a) -> impl Iterator<Item = i32> + 'a {
    std::iter::once_with(|| todo!("Replace this placeholder iterator"))
}
"###,
        "",
        r###"fn adjusted<'a>(values: &'a [i32], adjust: impl FnMut(i32) -> i32 + 'a) -> impl Iterator<Item = i32> + 'a {
    values.iter().copied().map(adjust)
}
"###,
        [
            r###"let mut calls=0; let mut it=adjusted(&[2,4,6],|v|{calls+=1; v*3}); assert_eq!(it.next(),Some(6)); drop(it); assert_eq!(calls,1);"###,
            r###"let calls=std::cell::Cell::new(0); let it=adjusted(&[1,1],|v|{calls.set(calls.get()+1);v+10}); assert_eq!(calls.get(),0); assert_eq!(it.collect::<Vec<_>>(),[11,11]); assert_eq!(calls.get(),2);"###,
            r###"assert_eq!(adjusted(&[], |_| panic!()).next(),None);"###,
        ],
    ),
    practice!(
        "rb_c13e02_filter_practice",
        "rb_c13e02_filter",
        r###"Retain matching owned records"###,
        r###"Take ownership of route records (destination, available seats). Return the original records with at least min seats, retaining order and duplicates. Move the kept strings rather than rebuilding them."###,
        r###"into_iter consumes the vector. The filter closure examines a borrowed item but the iterator yields the original owned record."###,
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
            r###"let first=String::from("CAI"); let p=first.as_ptr(); let r=with_capacity(vec![(first,5),("ATH".into(),1),("CAI".into(),7)],5); assert_eq!(r,[(String::from("CAI"),5),(String::from("CAI"),7)]); assert_eq!(r[0].0.as_ptr(),p);"###,
            r###"assert!(with_capacity(vec![("ASW".into(),2)],3).is_empty());"###,
            r###"assert_eq!(with_capacity(vec![("ASW".into(),0)],0).len(),1);"###,
        ],
    ),
    practice!(
        "rb_c13e03_practice",
        "rb_c13e03",
        r###"Consume arguments without building a vector"###,
        r###"Read program, term, and path from an iterator that owns each String. Return (term, path) when exactly those three arguments exist; reject missing and extra values. Read only through the first unexpected argument; the input can be lazy."###,
        r###"Call next for the executable, term, and path. One additional call is enough to detect an extra."###,
        r###"fn read_arguments(mut args: impl Iterator<Item = String>) -> Result<(String, String), &'static str> {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn read_arguments(mut args: impl Iterator<Item = String>) -> Result<(String, String), &'static str> {
    let missing="expected SEARCH TERM FILE"; args.next().ok_or(missing)?; let term=args.next().ok_or(missing)?; let path=args.next().ok_or(missing)?; if args.next().is_some() { Err(missing) } else { Ok((term,path)) }
}
"###,
        [
            r###"assert_eq!(read_arguments(["find","sea","routes"].into_iter().map(String::from)),Ok(("sea".into(),"routes".into())));"###,
            r###"assert!(read_arguments(["find","sea"].into_iter().map(String::from)).is_err());"###,
            r###"let extra=["find","sea","routes","extra"].into_iter().map(String::from).chain(std::iter::from_fn(||panic!("consumed after first extra"))); assert!(read_arguments(extra).is_err());"###,
        ],
    ),
    practice!(
        "rb_c13e04_practice",
        "rb_c13e04",
        r###"Match an accumulator using an iterator"###,
        r###"Implement the same operation two ways: sum only values greater than a threshold, returning i64. Write one version as a loop and the other as an iterator chain. Both must work on every supplied slice, including sums beyond the i32 range."###,
        r###"Convert each selected value to i64 before adding. Compare the two versions on boundary cases."###,
        r###"fn loop_total(values: &[i32], threshold: i32) -> i64 {
    todo!()
}

fn iterator_total(values: &[i32], threshold: i32) -> i64 {
    todo!()
}
"###,
        "",
        r###"fn loop_total(values: &[i32], threshold: i32) -> i64 {
    let mut total=0; for &v in values { if v>threshold { total+=i64::from(v); } } total
}
fn iterator_total(values: &[i32], threshold: i32) -> i64 {
    values.iter().copied().filter(|&v|v>threshold).map(i64::from).sum()
}
"###,
        [
            r###"assert_eq!(loop_total(&[2,5,6,-1],5),6); assert_eq!(iterator_total(&[2,5,6,-1],5),6);"###,
            r###"assert_eq!(loop_total(&[], -1),0); assert_eq!(iterator_total(&[], -1),0);"###,
            r###"let v=[i32::MAX,i32::MAX,-1]; assert_eq!(loop_total(&v,0),4_294_967_294); assert_eq!(iterator_total(&v,0),4_294_967_294);"###,
            r###"assert_eq!(loop_total(&[-2,-1],-3),-3); assert_eq!(iterator_total(&[-2,-1],-3),-3);"###,
        ],
    ),
    practice!(
        "rb_c14e01_practice",
        "rb_c14e01",
        r###"Choose build-mode diagnostics"###,
        r###"Make diagnostics include a numeric item count only when the binary was compiled with debug assertions. For debug assertions enabled return "items=N"; otherwise return "ready". Do not infer the mode from runtime environment or call cargo."###,
        r###"cfg!(debug_assertions) reports the assertion configuration at compile time; a Cargo profile can override the default."###,
        r###"fn diagnostics(items: usize) -> String {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn diagnostics(items: usize) -> String {
    if cfg!(debug_assertions) { format!("items={items}") } else { "ready".into() }
}
"###,
        [
            r###"let expected=if cfg!(debug_assertions) {"items=12"} else {"ready"}; assert_eq!(diagnostics(12),expected);"###,
            r###"let expected=if cfg!(debug_assertions) {"items=0"} else {"ready"}; assert_eq!(diagnostics(0),expected);"###,
            r###"assert_eq!(diagnostics(9876).contains("9876"),cfg!(debug_assertions));"###,
        ],
    ),
    practice!(
        "rb_c14e02_practice",
        "rb_c14e02",
        r###"Expose a small API without duplicating it"###,
        r###"Re-export the existing Timer as crate::Duration and hours as crate::hours, while keeping units internal. Add a short doc comment to the public API if helpful. Both public names must use the exact existing type and function, not wrappers."###,
        r###"Use pub use with as to rename a public item on export, leaving helper modules private."###,
        r###"mod units {
    #[derive(Debug, PartialEq)]
    pub struct Timer { pub minutes: u32 }
    pub fn hours(count: u32) -> Timer { Timer { minutes: count * 60 } }
}

// Export the two public names here.
"###,
        "",
        r###"mod units {
    #[derive(Debug, PartialEq)]
    pub struct Timer { pub minutes: u32 }
    pub fn hours(count: u32) -> Timer { Timer { minutes: count * 60 } }
}
pub use units::{Timer as Duration, hours};
"###,
        [
            r###"let duration: crate::Duration=crate::hours(2); assert_eq!(duration,crate::units::Timer{minutes:120});"###,
            r###"assert_eq!(crate::hours(0).minutes,0);"###,
            r###"let function:fn(u32)->crate::units::Timer=crate::hours; assert_eq!(function as usize,crate::units::hours as fn(u32)->crate::units::Timer as usize);"###,
        ],
    ),
    practice!(
        "rb_c14e05_practice",
        "rb_c14e05",
        r###"Discover Cargo-style extensions"###,
        r###"Transform a list of available executable names into plugin subcommands. Only names starting with cargo- and a nonempty suffix count. Return each suffix once, sorted. Do not spawn an executable."###,
        r###"strip_prefix extracts the whole suffix, so internal hyphens should be preserved."###,
        r###"fn list_plugins<'a>(executables: &[&'a str]) -> Vec<&'a str> {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn list_plugins<'a>(executables: &[&'a str]) -> Vec<&'a str> {
    let mut plugins=executables.iter().filter_map(|n|n.strip_prefix("cargo-")).filter(|s|!s.is_empty()).collect::<Vec<_>>(); plugins.sort_unstable(); plugins.dedup(); plugins
}
"###,
        [
            r###"assert_eq!(list_plugins(&["cargo-watch","cargo","cargo-edit","cargo-watch","cargo-"]),["edit","watch"]);"###,
            r###"assert_eq!(list_plugins(&["not-cargo-check","cargo-bin-tools"]),["bin-tools"]);"###,
            r###"assert!(list_plugins(&["gcc","cargo-","cargo"]).is_empty());"###,
        ],
    ),
    practice!(
        "rb_c15e01_practice",
        "rb_c15e01",
        r###"Box a recursive tree branch"###,
        r###"The recursive tree shape is already provided. Write split to keep the lower and upper subtrees in separate boxes, in that order. Then implement total to sum every leaf value; given totals fit i64."###,
        r###"Use Box<Node> for the fields, not a direct Node inside Node. Pattern-match on &self in total."###,
        r###"enum Node {
    Leaf(i64),
    Split(Box<Node>, Box<Node>),
}

impl Node {
    fn split(low: Node, high: Node) -> Node { todo!() }
    fn total(&self) -> i64 { todo!() }
}
"###,
        "",
        r###"enum Node { Leaf(i64), Split(Box<Node>,Box<Node>) }
impl Node {
    fn split(low: Node, high: Node) -> Node { Node::Split(Box::new(low),Box::new(high)) }
    fn total(&self) -> i64 { match self { Self::Leaf(n)=>*n, Self::Split(low,high)=>low.total()+high.total() } }
}
"###,
        [
            r###"let t=Node::split(Node::Leaf(2),Node::Leaf(7)); let Node::Split(low,high)=t else{panic!("expected a split")}; let _: &Box<Node>=&low; let _: &Box<Node>=&high; assert_eq!(low.total(),2); assert_eq!(high.total(),7);"###,
            r###"let t=Node::split(Node::split(Node::Leaf(-9),Node::Leaf(14)),Node::Leaf(-3)); assert_eq!(t.total(),2);"###,
            r###"assert_eq!(Node::Leaf(0).total(),0);"###,
        ],
    ),
    practice!(
        "rb_c15e02_practice",
        "rb_c15e02",
        r###"Make a wrapper transparently borrow its value"###,
        r###"Implement Deref and DerefMut for Slot<T>. The wrapper must let callers borrow or update the contained value through dereference, without replacing or cloning it."###,
        r###"Both methods return a reference to field .0. Deref declares the associated Target type; DerefMut uses the same Target."###,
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
impl<T> Deref for Slot<T> { type Target=T; fn deref(&self)->&T { &self.0 } }
impl<T> DerefMut for Slot<T> { fn deref_mut(&mut self)->&mut T { &mut self.0 } }
"###,
        [
            r###"let mut slot=Slot(String::from("gate")); let borrowed: &str=&slot; assert_eq!(borrowed,"gate"); slot.push_str(" A"); assert_eq!(&**slot,"gate A");"###,
            r###"let mut n=Slot(4); *n+=3; assert_eq!(*n,7);"###,
            r###"let slot=Slot(vec![2,4,8]); let values: &[i32]=&slot; assert_eq!(values,[2,4,8]);"###,
        ],
    ),
    practice!(
        "rb_c15e03_practice",
        "rb_c15e03",
        r###"Record cleanup exactly when a lease drops"###,
        r###"Implement Drop for Lease so it appends its name to the supplied log exactly once when dropped. Keep the log untouched until cleanup. Don't call cleanup manually."###,
        r###"The hook gets &mut self. Borrow the shared RefCell mutably inside drop."###,
        r###"use std::cell::RefCell;

struct Lease<'a> {
    name: &'static str,
    log: &'a RefCell<Vec<&'static str>>,
}

// Implement Drop here.
"###,
        "",
        r###"use std::cell::RefCell;
struct Lease<'a> { name: &'static str, log: &'a RefCell<Vec<&'static str>> }
impl Drop for Lease<'_> { fn drop(&mut self) { self.log.borrow_mut().push(self.name); } }
"###,
        [
            r###"let log=std::cell::RefCell::new(vec![]); let lease=Lease{name:"packet", log:&log}; assert!(log.borrow().is_empty()); drop(lease); assert_eq!(*log.borrow(),["packet"]);"###,
            r###"let log=std::cell::RefCell::new(vec![]); { let _outer=Lease{name:"first",log:&log}; let _inner=Lease{name:"second",log:&log}; } assert_eq!(*log.borrow(),["second","first"]);"###,
            r###"let log=std::cell::RefCell::new(vec!["existing"]); {let _lease=Lease{name:"",log:&log};} assert_eq!(*log.borrow(),["existing",""]);"###,
        ],
    ),
    practice!(
        "rb_c15e04_practice",
        "rb_c15e04",
        r###"Share one allocation by identity"###,
        r###"Make count new Rc handles that all own the exact same allocation as source. The caller's handle should remain usable. For count zero, do not change the reference count."###,
        r###"Clone the Rc handle, not the String behind it. Rc::ptr_eq can distinguish the two."###,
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
            r###"let source=std::rc::Rc::new("route".into()); let shared=share(&source,3); assert_eq!(shared.len(),3); assert!(shared.iter().all(|s|std::rc::Rc::ptr_eq(s,&source))); assert_eq!(std::rc::Rc::strong_count(&source),4); drop(shared); assert_eq!(std::rc::Rc::strong_count(&source),1);"###,
            r###"let source=std::rc::Rc::new("".into()); assert!(share(&source,0).is_empty()); assert_eq!(std::rc::Rc::strong_count(&source),1);"###,
            r###"let source=std::rc::Rc::new("other".into()); let shared=share(&source,1); assert!(std::rc::Rc::ptr_eq(&shared[0],&source));"###,
        ],
    ),
    practice!(
        "rb_c15e05_practice",
        "rb_c15e05",
        r###"Record calls through an immutable interface"###,
        r###"Implement EventSink for Capture. The trait only gives record an &self receiver. Store an owned copy of each supplied event in the RefCell, keeping order and duplicate labels."###,
        r###"Take a short borrow_mut of events when appending; don't store borrowed strings."###,
        r###"use std::cell::RefCell;

trait EventSink { fn record(&self, message: &str); }

#[derive(Default)]
struct Capture { events: RefCell<Vec<String>> }

impl EventSink for Capture {
    fn record(&self, message: &str) {
        todo!()
    }
}
"###,
        "",
        r###"use std::cell::RefCell;
trait EventSink { fn record(&self, message: &str); }
#[derive(Default)]
struct Capture { events: RefCell<Vec<String>> }
impl EventSink for Capture { fn record(&self,message:&str) { self.events.borrow_mut().push(message.to_owned()); } }
"###,
        [
            r###"let c=Capture::default(); c.record("start"); c.record("start"); c.record("stop"); assert_eq!(*c.events.borrow(),["start","start","stop"]);"###,
            r###"let c=Capture::default(); let msg=String::from("queued"); c.record(&msg); drop(msg); assert_eq!(*c.events.borrow(),["queued"]);"###,
            r###"let c=Capture::default(); c.record(""); assert_eq!(*c.events.borrow(),[""]);"###,
        ],
    ),
    practice!(
        "rb_c15e06_practice",
        "rb_c15e06",
        r###"Break an ownership loop"###,
        r###"Implement disconnect. Both Link values may point strongly to each other. Remove both stored peer links, leaving the caller's handles alone and freeing the cycle when the final external handles drop. A missing link or two handles to the same node must also work."###,
        r###"Apply a short mutable borrow to each peer cell in turn. Don't hold both borrows at once."###,
        r###"struct Link { peer: std::cell::RefCell<Option<std::rc::Rc<Link>>> }

fn disconnect(a: &std::rc::Rc<Link>, b: &std::rc::Rc<Link>) {
    todo!("Replace this with your code");
}
"###,
        r###"fn new_link() -> std::rc::Rc<Link> { std::rc::Rc::new(Link{peer:std::cell::RefCell::new(None)}) }"###,
        r###"struct Link { peer: std::cell::RefCell<Option<std::rc::Rc<Link>>> }

fn disconnect(a: &std::rc::Rc<Link>, b: &std::rc::Rc<Link>) {
    a.peer.borrow_mut().take(); b.peer.borrow_mut().take();
}
"###,
        [
            r###"let a=new_link(); let b=new_link(); *a.peer.borrow_mut()=Some(b.clone()); *b.peer.borrow_mut()=Some(a.clone()); let weak=std::rc::Rc::downgrade(&a); disconnect(&a,&b); assert!(a.peer.borrow().is_none()&&b.peer.borrow().is_none()); assert_eq!(std::rc::Rc::strong_count(&a),1); drop(a); drop(b); assert!(weak.upgrade().is_none());"###,
            r###"let a=new_link(); *a.peer.borrow_mut()=Some(a.clone()); disconnect(&a,&a); assert!(a.peer.borrow().is_none()); assert_eq!(std::rc::Rc::strong_count(&a),1);"###,
            r###"let a=new_link(); let b=new_link(); *b.peer.borrow_mut()=Some(a.clone()); disconnect(&a,&b); assert!(b.peer.borrow().is_none());"###,
        ],
    ),
    practice!(
        "rb_c15e06_weak_parent_practice",
        "rb_c15e06_weak_parent",
        r###"Install a non-owning parent link"###,
        r###"Store a weak reference to parent inside child. Replacing a parent should release the old weak link. Reading the child's link after the current parent drops must return None, even while the child still exists."###,
        r###"Rc::downgrade creates Weak without incrementing the strong count; assign it through the RefCell."###,
        r###"struct Node { parent: std::cell::RefCell<std::rc::Weak<Node>> }

fn attach(child: &std::rc::Rc<Node>, parent: &std::rc::Rc<Node>) {
    todo!("Replace this with your code");
}
"###,
        r###"fn node() -> std::rc::Rc<Node> { std::rc::Rc::new(Node { parent: std::cell::RefCell::new(std::rc::Weak::new()) }) }"###,
        r###"struct Node { parent: std::cell::RefCell<std::rc::Weak<Node>> }

fn attach(child: &std::rc::Rc<Node>, parent: &std::rc::Rc<Node>) {
    *child.parent.borrow_mut()=std::rc::Rc::downgrade(parent);
}
"###,
        [
            r###"let parent=node(); let child=node(); attach(&child,&parent); let current=child.parent.borrow().upgrade().unwrap(); assert!(std::rc::Rc::ptr_eq(&current,&parent)); drop(current); assert_eq!(std::rc::Rc::strong_count(&parent),1); drop(parent); assert!(child.parent.borrow().upgrade().is_none());"###,
            r###"let a=node(); let b=node(); let child=node(); attach(&child,&a); attach(&child,&b); assert_eq!(std::rc::Rc::weak_count(&a),0); assert_eq!(std::rc::Rc::weak_count(&b),1); assert!(std::rc::Rc::ptr_eq(&child.parent.borrow().upgrade().unwrap(),&b));"###,
            r###"let a=node(); attach(&a,&a); assert_eq!(std::rc::Rc::strong_count(&a),1);"###,
        ],
    ),
    practice!(
        "rb_c16e01_practice",
        "rb_c16e01",
        r###"Join a worker and keep its result"###,
        r###"Run job on a new thread, wait for that worker, and return the value from joining it. If the worker panics, return the join error to the caller rather than panicking yourself."###,
        r###"thread::spawn returns a JoinHandle. Its join method already has the Result form you need."###,
        r###"fn finish_job(job: fn() -> u32) -> std::thread::Result<u32> {
    todo!("Replace this with your code");
}
"###,
        r###"std::thread_local! { static THREAD_MARK: std::cell::Cell<u8> = const { std::cell::Cell::new(0) }; }"###,
        r###"fn finish_job(job: fn() -> u32) -> std::thread::Result<u32> {
    std::thread::spawn(job).join()
}
"###,
        [
            r###"assert_eq!(finish_job(|| 31).unwrap(),31);"###,
            r###"fn worker()->u32 { let n=THREAD_MARK.with(|mark|mark.get()); n as u32 } THREAD_MARK.with(|mark|mark.set(91)); assert_eq!(finish_job(worker).unwrap(),0);"###,
            r###"assert!(finish_job(||panic!("worker failed")).is_err());"###,
        ],
    ),
    practice!(
        "rb_c16e01_move_practice",
        "rb_c16e01_move",
        r###"Move a batch into a worker"###,
        r###"Move the owned batch into a new thread and return a JoinHandle. The worker should consume the batch and return the total UTF-8 byte length of all strings. Do not keep a cloned copy of the batch."###,
        r###"Use a move closure. String::len is bytes, as opposed to chars().count()."###,
        r###"fn measure(batch: Vec<String>) -> std::thread::JoinHandle<usize> {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn measure(batch: Vec<String>) -> std::thread::JoinHandle<usize> {
    std::thread::spawn(move || batch.into_iter().map(|s|s.len()).sum())
}
"###,
        [
            r###"let h=measure(vec!["CAI".into(),"AMS".into()]); assert_eq!(h.join().unwrap(),6);"###,
            r###"assert_eq!(measure(vec![]).join().unwrap(),0);"###,
            r###"assert_eq!(measure(vec!["é".into(),"🚀".into(),"".into()]).join().unwrap(),6);"###,
        ],
    ),
    practice!(
        "rb_c16e02_practice",
        "rb_c16e02",
        r###"Produce owned messages over a channel"###,
        r###"Start a producer thread and return the receiving end of a channel. The producer must send the owned labels in input order and disconnect when finished. If the receiver goes away early, end the producer quietly."###,
        r###"Move both the sender and vector into the worker. Return the receiver without waiting for the learner to read it."###,
        r###"fn stream_labels(labels: Vec<String>) -> std::sync::mpsc::Receiver<String> {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn stream_labels(labels: Vec<String>) -> std::sync::mpsc::Receiver<String> {
    let (tx,rx)=std::sync::mpsc::channel(); std::thread::spawn(move || { for entry in labels { if tx.send(entry).is_err() { break; } } }); rx
}
"###,
        [
            r###"let first=String::from("first"); let pointer=first.as_ptr(); let rx=stream_labels(vec![first,"last".into()]); let label=rx.recv().unwrap(); assert_eq!(label,"first"); assert_eq!(label.as_ptr(),pointer); assert_eq!(rx.recv().unwrap(),"last"); assert!(rx.recv().is_err());"###,
            r###"assert!(stream_labels(vec![]).recv().is_err());"###,
            r###"let mut r=stream_labels(vec!["é".into(),"é".into()]).into_iter(); assert_eq!(r.next().as_deref(),Some("é")); assert_eq!(r.next().as_deref(),Some("é")); assert_eq!(r.next(),None);"###,
        ],
    ),
    practice!(
        "rb_c16e02_two_senders_practice",
        "rb_c16e02_two_senders",
        r###"Combine two producers without relying on timing"###,
        r###"Spawn two workers, each reporting its own label and values through one channel. Return the combined values sorted by label, then by number. Keep duplicates. Do not assume that one worker sends before the other."###,
        r###"Clone the sending handle. Once there are no sending handles left, collecting the receiver finishes."###,
        r###"fn merge_reports(first: Vec<u32>, second: Vec<u32>) -> Vec<(u8, u32)> {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn merge_reports(first: Vec<u32>, second: Vec<u32>) -> Vec<(u8, u32)> {
    let (tx,rx)=std::sync::mpsc::channel(); let extra=tx.clone(); let a=std::thread::spawn(move || for value in first { tx.send((1,value)).unwrap(); }); let b=std::thread::spawn(move || for value in second { extra.send((2,value)).unwrap(); }); let mut values=rx.into_iter().collect::<Vec<_>>(); a.join().unwrap(); b.join().unwrap(); values.sort_unstable(); values
}
"###,
        [
            r###"assert_eq!(merge_reports(vec![7,2,7],vec![3,2]),[(1,2),(1,7),(1,7),(2,2),(2,3)]);"###,
            r###"assert_eq!(merge_reports(vec![],vec![5]),[(2,5)]);"###,
            r###"assert!(merge_reports(vec![],vec![]).is_empty());"###,
        ],
    ),
    practice!(
        "rb_c16e03_practice",
        "rb_c16e03",
        r###"Spend from a locked balance"###,
        r###"Lock the shared balance, subtract cost only if there is enough, and return the updated balance on success. An insufficient balance must leave the value unchanged and return None. Cost may be zero; the checker will not provide a poisoned lock."###,
        r###"The mutex guard dereferences to the stored u32. Check and update while the same guard is held."###,
        r###"fn spend(balance: &std::sync::Mutex<u32>, cost: u32) -> Option<u32> {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn spend(balance: &std::sync::Mutex<u32>, cost: u32) -> Option<u32> {
    let mut bound=balance.lock().unwrap(); if *bound<cost { return None; } *bound-=cost; Some(*bound)
}
"###,
        [
            r###"let balance=std::sync::Mutex::new(9); assert_eq!(spend(&balance,5),Some(4)); assert_eq!(*balance.try_lock().unwrap(),4);"###,
            r###"let balance=std::sync::Mutex::new(3); assert_eq!(spend(&balance,4),None); assert_eq!(*balance.try_lock().unwrap(),3);"###,
            r###"let balance=std::sync::Mutex::new(2); assert_eq!(spend(&balance,2),Some(0)); assert_eq!(spend(&balance,0),Some(0));"###,
        ],
    ),
    practice!(
        "rb_c16e03_shared_counter_practice",
        "rb_c16e03_shared_counter",
        r###"Combine counters from every worker"###,
        r###"Give each worker its assigned group of signed adjustments. All workers must update the same Arc<Mutex<i64>> balance. Start at initial, join all workers, and return the final balance. The supplied totals fit in i64."###,
        r###"Clone the Arc into each thread. Join all handles before reading the balance."###,
        r###"fn joined_balance(initial: i64, groups: Vec<Vec<i64>>) -> i64 {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn joined_balance(initial: i64, groups: Vec<Vec<i64>>) -> i64 {
    let balance=std::sync::Arc::new(std::sync::Mutex::new(initial)); let handles:Vec<_>=groups.into_iter().map(|group| { let balance=balance.clone(); std::thread::spawn(move || { for delta in group { *balance.lock().unwrap()+=delta; } }) }).collect(); for handle in handles { handle.join().unwrap(); } *balance.lock().unwrap()
}
"###,
        [
            r###"assert_eq!(joined_balance(20,vec![vec![-5,3],vec![8,-2],vec![]]),24);"###,
            r###"assert_eq!(joined_balance(-9,vec![]),-9);"###,
            r###"assert_eq!(joined_balance(100,vec![vec![1;1000];8]),8100);"###,
        ],
    ),
    practice!(
        "rb_c16e04_practice",
        "rb_c16e04",
        r###"Share one generic input across scoped workers"###,
        r###"Use two scoped threads to run read on two shared borrows of the same value. Return the pair of results. Keep the Sync and Send bounds, and do not require T to be Clone or owned by the function."###,
        r###"thread::scope allows worker borrows to outlive the closure that launches them but not the scope. A shared &T can travel to a thread when T is Sync."###,
        r###"fn read_twice<T: Sync, R: Send>(value: &T, read: impl Fn(&T) -> R + Sync) -> (R, R) {
    todo!("Replace this with your code");
}
"###,
        "",
        r###"fn read_twice<T: Sync, R: Send>(value: &T, read: impl Fn(&T) -> R + Sync) -> (R, R) {
    std::thread::scope(|scope| { let a=scope.spawn(|| read(value)); let b=scope.spawn(|| read(value)); (a.join().unwrap(),b.join().unwrap()) })
}
"###,
        [
            r###"let s=String::from("sector"); assert_eq!(read_twice(&s,|v|v.len()),(6,6));"###,
            r###"let caller=std::thread::current().id(); let (a,b)=read_twice(&42, |_| std::thread::current().id()); assert_ne!(a,caller); assert_ne!(b,caller); assert_ne!(a,b);"###,
            r###"let test=std::sync::Mutex::new(4); let (a,b)=read_twice(&test,|v| { let mut n=v.lock().unwrap(); *n+=2; *n }); assert_eq!(a+b,14); assert_eq!(*test.lock().unwrap(),8);"###,
        ],
    ),
];
