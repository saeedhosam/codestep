//! On-the-fly lesson diffing powered by `similar`.
//!
//! Compares a lesson's files against the immediately preceding lesson's files so learners only
//! type new or modified lines while unchanged inherited lines render as pre-filled `Context`
//! and deleted lines render as non-editable `Removed` strikethrough rows (excluded from compile).

use crate::syntax::{
    LineKind, LineSpec, parse_lesson_source, strip_source_annotations_lines, tokenize_rust_line,
};
use similar::{ChangeTag, TextDiff};
use std::collections::BTreeMap;

/// File-level diff classification between the previous lesson and the current lesson.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileDiffStatus {
    Added,
    Modified,
    Deleted,
    Unchanged,
}

/// A single line produced by [`diff_file_lines`], with 1-based line numbers into the old/new
/// annotation-stripped sources.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffLine {
    pub kind: LineKind,
    pub text: String,
    pub old_line: Option<usize>,
    pub new_line: Option<usize>,
}

/// Computes per-file diff statuses between `prev` and `curr`.
///
/// When `blank_slate` is `true` or `prev` is empty, every file in `curr` is marked [`FileDiffStatus::Added`].
/// Comparisons strip `/// @static` and `/*@skip*/.../*@endskip*/` annotations and normalize CRLF/LF
/// so annotation-only or line-ending differences never produce false `Modified` badges.
pub fn diff_file_statuses(
    prev: &BTreeMap<String, String>,
    curr: &BTreeMap<String, String>,
    blank_slate: bool,
) -> BTreeMap<String, FileDiffStatus> {
    let mut statuses = BTreeMap::new();
    if blank_slate || prev.is_empty() {
        for path in curr.keys() {
            statuses.insert(path.clone(), FileDiffStatus::Added);
        }
        return statuses;
    }

    for (path, curr_src) in curr {
        let status = match prev.get(path) {
            None => FileDiffStatus::Added,
            Some(prev_src) => {
                if strip_source_annotations_lines(prev_src)
                    == strip_source_annotations_lines(curr_src)
                {
                    FileDiffStatus::Unchanged
                } else {
                    FileDiffStatus::Modified
                }
            }
        };
        statuses.insert(path.clone(), status);
    }

    for path in prev.keys() {
        if !curr.contains_key(path) {
            statuses.insert(path.clone(), FileDiffStatus::Deleted);
        }
    }

    statuses
}

/// Diffs `prev_source` against `curr_source` on annotation-stripped clean lines.
///
/// When `prev_source` is `None`, every line of `curr_source` is emitted as [`LineKind::Added`].
/// Line numbers (`old_line`, `new_line`) are 1-based.
pub fn diff_file_lines(prev_source: Option<&str>, curr_source: &str) -> Vec<DiffLine> {
    let curr_clean = strip_source_annotations_lines(curr_source);
    let curr_lines: Vec<&str> = curr_clean.iter().map(String::as_str).collect();

    let Some(prev) = prev_source else {
        return curr_lines
            .into_iter()
            .enumerate()
            .map(|(i, text)| DiffLine {
                kind: LineKind::Added,
                text: text.to_string(),
                old_line: None,
                new_line: Some(i + 1),
            })
            .collect();
    };

    let prev_clean = strip_source_annotations_lines(prev);
    let prev_lines: Vec<&str> = prev_clean.iter().map(String::as_str).collect();

    let diff = TextDiff::from_slices(&prev_lines, &curr_lines);
    let mut out = Vec::with_capacity(curr_lines.len().max(prev_lines.len()));
    for change in diff.iter_all_changes() {
        let text = (*change.value()).to_string();
        match change.tag() {
            ChangeTag::Equal => out.push(DiffLine {
                kind: LineKind::Context,
                text,
                old_line: change.old_index().map(|i| i + 1),
                new_line: change.new_index().map(|i| i + 1),
            }),
            ChangeTag::Insert => out.push(DiffLine {
                kind: LineKind::Added,
                text,
                old_line: None,
                new_line: change.new_index().map(|i| i + 1),
            }),
            ChangeTag::Delete => out.push(DiffLine {
                kind: LineKind::Removed,
                text,
                old_line: change.old_index().map(|i| i + 1),
                new_line: None,
            }),
        }
    }
    out
}

