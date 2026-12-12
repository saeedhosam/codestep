pub const TERMS: &[(&str, &str)] = &[
    (
        "buffer",
        "Temporary storage for data. A String can hold text as the terminal reads it.",
    ),
    (
        "capacity",
        "How many items fit before storage needs to grow. Length counts the items already there.",
    ),
    (
        "binding",
        "A name associated with a value, such as x in let x = 3.",
    ),
    (
        "borrow",
        "Temporary access to a value through a reference. The owner keeps the value.",
    ),
    (
        "reference",
        "A way to access another value without taking ownership. &name borrows name.",
    ),
    (
        "ownership",
        "The rules that determine which value is responsible for releasing a resource.",
    ),
    ("allocation", "A block of memory reserved for data."),
    (
        "heap",
        "Memory used for data that can grow or outlive a function call.",
    ),
    (
        "stack",
        "Storage organized by active function calls. Returning removes the current call’s frame.",
    ),
    (
        "slice",
        "A view into a contiguous part of a string or collection.",
    ),
    (
        "scope",
        "The region in your code where a name is available.",
    ),
    (
        "mutable",
        "Allowed to change. A binding declared with let mut can be reassigned.",
    ),
    (
        "iterator",
        "A value that yields items one at a time when asked.",
    ),
    (
        "trait",
        "A shared set of behavior that types can implement.",
    ),
    (
        "closure",
        "A function-like value that can capture variables from its surroundings.",
    ),
    (
        "lifetime",
        "The region of code where a reference must remain valid.",
    ),
    (
        "macro",
        "Code that expands into other Rust code at compile time. println! is a macro.",
    ),
    (
        "compiler",
        "The tool that checks your Rust source and translates it into a program.",
    ),
    ("argument", "A value supplied in a function call."),
    ("parameter", "A named input in a function definition."),
    ("expression", "Code that produces a value, such as 2 + 3."),
    (
        "crate",
        "A unit of Rust code compiled together as a library or executable.",
    ),
    (
        "shader",
        "A program that runs on the GPU, for example to calculate a pixel’s color.",
    ),
    (
        "vertex",
        "One point in a shape, often with attributes like position and color.",
    ),
    (
        "entity",
        "In GPUI, a handle to state managed by the application.",
    ),
    (
        "callback",
        "A function handed to other code to run later, for example on a click.",
    ),
    (
        "thread",
        "An independent sequence of instructions running within a process.",
    ),
    (
        "mutex",
        "A lock that allows one holder at a time to use shared data.",
    ),
    (
        "future",
        "A value representing work that can make progress when polled.",
    ),
    (
        "delimiter",
        "A symbol that separates or encloses parts of the input.",
    ),
    (
        "index",
        "A position in a sequence. The first element has index zero.",
    ),
    (
        "boolean",
        "A value with just two possibilities, true and false.",
    ),
    (
        "shadowing",
        "Introducing a new binding with the same name as an earlier one.",
    ),
    ("vector", "A growable list of values of one type in Rust."),
    (
        "byte",
        "Eight bits of data. One UTF-8 character can take multiple bytes.",
    ),
    (
        "utf-8",
        "The encoding Rust uses for strings. Each Unicode scalar takes one to four bytes.",
    ),
];

pub fn terms(text: &str) -> Vec<(std::ops::Range<usize>, &'static str)> {
    let mut out = Vec::new();
    for word in text
        .split(|c: char| !c.is_alphanumeric() && c != '-' && c != '_')
        .filter(|s| !s.is_empty())
    {
        if let Some((_, meaning)) = TERMS.iter().find(|(term, _)| {
            word.eq_ignore_ascii_case(term)
                || word
                    .strip_suffix('s')
                    .is_some_and(|w| w.eq_ignore_ascii_case(term))
        }) {
            let start = word.as_ptr() as usize - text.as_ptr() as usize;
            out.push((start..start + word.len(), *meaning));
        }
    }
    out
}

pub(super) fn definition(url: &str) -> &'static str {
    url.strip_prefix("term:")
        .and_then(|i| i.parse::<usize>().ok())
        .and_then(|i| TERMS.get(i))
        .map_or("", |p| p.1)
}

/// Annotate prose only. Never change runnable examples, identifiers or links.
pub(super) fn decorate(markdown: &str) -> String {
    let mut out = String::with_capacity(markdown.len());
    let mut fence = None;
    let mut seen = std::collections::HashSet::new();
    for line in markdown.split_inclusive('\n') {
        let trimmed = line.trim();
        if let Some((ch, n)) = fence {
            if super::is_fence_close(trimmed, ch, n) {
                fence = None;
            }
            out.push_str(line);
            continue;
        }
        fence = super::parse_fence_open(trimmed);
        if fence.is_some()
            || trimmed.starts_with('#')
            || line.contains("](")
            || line.starts_with("    ")
        {
            out.push_str(line);
            continue;
        }
        for (index, part) in line.split('`').enumerate() {
            if index != 0 {
                out.push('`');
            }
            if index % 2 != 0 {
                out.push_str(part);
                continue;
            }
            let mut cursor = 0;
            for (range, meaning) in terms(part) {
                if !seen.insert(meaning) {
                    continue;
                }
                let id = TERMS.iter().position(|(_, m)| *m == meaning).unwrap();
                out.push_str(&part[cursor..range.start]);
                out.push_str(&format!("[{}](term:{id})", &part[range.clone()]));
                cursor = range.end;
            }
            out.push_str(&part[cursor..]);
        }
    }
    out
}

#[test]
fn leaves_source_alone() {
    let code = "\n```rust\nlet buffer = 1;\n```\n";
    let note = decorate(&format!("A buffer named `buffer`.{code}"));
    assert!(note.starts_with("A [buffer](term:0) named `buffer`."));
    assert!(note.ends_with(code));
}
