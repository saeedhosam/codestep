use crate::curriculum::{CourseBundle, EpisodeData, RunnerConfig, RunnerKind, SeasonData};
use crate::glossary::{TokenDoc, palette};
use std::borrow::Cow;
use std::collections::HashMap;

fn rdoc(badge: &'static str, title: &'static str, summary: &'static str, accent: u32) -> TokenDoc {
    TokenDoc {
        badge: Cow::Borrowed(badge),
        title: Cow::Borrowed(title),
        summary: Cow::Borrowed(summary),
        accent,
    }
}

fn rust_book_glossary() -> HashMap<String, TokenDoc> {
    let entries: &[(&str, TokenDoc)] = &[
        (
            "println!",
            rdoc(
                "MACRO",
                "println!",
                "Prints formatted text to stdout followed by a newline. Uses `{}` for Display formatting and `{:?}` for Debug.",
                palette::ACCENT_CYAN,
            ),
        ),
        (
            "format!",
            rdoc(
                "MACRO",
                "format!",
                "Builds and returns an owned `String` using the same formatting syntax as `println!`.",
                palette::ACCENT_CYAN,
            ),
        ),
        (
            "vec!",
            rdoc(
                "MACRO",
                "vec!",
                "Creates a heap-allocated `Vec<T>` initialized with the given elements.",
                palette::ACCENT_CYAN,
            ),
        ),
        (
            "mut",
            rdoc(
                "KEYWORD",
                "mut",
                "Opt-in mutability. Bindings and references in Rust are immutable by default unless marked `mut`.",
                palette::ACCENT_AMBER,
            ),
        ),
        (
            "loop",
            rdoc(
                "CONTROL",
                "loop",
                "Infinite loop that can return a value via `break value;`.",
                palette::ACCENT_PURPLE,
            ),
        ),
        (
            "break",
            rdoc(
                "CONTROL",
                "break",
                "Exits the enclosing loop immediately, optionally yielding a value from a `loop` expression.",
                palette::ACCENT_PURPLE,
            ),
        ),
        (
            "match",
            rdoc(
                "PATTERN",
                "match",
                "Exhaustive pattern matching expression. The compiler guarantees every possible case is handled.",
                palette::ACCENT_PURPLE,
            ),
        ),
        (
            "enum",
            rdoc(
                "TYPE",
                "enum",
                "Algebraic sum type whose variants can each carry different data payloads.",
                palette::ACCENT_SKY,
            ),
        ),
        (
            "Option",
            rdoc(
                "STD ENUM",
                "Option<T>",
                "Represents an optional value: either `Some(T)` or `None`. Replaces null pointers safely at compile time.",
                palette::ACCENT_SKY,
            ),
        ),
        (
            "Some",
            rdoc(
                "VARIANT",
                "Option::Some",
                "Wraps a present value inside `Option<T>`.",
                palette::ACCENT_EMERALD,
            ),
        ),
        (
            "None",
            rdoc(
                "VARIANT",
                "Option::None",
                "Represents the absence of a value in `Option<T>`.",
                palette::ACCENT_AMBER,
            ),
        ),
        (
            "Result",
            rdoc(
                "STD ENUM",
                "Result<T, E>",
                "Represents either success (`Ok(T)`) or a recoverable error (`Err(E)`).",
                palette::ACCENT_SKY,
            ),
        ),
        (
            "Ok",
            rdoc(
                "VARIANT",
                "Result::Ok",
                "Wraps the successful output value of a `Result<T, E>`.",
                palette::ACCENT_EMERALD,
            ),
        ),
        (
            "Err",
            rdoc(
                "VARIANT",
                "Result::Err",
                "Wraps an error value inside a `Result<T, E>`.",
                palette::ACCENT_PINK,
            ),
        ),
        (
            "HashMap",
            rdoc(
                "COLLECTION",
                "HashMap<K, V>",
                "Key-value hash table from `std::collections`. Use `.entry(k).or_insert(v)` for ergonomic upserts.",
                palette::ACCENT_SKY,
            ),
        ),
        (
            "trait",
            rdoc(
                "KEYWORD",
                "trait",
                "Defines shared behavior (an interface) that types can implement and generic functions can bound on.",
                palette::ACCENT_PURPLE,
            ),
        ),
        (
            "where",
            rdoc(
                "KEYWORD",
                "where",
                "Keeps complex generic trait bounds readable by placing them after the function signature.",
                palette::ACCENT_PURPLE,
            ),
        ),
        (
            "Box",
            rdoc(
                "SMART PTR",
                "Box<T>",
                "Single-owner heap allocation. Essential for recursive types whose size isn't known at compile time.",
                palette::ACCENT_INDIGO,
            ),
        ),
        (
            "Rc",
            rdoc(
                "SMART PTR",
                "Rc<T>",
                "Reference-counted smart pointer enabling multiple owners of immutable data on a single thread.",
                palette::ACCENT_INDIGO,
            ),
        ),
        (
            "move",
            rdoc(
                "KEYWORD",
                "move",
                "Forces a closure to take ownership of captured variables — required when spawning threads.",
                palette::ACCENT_AMBER,
            ),
        ),
    ];

    entries
        .iter()
        .map(|(k, v)| ((*k).to_string(), v.clone()))
        .collect()
}