/// Parses `curr_source` into [`LineSpec`]s using an on-the-fly diff against `prev_source`.
///
/// - When `prev_source` is `None` (first lesson, new file, or `blank_slate == true`), delegates
///   directly to [`parse_lesson_source`].
/// - When `prev_source` is `Some(prev)`:
///   - Unchanged lines become [`LineKind::Context`] (preserving syntax coloring & `/*@note...*/` comments from `curr_source`, with `auto_skip` cleared).
///   - Added/modified lines keep their parsed [`LineSpec`] from `curr_source`, preserving explicit
///     `/// @static` (which stays [`LineKind::Context`]), `/*@skip*/.../*@endskip*/`, and `/*@note...*/` comments.
///   - Deleted lines become [`LineKind::Removed`] (syntax-colored for display with no notes, never typed, excluded from compile).
pub fn parse_lesson_file_with_diff(prev_source: Option<&str>, curr_source: &str) -> Vec<LineSpec> {
    let Some(prev) = prev_source else {
        return parse_lesson_source(curr_source);
    };

    let curr_parsed = parse_lesson_source(curr_source);
    let diff_lines = diff_file_lines(Some(prev), curr_source);

    let mut out = Vec::with_capacity(diff_lines.len());
    for dl in diff_lines {
        match dl.kind {
            LineKind::Context => {
                if let Some(mut spec) = dl
                    .new_line
                    .and_then(|ln| curr_parsed.get(ln.saturating_sub(1)))
                    .cloned()
                {
                    spec.kind = LineKind::Context;
                    for span in &mut spec.spans {
                        span.auto_skip = false;
                    }
                    out.push(spec);
                }
            }
            LineKind::Added => {
                if let Some(spec) = dl
                    .new_line
                    .and_then(|ln| curr_parsed.get(ln.saturating_sub(1)))
                    .cloned()
                {
                    out.push(spec);
                }
            }
            LineKind::Removed => {
                out.push(LineSpec {
                    spans: tokenize_rust_line(&dl.text),
                    kind: LineKind::Removed,
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::syntax::palette;

    fn line_text(spec: &LineSpec) -> String {
        spec.spans.iter().map(|s| s.text.as_str()).collect()
    }

    #[test]
    fn diff_file_statuses_handles_blank_slate_and_empty_prev() {
        let mut prev = BTreeMap::new();
        prev.insert("src/main.rs".to_string(), "fn main() {}".to_string());

        let mut curr = BTreeMap::new();
        curr.insert("src/main.rs".to_string(), "fn main() {}".to_string());
        curr.insert("src/ui.rs".to_string(), "pub fn draw() {}".to_string());

        let empty_prev = BTreeMap::new();
        let st_empty = diff_file_statuses(&empty_prev, &curr, false);
        assert_eq!(st_empty["src/main.rs"], FileDiffStatus::Added);
        assert_eq!(st_empty["src/ui.rs"], FileDiffStatus::Added);

        let st_blank = diff_file_statuses(&prev, &curr, true);
        assert_eq!(st_blank["src/main.rs"], FileDiffStatus::Added);
        assert_eq!(st_blank["src/ui.rs"], FileDiffStatus::Added);
    }

    #[test]
    fn diff_file_statuses_classifies_added_modified_deleted_unchanged() {
        let mut prev = BTreeMap::new();
        prev.insert("src/main.rs".to_string(), "fn main() {}\n".to_string());
        prev.insert("src/old.rs".to_string(), "pub fn old() {}\n".to_string());
        prev.insert(
            "src/same.rs".to_string(),
            "/// @static pub fn same() {}\r\n".to_string(),
        );

        let mut curr = BTreeMap::new();
        curr.insert(
            "src/main.rs".to_string(),
            "fn main() {\n    println!(\"hi\");\n}\n".to_string(),
        );
        curr.insert("src/new.rs".to_string(), "pub fn new() {}\n".to_string());
        curr.insert(
            "src/same.rs".to_string(),
            "pub fn /*@skip*/same/*@endskip*/() {}\n".to_string(),
        );

        let st = diff_file_statuses(&prev, &curr, false);
        assert_eq!(st["src/main.rs"], FileDiffStatus::Modified);
        assert_eq!(st["src/new.rs"], FileDiffStatus::Added);
        assert_eq!(st["src/old.rs"], FileDiffStatus::Deleted);
        assert_eq!(st["src/same.rs"], FileDiffStatus::Unchanged);
    }

    #[test]
    fn diff_file_lines_handles_added_modified_deleted_unchanged() {
        let prev = "fn main() {\n    let a = 1;\n    let old = 2;\n}";
        let curr = "fn main() {\n    let a = 1;\n    let b = 3;\n    println!(\"{b}\");\n}";

        let diff = diff_file_lines(Some(prev), curr);
        assert_eq!(
            diff,
            vec![
                DiffLine {
                    kind: LineKind::Context,
                    text: "fn main() {".to_string(),
                    old_line: Some(1),
                    new_line: Some(1),
                },
                DiffLine {
                    kind: LineKind::Context,
                    text: "    let a = 1;".to_string(),
                    old_line: Some(2),
                    new_line: Some(2),
                },
                DiffLine {
                    kind: LineKind::Removed,
                    text: "    let old = 2;".to_string(),
                    old_line: Some(3),
                    new_line: None,
                },
                DiffLine {
                    kind: LineKind::Added,
                    text: "    let b = 3;".to_string(),
                    old_line: None,
                    new_line: Some(3),
                },
                DiffLine {
                    kind: LineKind::Added,
                    text: "    println!(\"{b}\");".to_string(),
                    old_line: None,
                    new_line: Some(4),
                },
                DiffLine {
                    kind: LineKind::Context,
                    text: "}".to_string(),
                    old_line: Some(4),
                    new_line: Some(5),
                },
            ]
        );
    }

    #[test]
    fn diff_file_lines_normalizes_crlf_and_handles_utf8_multibyte() {
        let prev = "fn main() {\r\n    let msg = \"🚀 café\";\r\n    let x = 1;\r\n}";
        let curr = "fn main() {\n    let msg = \"🚀 café\";\n    let y = \"日本語\";\n}";

        let diff = diff_file_lines(Some(prev), curr);
        assert_eq!(diff[0].kind, LineKind::Context);
        assert_eq!(diff[1].kind, LineKind::Context);
        assert_eq!(diff[1].text, "    let msg = \"🚀 café\";");
        assert_eq!(diff[2].kind, LineKind::Removed);
        assert_eq!(diff[2].text, "    let x = 1;");
        assert_eq!(diff[3].kind, LineKind::Added);
        assert_eq!(diff[3].text, "    let y = \"日本語\";");
        assert_eq!(diff[4].kind, LineKind::Context);
    }

    #[test]
    fn parse_lesson_file_with_diff_preserves_static_skip_and_note_annotations() {
        let prev = "/*@note: Old note*/use gpui::div;/*@endnote*/\n/*@note: Removed*/fn old_fn() {}/*@endnote*/\nfn main() {\n}";
        let curr = concat!(
            "/*@note[New Context Note]: Kept on context line*/use gpui::div;/*@endnote*/\n",
            "/// @static fn helper() {}\n",
            "fn main() {\n",
            "    let c = /*@skip*/rgb(0x22d3ee)/*@endskip*/;\n",
            "}"
        );
        let specs = parse_lesson_file_with_diff(Some(prev), curr);

        assert_eq!(specs.len(), 6);
        assert_eq!(specs[0].kind, LineKind::Context);
        assert_eq!(line_text(&specs[0]), "use gpui::div;");
        assert!(
            specs[0]
                .spans
                .iter()
                .all(|s| s.note.as_ref().and_then(|n| n.title.as_deref())
                    == Some("New Context Note"))
        );

        assert_eq!(specs[1].kind, LineKind::Removed);
        assert_eq!(line_text(&specs[1]), "fn old_fn() {}");
        assert!(
            specs[1]
                .spans
                .iter()
                .any(|s| s.text == "fn" && s.accent == Some(palette::ACCENT_PURPLE))
        );
        assert!(
            specs[1]
                .spans
                .iter()
                .all(|s| s.note.is_none() && s.note_group.is_none())
        );

        // Explicit `/// @static` on a newly added line stays Context!
        assert_eq!(specs[2].kind, LineKind::Context);
        assert_eq!(line_text(&specs[2]), "fn helper() {}");

        assert_eq!(specs[3].kind, LineKind::Context);
        assert_eq!(line_text(&specs[3]), "fn main() {");

        assert_eq!(specs[4].kind, LineKind::Added);
        assert_eq!(line_text(&specs[4]), "    let c = rgb(0x22d3ee);");
        assert!(
            specs[4]
                .spans
                .iter()
                .any(|s| s.text == "rgb" && s.auto_skip)
        );
        assert!(
            specs[4]
                .spans
                .iter()
                .any(|s| s.text == "0x22d3ee" && s.auto_skip)
        );
        assert!(
            specs[4]
                .spans
                .iter()
                .any(|s| s.text == "let" && !s.auto_skip)
        );

        assert_eq!(specs[5].kind, LineKind::Context);
        assert_eq!(line_text(&specs[5]), "}");
    }

    #[test]
    fn parse_lesson_file_with_diff_delegates_when_prev_is_none() {
        let curr = "/// @static use gpui::div;\nfn main() {}";
        let via_diff = parse_lesson_file_with_diff(None, curr);
        let direct = parse_lesson_source(curr);
        assert_eq!(via_diff, direct);
    }

    #[test]
    fn trailing_blank_line_and_static_spacer_are_preserved_in_diff() {
        let prev = "fn main() {}\n";
        let curr = "fn main() {}\n/// @static\n";

        let mut prev_map = BTreeMap::new();
        prev_map.insert("src/main.rs".to_string(), prev.to_string());
        let mut curr_map = BTreeMap::new();
        curr_map.insert("src/main.rs".to_string(), curr.to_string());

        let statuses = diff_file_statuses(&prev_map, &curr_map, false);
        assert_eq!(statuses["src/main.rs"], FileDiffStatus::Modified);

        let lines = diff_file_lines(Some(prev), curr);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].kind, LineKind::Context);
        assert_eq!(lines[0].text, "fn main() {}");
        assert_eq!(lines[1].kind, LineKind::Added);
        assert_eq!(lines[1].text, "");
        assert_eq!(lines[1].new_line, Some(2));

        let specs = parse_lesson_file_with_diff(Some(prev), curr);
        assert_eq!(specs.len(), 2);
        assert_eq!(specs[0].kind, LineKind::Context);
        assert_eq!(specs[1].kind, LineKind::Context);
        assert!(specs[1].spans.is_empty());

        // Plain trailing blank line in curr without `/// @static` is also preserved as Added
        let curr_blank = "fn main() {}\n\n";
        let blank_lines = diff_file_lines(Some(prev), curr_blank);
        assert_eq!(blank_lines.len(), 2);
        assert_eq!(blank_lines[1].kind, LineKind::Added);
        assert_eq!(blank_lines[1].text, "");
    }

    #[test]
    fn note_only_diff_does_not_mark_file_modified() {
        let mut prev = BTreeMap::new();
        prev.insert("src/main.rs".to_string(), "fn main() {}\n".to_string());
        let mut curr = BTreeMap::new();
        curr.insert(
            "src/main.rs".to_string(),
            "/*@note: Entry point*/fn main() {}/*@endnote*/\n".to_string(),
        );
        let st = diff_file_statuses(&prev, &curr, false);
        assert_eq!(st["src/main.rs"], FileDiffStatus::Unchanged);
    }
}
