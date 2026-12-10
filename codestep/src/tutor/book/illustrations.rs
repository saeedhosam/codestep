//! Supplemental diagrams keyed to selected, authored token notes.
//! If an annotation moves or is renamed, the bundle test catches the mismatch.

use crate::tutor::NativeIllustration;

pub(super) enum Content {
    Markdown(&'static str),
    Native(NativeIllustration),
}

pub(super) struct Illustration {
    pub lesson: &'static str,
    pub file: &'static str,
    pub title: &'static str,
    pub content: Content,
}

pub(super) const ALL: &[Illustration] = &[
    Illustration {
        lesson: "rb_c1e02",
        file: "src/main.rs",
        title: "Run With Cargo",
        content: Content::Markdown(
            r#"```text
src/main.rs
    ↓ Cargo builds
  executable
    ↓ CodeStep runs it
  Hello, Cargo!
```

Cargo builds the source. The resulting program prints the greeting."#,
        ),
    },
    Illustration {
        lesson: "rb_c3e03_block_value",
        file: "src/main.rs",
        title: "Block Expression",
        content: Content::Markdown(
            r#"```text
Inside the block     Value
x + 1           →    4
x + 1;          →    ()
```

With `x = 3`, the last expression gives the block its value. A semicolon inside the block leaves it with `()` (unit); the semicolon after `}` still ends the `let` statement."#,
        ),
    },
    Illustration {
        lesson: "rb_c4e02_last_use",
        file: "src/main.rs",
        title: "Non-Lexical Lifetimes",
        content: Content::Native(NativeIllustration::BorrowTimeline),
    },
    Illustration {
        lesson: "rb_c8e02_utf8",
        file: "src/main.rs",
        title: "Bytes, Not Characters",
        content: Content::Markdown(
            r#"```text
bytes: [D0 97] [D0 B4]
chars: [  З  ] [  д  ]
```

Each pair of UTF-8 bytes represents one Cyrillic character. `.len()` counts four bytes here, not two characters."#,
        ),
    },
];

pub(super) fn find(lesson: &str, file: &str, title: &str) -> Option<&'static Illustration> {
    ALL.iter()
        .find(|entry| (entry.lesson, entry.file, entry.title) == (lesson, file, title))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn illustrations_have_unique_keys_compact_lines_and_captions() {
        let mut keys = BTreeSet::new();
        for entry in ALL {
            assert!(keys.insert((entry.lesson, entry.file, entry.title)));
            let Content::Markdown(markdown) = entry.content else {
                continue;
            };
            let (diagram, caption) = markdown
                .strip_prefix("```text\n")
                .and_then(|note| note.split_once("\n```\n\n"))
                .expect("fenced diagram and plain-language caption");
            assert!(!diagram.is_empty() && !caption.is_empty());
            assert!(diagram.lines().all(|line| line.chars().count() <= 30));
            assert!(diagram.lines().count() <= 6);
        }
    }
}