fn ep(
    id: &str,
    number: &str,
    title: &str,
    subtitle: &str,
    lore: &str,
    source: &str,
) -> EpisodeData {
    EpisodeData {
        id: id.to_string(),
        number: number.to_string(),
        title: title.to_string(),
        subtitle: subtitle.to_string(),
        active_file: "src/main.rs".to_string(),
        project_files: vec!["Cargo.toml".to_string(), "src/main.rs".to_string()],
        lore: lore.to_string(),
        source: source.to_string(),
    }
}

pub fn rust_book_course() -> CourseBundle {
    let cargo_toml = r#"[package]
name = "rust-book-lab"
version = "0.1.0"
edition = "2024"
"#;
    let mut extra_files = HashMap::new();
    extra_files.insert("Cargo.toml".to_string(), cargo_toml.to_string());

    let seasons = vec![
        SeasonData {
            number: "01".to_string(),
            title: "Foundations (Ch. 1–3)".to_string(),
            episodes: vec![
                ep(
                    "rb_s1e01",
                    "01",
                    "Hello, Cargo",
                    "fn main(), println!, and your first runnable binary",
                    "[Rust Book Ch. 1]\n\nEvery Rust executable starts in `fn main()`. Type this program and press `Ctrl+Enter` to compile and run it with real `cargo run`.",
                    r#"fn main() {
    let course = "The Rust Book";
    println!("Welcome to {course}!");
}"#,
                ),
                ep(
                    "rb_s1e02",
                    "02",
                    "Mutability & Shadowing",
                    "let, let mut, and shadowing with a new type",
                    "[Rust Book Ch. 3.1]\n\nVariables are immutable by default. Use `let mut` to mutate in place, or re-declare with `let` to shadow a name — even changing its type.",
                    r#"fn main() {
    let mut count = 1;
    count += 2;
    let spaces = "   ";
    let spaces = spaces.len();
    println!("count={count}, spaces={spaces}");
}"#,
                ),
                ep(
                    "rb_s1e03",
                    "03",
                    "Tuples & Arrays",
                    "Destructuring tuples and fixed-length stack arrays",
                    "[Rust Book Ch. 3.2]\n\nTuples group mixed types; arrays hold a fixed number of elements of the same type directly on the stack.",
                    r#"fn main() {
    let point: (i32, f64, &str) = (42, 3.14, "origin");
    let (x, y, label) = point;
    let primes = [2, 3, 5, 7, 11];
    println!("{label}: ({x}, {y}), third prime = {}", primes[2]);
}"#,
                ),
                ep(
                    "rb_s1e04",
                    "04",
                    "Functions & Expressions",
                    "Statements vs. tail expressions without a semicolon",
                    "[Rust Book Ch. 3.3]\n\nRust is an expression-based language. Leaving off the final semicolon in a block or function returns that expression's value.",
                    r#"fn square(n: i32) -> i32 {
    n * n
}

fn main() {
    let boosted = {
        let base = square(5);
        base + 1
    };
    println!("boosted = {boosted}");
}"#,
                ),
                ep(
                    "rb_s1e05",
                    "05",
                    "Control Flow",
                    "if as an expression, loop returning a value, and for..in",
                    "[Rust Book Ch. 3.5]\n\nBoth `if` and `loop` are expressions in Rust, so you can assign their results directly to `let` bindings.",
                    r#"fn main() {
    let mut n = 0;
    let doubled = loop {
        n += 1;
        if n == 5 {
            break n * 2;
        }
    };
    let status = if doubled >= 10 { "ready" } else { "warming" };
    for step in 1..=3 {
        println!("step {step}: {status} ({doubled})");
    }
}"#,
                ),
            ],
        },
        SeasonData {
            number: "02".to_string(),
            title: "Ownership & Borrowing (Ch. 4)".to_string(),
            episodes: vec![
                ep(
                    "rb_s2e01",
                    "01",
                    "Move Semantics",
                    "Heap String moves vs. explicit .clone()",
                    "[Rust Book Ch. 4.1]\n\nAssigning a heap-allocated `String` moves ownership instead of shallow-copying. Use `.clone()` when you genuinely need two independent copies.",
                    r#"fn main() {
    let s1 = String::from("ownership");
    let s2 = s1.clone();
    let s3 = s1;
    println!("cloned={s2}, moved={s3}");
}"#,
                ),
                ep(
                    "rb_s2e02",
                    "02",
                    "Immutable References",
                    "Borrowing with &String without giving up ownership",
                    "[Rust Book Ch. 4.2]\n\nPassing `&s` lends read-only access to a function so the caller keeps ownership and can keep using `s` afterward.",
                    r#"fn measure(text: &str) -> usize {
    text.len()
}

fn main() {
    let title = String::from("Fearless Rust");
    let len = measure(&title);
    println!("'{title}' is {len} bytes");
}"#,
                ),
                ep(
                    "rb_s2e03",
                    "03",
                    "Mutable References",
                    "Exclusive &mut borrowing to modify data in place",
                    "[Rust Book Ch. 4.2]\n\nRust allows either many `&T` shared borrows OR one `&mut T` exclusive borrow at a time — preventing data races at compile time.",
                    r#"fn shout(msg: &mut String) {
    msg.push_str("!!!");
}

fn main() {
    let mut greeting = String::from("hello");
    shout(&mut greeting);
    println!("{greeting}");
}"#,
                ),
                ep(
                    "rb_s2e04",
                    "04",
                    "String Slices",
                    "Zero-copy &str views tied to the underlying String",
                    "[Rust Book Ch. 4.3]\n\nA string slice `&str` borrows a contiguous window of a `String` without allocating, and the borrow checker ensures it never dangles.",
                    r#"fn first_word(s: &str) -> &str {
    for (i, byte) in s.bytes().enumerate() {
        if byte == b' ' {
            return &s[..i];
        }
    }
    s
}

fn main() {
    let line = String::from("cargo check passes");
    let word = first_word(&line);
    println!("first word: {word}");
}"#,
                ),
            ],
        },
        SeasonData {
            number: "03".to_string(),
            title: "Structs, Enums & Match (Ch. 5–6)".to_string(),
            episodes: vec![
                ep(
                    "rb_s3e01",
                    "01",
                    "Structs & Methods",
                    "struct, impl blocks, &self, and associated constructors",
                    "[Rust Book Ch. 5]\n\nAttach constructors (`Self::new`) and methods (`&self`) to a struct inside an `impl` block.",
                    r#"struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn square(size: u32) -> Self {
        Self { width: size, height: size }
    }

    fn area(&self) -> u32 {
        self.width * self.height
    }
}

fn main() {
    let sq = Rectangle::square(8);
    println!("area = {}", sq.area());
}"#,
                ),
                ep(
                    "rb_s3e02",
                    "02",
                    "Data-Carrying Enums",
                    "Variants with tuples, structs, and methods on enum",
                    "[Rust Book Ch. 6.1]\n\nUnlike C enums, Rust enum variants can carry arbitrary typed payloads and implement their own methods.",
                    r#"enum Command {
    Ping,
    Move { x: i32, y: i32 },
    Say(String),
}

impl Command {
    fn describe(&self) -> String {
        match self {
            Self::Ping => String::from("ping"),
            Self::Move { x, y } => format!("move({x}, {y})"),
            Self::Say(msg) => format!("say: {msg}"),
        }
    }
}

fn main() {
    let cmds = [
        Command::Ping,
        Command::Move { x: 3, y: -2 },
        Command::Say(String::from("all clear")),
    ];
    for cmd in &cmds {
        println!("{}", cmd.describe());
    }
}"#,
                ),
                ep(
                    "rb_s3e03",
                    "03",
                    "Option<T> & match",
                    "Safe nullable values with exhaustive match arms",
                    "[Rust Book Ch. 6.2]\n\nRust has no `null`. Instead, `Option<T>` forces you to explicitly handle both `Some(value)` and `None`.",
                    r#"fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(n) => Some(n + 1),
    }
}

fn main() {
    let five = Some(5);
    let six = plus_one(five);
    let none = plus_one(None);
    println!("six={six:?}, none={none:?}");
}"#,
                ),
                ep(
                    "rb_s3e04",
                    "04",
                    "if let & let...else",
                    "Concise control flow when you only care about one pattern",
                    "[Rust Book Ch. 6.3]\n\nUse `if let` for a single pattern branch, or `let ... else` to unwrap early and bail out when a pattern doesn't match.",
                    r#"fn label_port(port: Option<u16>) -> String {
    let Some(p) = port else {
        return String::from("no port configured");
    };
    format!("listening on :{p}")
}

fn main() {
    let custom = Some(8080);
    if let Some(p) = custom {
        println!("custom port = {p}");
    }
    println!("{}", label_port(custom));
    println!("{}", label_port(None));
}"#,
                ),
            ],
        },
        SeasonData {
            number: "04".to_string(),
            title: "Collections & Errors (Ch. 8–9)".to_string(),
            episodes: vec![
                ep(
                    "rb_s4e01",
                    "01",
                    "Vectors (Vec<T>)",
                    "Growing heap lists, safe .get(), and mutable iteration",
                    "[Rust Book Ch. 8.1]\n\n`Vec<T>` stores a resizable list on the heap. Prefer `.get(idx)` over `[idx]` when an index might be out of bounds.",
                    r#"fn main() {
    let mut scores = vec![10, 20, 30];
    scores.push(40);
    for score in &mut scores {
        *score += 5;
    }
    println!("scores={scores:?}, 10th={:?}", scores.get(10));
}"#,
                ),
                ep(
                    "rb_s4e02",
                    "02",
                    "HashMap Word Counter",
                    "Using .entry().or_insert() to count frequencies cleanly",
                    "[Rust Book Ch. 8.3]\n\n`HashMap::entry` gives you a mutable reference to an existing value or inserts a default in a single lookup.",
                    r#"/// @static use std::collections::HashMap;
/// @static
fn main() {
    let text = "rust is fast and rust is safe";
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        let count = counts.entry(word).or_insert(0);
        *count += 1;
    }
    println!("rust={}, safe={}", counts["rust"], counts["safe"]);
}"#,
                ),
                ep(
                    "rb_s4e03",
                    "03",
                    "Recoverable Result<T, E>",
                    "Returning and matching Ok / Err without exceptions",
                    "[Rust Book Ch. 9.2]\n\nFunctions that can fail return `Result<T, E>`. Matching on `Ok` and `Err` makes failure paths explicit and compiler-checked.",
                    r#"fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err(String::from("cannot divide by zero"))
    } else {
        Ok(a / b)
    }
}

fn main() {
    match divide(10.0, 2.0) {
        Ok(v) => println!("10 / 2 = {v}"),
        Err(e) => println!("error: {e}"),
    }
    println!("fallback = {}", divide(1.0, 0.0).unwrap_or(-1.0));
}"#,
                ),
                ep(
                    "rb_s4e04",
                    "04",
                    "Propagating Errors with ?",
                    "Chaining fallible calls cleanly using the ? operator",
                    "[Rust Book Ch. 9.2]\n\nThe `?` operator unwraps `Ok(v)` or returns `Err(e)` early from the enclosing function — eliminating nested `match` boilerplate.",
                    r#"fn parse_pair(a: &str, b: &str) -> Result<i32, std::num::ParseIntError> {
    let left: i32 = a.parse()?;
    let right: i32 = b.parse()?;
    Ok(left + right)
}

fn main() {
    println!("valid = {:?}", parse_pair("19", "23"));
    println!("invalid = {:?}", parse_pair("19", "oops"));
}"#,
                ),
            ],
        },
        SeasonData {
            number: "05".to_string(),
            title: "Generics, Traits & Lifetimes (Ch. 10)".to_string(),
            episodes: vec![
                ep(
                    "rb_s5e01",
                    "01",
                    "Generic Functions",
                    "Zero-cost monomorphized generics with PartialOrd",
                    "[Rust Book Ch. 10.1]\n\nGeneric type parameters let one function work over any type satisfying a trait bound, with zero runtime overhead.",
                    r#"fn largest<T: PartialOrd>(items: &[T]) -> &T {
    let mut best = &items[0];
    for item in items {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    let nums = [34, 50, 25, 100, 65];
    let chars = ['y', 'm', 'a', 'q'];
    println!("largest num={}, char={}", largest(&nums), largest(&chars));
}"#,
                ),
                ep(
                    "rb_s5e02",
                    "02",
                    "Defining & Implementing Traits",
                    "Shared behavior with trait and default methods",
                    "[Rust Book Ch. 10.2]\n\nTraits define shared behavior across types. Any type implementing `Summary` can be passed to functions accepting `&impl Summary`.",
                    r#"trait Summary {
    fn headline(&self) -> String;
}

struct Article {
    title: String,
    author: String,
}

impl Summary for Article {
    fn headline(&self) -> String {
        format!("{} — by {}", self.title, self.author)
    }
}

fn notify(item: &impl Summary) {
    println!("Breaking: {}", item.headline());
}

fn main() {
    let a = Article {
        title: String::from("CodeStep Ships Rust Book"),
        author: String::from("Saeed"),
    };
    notify(&a);
}"#,
                ),
                ep(
                    "rb_s5e03",
                    "03",
                    "Trait Bounds & where Clauses",
                    "Combining multiple traits cleanly with where",
                    "[Rust Book Ch. 10.2]\n\nWhen a generic function needs multiple trait bounds like `Display + PartialOrd`, a `where` clause keeps the signature crisp.",
                    r#"/// @static use std::fmt::Display;
/// @static
fn announce_max<T>(a: T, b: T)
where
    T: Display + PartialOrd,
{
    let winner = if a >= b { a } else { b };
    println!("max value: {winner}");
}

fn main() {
    announce_max(12, 42);
    announce_max("alpha", "omega");
}"#,
                ),
                ep(
                    "rb_s5e04",
                    "04",
                    "Lifetime Annotations",
                    "Relating input and output borrow scopes with 'a",
                    "[Rust Book Ch. 10.3]\n\nLifetime parameter `'a` tells the borrow checker that the returned `&str` lives at least as long as the shorter of `x` and `y`.",
                    r#"fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

fn main() {
    let left = String::from("borrowing");
    let right = "lifetimes";
    let result = longest(left.as_str(), right);
    println!("longest: {result}");
}"#,
                ),
            ],
        },
        SeasonData {
            number: "06".to_string(),
            title: "Functional & Concurrent Rust (Ch. 13, 15, 16)".to_string(),
            episodes: vec![
                ep(
                    "rb_s6e01",
                    "01",
                    "Closures",
                    "Anonymous functions capturing variables from scope",
                    "[Rust Book Ch. 13.1]\n\nClosures infer argument/return types and capture environment variables by reference, mutable reference, or value (`move`).",
                    r#"fn main() {
    let factor = 3;
    let scale = |n: i32| n * factor;
    let mut total = 0;
    let mut add = |n: i32| total += n;
    add(scale(4));
    add(scale(5));
    println!("total = {total}");
}"#,
                ),
                ep(
                    "rb_s6e02",
                    "02",
                    "Iterator Pipelines",
                    "Lazy .iter(), .filter(), .map(), and .sum()",
                    "[Rust Book Ch. 13.2]\n\nRust iterators are lazy and compile down to the same tight machine code as hand-written loops.",
                    r#"fn main() {
    let readings = [4, 15, 8, 23, 42, 16];
    let sum_even_squares: i32 = readings
        .iter()
        .filter(|&&n| n % 2 == 0)
        .map(|&n| n * n)
        .sum();
    println!("sum of even squares = {sum_even_squares}");
}"#,
                ),
                ep(
                    "rb_s6e03",
                    "03",
                    "Smart Pointers: Box & Rc",
                    "Heap allocation with Box<T> and shared ownership with Rc<T>",
                    "[Rust Book Ch. 15]\n\n`Box<T>` puts a value on the heap with a single owner; `Rc::clone` increments a reference count so multiple owners can share immutable data.",
                    r#"/// @static use std::rc::Rc;
/// @static
fn main() {
    let boxed = Box::new(42);
    let shared = Rc::new(String::from("shared-config"));
    let reader_a = Rc::clone(&shared);
    let reader_b = Rc::clone(&shared);
    println!("box={boxed}, refs={}, val={reader_a}/{reader_b}", Rc::strong_count(&shared));
}"#,
                ),
                ep(
                    "rb_s6e04",
                    "04",
                    "Threads & Channels",
                    "Fearless concurrency with thread::spawn and mpsc::channel",
                    "[Rust Book Ch. 16]\n\nSpawn an OS thread with `move` ownership transfer and send results safely back to the main thread through an `mpsc` channel.",
                    r#"/// @static use std::sync::mpsc;
/// @static use std::thread;
/// @static
fn main() {
    let (tx, rx) = mpsc::channel();
    let handle = thread::spawn(move || {
        let sum: i32 = (1..=10).sum();
        tx.send(sum).unwrap();
    });
    let received = rx.recv().unwrap();
    handle.join().unwrap();
    println!("worker sum = {received}");
}"#,
                ),
            ],
        },
    ];

    CourseBundle {
        slug: "rust-the-book".to_string(),
        title: "The Rust Book — Hands-On".to_string(),
        tagline: "Master ownership, traits, lifetimes, and concurrency by typing & running real Rust".to_string(),
        description: "A 6-season, 25-episode hands-on companion to The Rust Programming Language (Ch. 1–16). Every episode compiles and runs with real `cargo run`.".to_string(),
        language: "Rust".to_string(),
        difficulty: "Beginner → Intermediate".to_string(),
        accent_color: palette::ACCENT_EMERALD,
        version: 1,
        runner_kind: RunnerKind::RustCli,
        runner_config: RunnerConfig {
            project_name: Some("rust-book-lab".to_string()),
            bin_name: Some("rust-book-lab".to_string()),
            cargo_toml: Some(cargo_toml.to_string()),
            extra_files,
        },
        glossary: rust_book_glossary(),
        seasons,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glossary::parse_episode_source_with_glossary;

    #[test]
    fn rust_book_course_has_25_runnable_round_tripping_episodes() {
        let course = rust_book_course();
        assert_eq!(course.seasons.len(), 6);
        assert_eq!(course.total_episodes(), 25);

        for season in &course.seasons {
            for ep in &season.episodes {
                assert!(
                    ep.source.contains("fn main()"),
                    "episode {} must contain fn main()",
                    ep.id
                );
                let parsed = parse_episode_source_with_glossary(&ep.source, &course.glossary);
                let reconstructed: Vec<String> = parsed
                    .iter()
                    .map(|l| l.spans.iter().map(|s| s.text.as_str()).collect::<String>())
                    .collect();
                let expected: Vec<String> = ep
                    .source
                    .lines()
                    .map(|l| {
                        let t = l.trim_start();
                        if let Some(rest) = t.strip_prefix("/// @static") {
                            rest.strip_prefix(' ').unwrap_or(rest).to_string()
                        } else {
                            l.to_string()
                        }
                    })
                    .collect();
                assert_eq!(reconstructed, expected, "round-trip mismatch in {}", ep.id);
            }
        }
    }
}
