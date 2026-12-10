//! Pure, GPUI-free interactive typing state machine shared between `codestep` and
//! `codestep-studio` Learner Preview.

use crate::syntax::{LineKind, LineSpec, TokenSpan};
use std::{borrow::Cow, collections::HashSet};

/// Aggregate typing progress and accuracy statistics for a [`TypingSession`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TypingStats {
    pub typed_chars: usize,
    pub target_chars: usize,
    pub matched_chars: usize,
    pub error_count: usize,
    pub accuracy: usize,
    pub is_complete: bool,
}

/// Interactive typing session for a single lesson file.
#[derive(Clone, Debug)]
pub struct TypingSession {
    pub lines: Vec<LineSpec>,
    pub target_lines: Vec<String>,
    pub line_buffers: Vec<String>,
    saved_rows: Vec<bool>,
    comment_suffixes: Vec<Option<String>>,
    pub cursor_line: usize,
    pub cursor_col: usize,
    /// Display-line indices (0-based into `self.lines`) flagged by `rustc`.
    pub compiler_error_lines: HashSet<usize>,
}

fn char_to_byte_idx(s: &str, char_col: usize) -> usize {
    s.char_indices()
        .nth(char_col)
        .map_or(s.len(), |(byte_idx, _)| byte_idx)
}

fn leading_indent(s: &str) -> &str {
    &s[..s.len() - s.trim_start_matches([' ', '\t']).len()]
}

fn line_text(line: &LineSpec) -> String {
    let mut out = String::new();
    for span in &line.spans {
        out.push_str(&span.text);
    }
    out
}

fn first_editable_line(lines: &[LineSpec]) -> usize {
    lines.iter().position(LineSpec::is_editable).unwrap_or(0)
}

fn build_empty_buffers(lines: &[LineSpec], target_lines: &[String]) -> Vec<String> {
    lines
        .iter()
        .enumerate()
        .map(|(i, l)| match l.kind {
            LineKind::Context | LineKind::Removed => target_lines[i].clone(),
            LineKind::Added => String::new(),
        })
        .collect()
}

/// Finds the contiguous run of `auto_skip` spans containing `cursor_col`.
/// Returns `(run_start_col, run_end_col, last_span_idx_in_run, concatenated_text)`.
pub fn find_active_skip_run(
    spans: &[TokenSpan],
    cursor_col: usize,
) -> Option<(usize, usize, usize, String)> {
    let mut col = 0usize;
    let mut i = 0usize;
    while i < spans.len() {
        let len = spans[i].text.chars().count();
        if !spans[i].auto_skip {
            col += len;
            i += 1;
            continue;
        }
        let run_start = col;
        let mut run_end = col + len;
        let mut end_span_idx = i;
        let mut text = spans[i].text.clone();
        i += 1;
        while i < spans.len() && spans[i].auto_skip {
            let next_len = spans[i].text.chars().count();
            run_end += next_len;
            end_span_idx = i;
            text.push_str(&spans[i].text);
            i += 1;
        }
        if cursor_col >= run_start && cursor_col < run_end {
            return Some((run_start, run_end, end_span_idx, text));
        }
        col = run_end;
    }
    None
}

// Rust's parser identifies comments without matching `//` inside URLs, raw
// strings, or multiline literals. Its line indices match the compiled file.
fn rust_line_comment_offsets(lines: &[LineSpec]) -> Vec<Option<usize>> {
    let mut offsets = vec![None; lines.len()];
    let source = lines.iter().map(line_text).collect::<Vec<_>>().join("\n");
    let mut parser = tree_sitter::Parser::new();
    if parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .is_err()
    {
        return offsets;
    }
    let Some(tree) = parser.parse(&source, None) else {
        return offsets;
    };
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        if node.kind() == "line_comment" {
            let pos = node.start_position();
            if let Some(offset) = offsets.get_mut(pos.row) {
                *offset = Some(pos.column);
            }
        }
        if cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return offsets;
            }
        }
    }
}

impl TypingSession {
    /// Creates a fresh typing session from parsed [`LineSpec`]s.
    pub fn new(lines: Vec<LineSpec>) -> Self {
        Self::new_with_comments(lines, false)
    }

    /// Rust's line comments are reference text in guided learner lessons,
    /// while Studio editing and non-Rust sessions keep the existing behavior.
    pub fn new_guided_rust(lines: Vec<LineSpec>) -> Self {
        Self::new_with_comments(lines, true)
    }

    fn new_with_comments(mut lines: Vec<LineSpec>, guide_rust: bool) -> Self {
        // Keep one stored buffer per formerly editable row. Old saves will
        // still line up even if a whole comment row becomes read-only.
        let saved_rows = lines.iter().map(LineSpec::is_editable).collect();
        let mut comment_suffixes = vec![None; lines.len()];
        if guide_rust && !lines.iter().any(LineSpec::is_removed) {
            for (row, offset) in rust_line_comment_offsets(&lines).into_iter().enumerate() {
                let Some(comment_start) = offset.filter(|_| lines[row].is_editable()) else {
                    continue;
                };
                let line = &mut lines[row];
                let text = line_text(line);
                let Some(before) = text.get(..comment_start) else {
                    continue;
                };
                let cut = before.trim_end().len();
                if cut == 0 {
                    line.kind = LineKind::Context;
                    continue;
                }
                let mut start = 0;
                line.spans.retain_mut(|span| {
                    let end = start + span.text.len();
                    let keep = start < cut;
                    if keep && end > cut {
                        span.text.truncate(cut - start);
                    }
                    start = end;
                    keep
                });
                comment_suffixes[row] = Some(text[cut..].to_owned());
            }
        }

        let target_lines: Vec<String> = lines.iter().map(line_text).collect();
        let line_buffers = build_empty_buffers(&lines, &target_lines);
        let mut session = Self {
            lines,
            target_lines,
            line_buffers,
            saved_rows,
            comment_suffixes,
            cursor_line: 0,
            cursor_col: 0,
            compiler_error_lines: HashSet::new(),
        };
        session.start_at_first_token();
        session
    }

    fn starting_position(&self) -> (usize, &str) {
        self.lines
            .iter()
            .zip(&self.target_lines)
            .position(|(line, target)| line.is_editable() && !target.trim().is_empty())
            .map_or_else(
                || (first_editable_line(&self.lines), ""),
                |i| (i, leading_indent(&self.target_lines[i])),
            )
    }

    fn start_at_first_token(&mut self) {
        let (line, indent) = self.starting_position();
        let indent = indent.to_owned();
        self.cursor_line = line;
        self.cursor_col = indent.chars().count();
        if self.lines.get(line).is_some_and(LineSpec::is_editable) {
            self.line_buffers[line] = indent;
        }
    }

    // The indent supplied by the editor is not learner progress. Keep an
    // untouched lesson eligible for preview and don't persist it as worked on.
    fn is_pristine(&self) -> bool {
        let (start, indent) = self.starting_position();
        self.lines
            .iter()
            .zip(&self.line_buffers)
            .enumerate()
            .all(|(i, (line, buffer))| {
                !line.is_editable() || buffer.is_empty() || (i == start && buffer == indent)
            })
    }

    /// Returns `true` if the session has at least one editable (`LineKind::Added`) line.
    pub fn has_editable_lines(&self) -> bool {
        self.lines.iter().any(LineSpec::is_editable)
    }

    /// Restores editable line buffers from a serialized progress string (editable lines joined by
    /// `\n`), positioning the cursor at the end of the last non-empty editable line.
    pub fn restore(&mut self, saved_source: &str) {
        self.line_buffers = build_empty_buffers(&self.lines, &self.target_lines);
        self.compiler_error_lines.clear();
        if !saved_source.is_empty() {
            let mut saved_iter = saved_source.split('\n');
            for i in 0..self.lines.len() {
                if self.saved_rows[i]
                    && let Some(s) = saved_iter.next()
                    && self.lines[i].is_editable()
                {
                    self.restore_legacy_line(i, s);
                }
            }
        }
        if self.is_pristine() {
            self.start_at_first_token();
        } else {
            let (ln, col) = self.initial_cursor();
            self.cursor_line = ln;
            self.cursor_col = col;
        }
    }

    /// Serializes editable line buffers for persistence (editable lines joined by `\n`).
    /// Returns an empty string until the learner changes the starter buffer.
    pub fn serialize_progress(&self) -> String {
        if self.is_pristine() {
            return String::new();
        }
        self.saved_rows
            .iter()
            .enumerate()
            .filter(|(_, stored)| **stored)
            .map(|(row, _)| {
                let buffer = self.line_buffers[row].as_str();
                if buffer == self.target_lines[row] {
                    self.with_comment(row, buffer)
                } else {
                    Cow::Borrowed(buffer)
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn comment_suffix(&self, row: usize) -> Option<&str> {
        self.comment_suffixes.get(row).and_then(Option::as_deref)
    }

    fn with_comment<'a>(&self, row: usize, code: &'a str) -> Cow<'a, str> {
        if let Some(comment) = self.comment_suffix(row) {
            Cow::Owned(format!("{code}{comment}"))
        } else {
            Cow::Borrowed(code)
        }
    }

    /// Full expected source, including the read-only comment if present.
    pub fn target_source_line(&self, row: usize) -> Option<Cow<'_, str>> {
        self.target_lines
            .get(row)
            .map(|s| self.with_comment(row, s))
    }

    /// Drop an old saved comment only after the original expected code. Keep
    /// partial input and typos in the code itself.
    pub fn restore_legacy_line(&mut self, row: usize, saved: &str) {
        let target = self.target_lines[row].as_str();
        let code = if let Some(comment) = self.comment_suffix(row)
            && let Some(tail) = saved.strip_prefix(target)
            && (comment.starts_with(tail) || tail.trim_start().starts_with("//"))
        {
            target
        } else {
            saved
        };
        self.line_buffers[row] = code.to_owned();
    }

    /// Clears learner edits and puts the cursor at the first editable token.
    pub fn reset(&mut self) {
        self.line_buffers = build_empty_buffers(&self.lines, &self.target_lines);
        self.compiler_error_lines.clear();
        self.start_at_first_token();
    }

    /// Fills every editable line with its exact target text and moves the cursor to the end of
    /// the last editable line.
    pub fn auto_complete(&mut self) {
        for (i, line) in self.lines.iter().enumerate() {
            if line.is_editable() {
                self.line_buffers[i] = self.target_lines[i].clone();
            }
        }
        self.compiler_error_lines.clear();
        let (ln, col) = self.initial_cursor();
        self.cursor_line = ln;
        self.cursor_col = col;
    }

    /// Assembles the compilable source string from the current buffers.
    ///
    /// [`LineKind::Removed`] rows are strictly excluded so deleted diff lines are never passed to
    /// `rustc`.
    pub fn assemble_source(&self) -> String {
        self.lines
            .iter()
            .enumerate()
            .filter(|(_, l)| !l.is_removed())
            .map(|(i, _)| self.with_comment(i, &self.line_buffers[i]))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Maps a 0-based display index in `self.lines` to its 1-based line number in
    /// [`Self::assemble_source`], returning `None` for [`LineKind::Removed`] lines.
    pub fn compiled_line_number(&self, display_idx: usize) -> Option<usize> {
        let line = self.lines.get(display_idx)?;
        if line.is_removed() {
            return None;
        }
        let compiled_idx = self.lines[..display_idx]
            .iter()
            .filter(|l| !l.is_removed())
            .count();
        Some(compiled_idx + 1)
    }

    /// Maps a 1-based compiled line number (e.g. from `rustc`) back to its 0-based display index
    /// in `self.lines`.
    pub fn display_index_for_compiled_line(&self, compiled_line_1based: usize) -> Option<usize> {
        if compiled_line_1based == 0 {
            return None;
        }
        let mut seen = 0usize;
        for (idx, line) in self.lines.iter().enumerate() {
            if line.is_removed() {
                continue;
            }
            seen += 1;
            if seen == compiled_line_1based {
                return Some(idx);
            }
        }
        None
    }

    /// Populates `self.compiler_error_lines` from 1-based `rustc` line numbers, mapping them to
    /// display indices while skipping [`LineKind::Removed`] rows.
    pub fn set_compiler_error_lines_1based(&mut self, compiled_lines_1based: &[usize]) {
        self.compiler_error_lines = compiled_lines_1based
            .iter()
            .filter_map(|&ln| self.display_index_for_compiled_line(ln))
            .collect();
    }

    /// Computes live typing statistics over all editable (`LineKind::Added`) lines.
    pub fn stats(&self) -> TypingStats {
        let mut target_chars = 0usize;
        let mut typed_chars = 0usize;
        let mut matched_chars = 0usize;
        let mut error_count = 0usize;
        let mut all_match = true;

        for (i, line) in self.lines.iter().enumerate() {
            if !line.is_editable() {
                continue;
            }
            let target: Vec<char> = self.target_lines[i].chars().collect();
            let actual: Vec<char> = self.line_buffers[i].chars().collect();
            target_chars += target.len();
            typed_chars += actual.len();

            if actual != target {
                all_match = false;
            }
            for (idx, &a) in actual.iter().enumerate() {
                if target.get(idx) == Some(&a) {
                    matched_chars += 1;
                } else {
                    error_count += 1;
                }
            }
        }

        if self.is_pristine() {
            typed_chars = 0;
            matched_chars = 0;
        }
        let accuracy = (typed_chars.saturating_sub(error_count) * 100)
            .checked_div(typed_chars)
            .unwrap_or(100);
        let is_complete = target_chars > 0 && all_match;
        TypingStats {
            typed_chars,
            target_chars,
            matched_chars,
            error_count,
            accuracy,
            is_complete,
        }
    }

    fn initial_cursor(&self) -> (usize, usize) {
        let mut last_non_empty = None;
        for (i, line) in self.lines.iter().enumerate() {
            if line.is_editable() && !self.line_buffers[i].is_empty() {
                last_non_empty = Some(i);
            }
        }
        let ln = last_non_empty.unwrap_or_else(|| first_editable_line(&self.lines));
        let col = self.line_buffers.get(ln).map_or(0, |s| s.chars().count());
        (ln, col)
    }

    fn prev_editable_line(&self, from: usize) -> Option<usize> {
        (0..from).rev().find(|&i| self.lines[i].is_editable())
    }

    fn next_editable_line(&self, from: usize) -> Option<usize> {
        ((from + 1)..self.lines.len()).find(|&i| self.lines[i].is_editable())
    }

    pub fn move_cursor(&mut self, line: usize, col: usize) {
        if line >= self.lines.len() || !self.lines[line].is_editable() {
            return;
        }
        let max_col = self.line_buffers[line].chars().count();
        self.cursor_line = line;
        self.cursor_col = col.min(max_col);
    }

    pub fn move_up(&mut self) {
        if let Some(prev) = self.prev_editable_line(self.cursor_line) {
            let max_col = self.line_buffers[prev].chars().count();
            self.cursor_line = prev;
            self.cursor_col = self.cursor_col.min(max_col);
        }
    }

    pub fn move_down(&mut self) {
        if let Some(next) = self.next_editable_line(self.cursor_line) {
            let max_col = self.line_buffers[next].chars().count();
            self.cursor_line = next;
            self.cursor_col = self.cursor_col.min(max_col);
        }
    }

    pub fn move_left(&mut self) {
        if self.cursor_col > 0 {
            self.cursor_col -= 1;
        } else if let Some(prev) = self.prev_editable_line(self.cursor_line) {
            self.cursor_line = prev;
            self.cursor_col = self.line_buffers[prev].chars().count();
        }
    }

    pub fn move_right(&mut self) {
        let len = self
            .line_buffers
            .get(self.cursor_line)
            .map_or(0, |s| s.chars().count());
        if self.cursor_col < len {
            self.cursor_col += 1;
        } else if let Some(next) = self.next_editable_line(self.cursor_line) {
            self.cursor_line = next;
            self.cursor_col = 0;
        }
    }

    pub fn move_home(&mut self) {
        let indent_len = self
            .line_buffers
            .get(self.cursor_line)
            .map_or(0, |s| leading_indent(s).chars().count());
        self.cursor_col = if self.cursor_col == indent_len {
            0
        } else {
            indent_len
        };
    }

    pub fn move_end(&mut self) {
        self.cursor_col = self
            .line_buffers
            .get(self.cursor_line)
            .map_or(0, |s| s.chars().count());
    }

    pub fn handle_char(&mut self, ch: char) {
        let line_idx = self.cursor_line;
        if self.lines.get(line_idx).is_none_or(|l| !l.is_editable()) {
            return;
        }
        self.compiler_error_lines.remove(&line_idx);

        let byte_idx = char_to_byte_idx(&self.line_buffers[line_idx], self.cursor_col);
        self.line_buffers[line_idx].insert(byte_idx, ch);
        self.cursor_col += 1;
    }

    pub fn handle_backspace(&mut self) {
        let line_idx = self.cursor_line;
        if self.lines.get(line_idx).is_none_or(|l| !l.is_editable()) {
            return;
        }
        self.compiler_error_lines.remove(&line_idx);

        if self.cursor_col > 0 {
            let start_b = char_to_byte_idx(&self.line_buffers[line_idx], self.cursor_col - 1);
            let end_b = char_to_byte_idx(&self.line_buffers[line_idx], self.cursor_col);
            self.line_buffers[line_idx].replace_range(start_b..end_b, "");
            self.cursor_col -= 1;
        } else if let Some(prev) = self.prev_editable_line(line_idx) {
            self.cursor_line = prev;
            self.cursor_col = self.line_buffers[prev].chars().count();
        }
    }

    pub fn handle_delete(&mut self) {
        let line_idx = self.cursor_line;
        if self.lines.get(line_idx).is_none_or(|l| !l.is_editable()) {
            return;
        }
        let len = self.line_buffers[line_idx].chars().count();
        if self.cursor_col < len {
            self.compiler_error_lines.remove(&line_idx);
            let start_b = char_to_byte_idx(&self.line_buffers[line_idx], self.cursor_col);
            let end_b = char_to_byte_idx(&self.line_buffers[line_idx], self.cursor_col + 1);
            self.line_buffers[line_idx].replace_range(start_b..end_b, "");
        }
    }

    pub fn handle_ctrl_w(&mut self) {
        let line_idx = self.cursor_line;
        if self.lines.get(line_idx).is_none_or(|l| !l.is_editable()) {
            return;
        }
        self.compiler_error_lines.remove(&line_idx);

        if self.cursor_col == 0 {
            if let Some(prev) = self.prev_editable_line(line_idx) {
                self.cursor_line = prev;
                self.cursor_col = self.line_buffers[prev].chars().count();
            }
            return;
        }

        let chars: Vec<char> = self.line_buffers[line_idx].chars().collect();
        let clamped_col = self.cursor_col.min(chars.len());
        let all_ws_before = chars[..clamped_col].iter().all(|c| c.is_whitespace());
        if all_ws_before {
            let end_b = char_to_byte_idx(&self.line_buffers[line_idx], clamped_col);
            self.line_buffers[line_idx].replace_range(0..end_b, "");
            if let Some(prev) = self.prev_editable_line(line_idx) {
                self.cursor_line = prev;
                self.cursor_col = self.line_buffers[prev].chars().count();
            } else {
                self.cursor_col = 0;
            }
            return;
        }

        let mut new_col = clamped_col;
        while new_col > 0 && chars[new_col - 1].is_whitespace() {
            new_col -= 1;
        }
        while new_col > 0 && !chars[new_col - 1].is_whitespace() {
            new_col -= 1;
        }
        let start_b = char_to_byte_idx(&self.line_buffers[line_idx], new_col);
        let end_b = char_to_byte_idx(&self.line_buffers[line_idx], clamped_col);
        self.line_buffers[line_idx].replace_range(start_b..end_b, "");
        self.cursor_col = new_col;
    }

    pub fn handle_tab(&mut self) {
        let line_idx = self.cursor_line;
        if self.lines.get(line_idx).is_none_or(|l| !l.is_editable()) {
            return;
        }
        self.compiler_error_lines.remove(&line_idx);

        if let Some((run_start, _run_end, _end_span_idx, run_text)) = self.active_skip_run() {
            let target_slice: String = run_text.chars().skip(self.cursor_col - run_start).collect();
            let cur_chars: Vec<char> = self.line_buffers[line_idx].chars().collect();
            let mut to_insert = target_slice;
            if let Some(last_ch) = to_insert.chars().last()
                && matches!(last_ch, '"' | ')' | ']' | '}')
                && cur_chars.get(self.cursor_col) == Some(&last_ch)
            {
                to_insert.pop();
                let byte_idx = char_to_byte_idx(&self.line_buffers[line_idx], self.cursor_col);
                self.line_buffers[line_idx].insert_str(byte_idx, &to_insert);
                self.cursor_col += to_insert.chars().count() + 1;
            } else {
                let byte_idx = char_to_byte_idx(&self.line_buffers[line_idx], self.cursor_col);
                self.line_buffers[line_idx].insert_str(byte_idx, &to_insert);
                self.cursor_col += to_insert.chars().count();
            }
            return;
        }

        let byte_idx = char_to_byte_idx(&self.line_buffers[line_idx], self.cursor_col);
        self.line_buffers[line_idx].insert_str(byte_idx, "    ");
        self.cursor_col += 4;
    }

    pub fn handle_enter(&mut self) {
        let mut next = self.next_editable_line(self.cursor_line);
        while let Some(next_ln) = next {
            if self.line_buffers[next_ln].is_empty() {
                let indent = leading_indent(&self.target_lines[next_ln]);
                self.cursor_line = next_ln;
                self.cursor_col = indent.chars().count();
                self.line_buffers[next_ln] = indent.to_owned();
                return;
            }
            if self.line_buffers[next_ln] == self.target_lines[next_ln] {
                if let Some(after) = self.next_editable_line(next_ln) {
                    next = Some(after);
                    continue;
                }
                self.cursor_line = next_ln;
                self.cursor_col = self.line_buffers[next_ln].chars().count();
                return;
            }
            self.cursor_line = next_ln;
            self.cursor_col = self.line_buffers[next_ln].chars().count();
            return;
        }
    }

    pub fn active_skip_run(&self) -> Option<(usize, usize, usize, String)> {
        let line = self.lines.get(self.cursor_line)?;
        if !line.is_editable() {
            return None;
        }
        find_active_skip_run(&line.spans, self.cursor_col)
    }

    pub fn line_has_typing_error(&self, line_idx: usize) -> bool {
        let Some(line) = self.lines.get(line_idx) else {
            return false;
        };
        if !line.is_editable() {
            return false;
        }
        let target_chars: Vec<char> = self.target_lines[line_idx].chars().collect();
        let actual_chars: Vec<char> = self.line_buffers[line_idx].chars().collect();
        actual_chars
            .iter()
            .enumerate()
            .any(|(i, &a)| target_chars.get(i) != Some(&a))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::parse_lesson_file_with_diff;
    use crate::syntax::parse_lesson_source;

    #[test]
    fn removed_lines_are_excluded_from_assemble_source_and_line_mapping() {
        let prev = "fn main() {\n    let old = 1;\n}";
        let curr = "fn main() {\n    let new = 2;\n}";
        let specs = parse_lesson_file_with_diff(Some(prev), curr);
        let mut session = TypingSession::new(specs);

        // Display lines: 0=Context("fn main() {"), 1=Removed("    let old = 1;"), 2=Added("    let new = 2;"), 3=Context("}")
        assert_eq!(session.lines.len(), 4);
        assert_eq!(session.cursor_line, 2);
        assert_eq!(session.compiled_line_number(0), Some(1));
        assert_eq!(session.compiled_line_number(1), None);
        assert_eq!(session.compiled_line_number(2), Some(2));
        assert_eq!(session.compiled_line_number(3), Some(3));

        assert_eq!(session.display_index_for_compiled_line(1), Some(0));
        assert_eq!(session.display_index_for_compiled_line(2), Some(2));
        assert_eq!(session.display_index_for_compiled_line(3), Some(3));

        session.set_compiler_error_lines_1based(&[2]);
        assert!(session.compiler_error_lines.contains(&2));
        assert!(!session.compiler_error_lines.contains(&1));

        session.auto_complete();
        assert_eq!(
            session.assemble_source(),
            "fn main() {\n    let new = 2;\n}"
        );
        assert!(session.stats().is_complete);
        assert_eq!(session.stats().error_count, 0);
    }

    #[test]
    fn guided_comments_are_visible_source_and_never_typing_work() {
        let annotated = r##"/// @static fn main() {
    // Think of this as a reminder.
    let url = "https://example.com"; // Leave the URL intact.
    let literal = r#"
// text within a raw string, not a comment
"#;
    println!("{url}: {literal}");
/// @static }"##;
        let specs = crate::syntax::parse_lesson_source(annotated);
        let mut old = TypingSession::new(specs.clone());
        old.auto_complete();
        let mut guide = TypingSession::new_guided_rust(specs);
        assert_eq!(guide.cursor_line, 2, "a comment should not receive focus");
        assert!(!guide.lines[1].is_editable());
        assert!(guide.lines[4].is_editable());
        assert_eq!(guide.comment_suffix(2), Some(" // Leave the URL intact."));
        assert_eq!(
            guide.target_lines[2],
            "    let url = \"https://example.com\";"
        );
        assert!(!guide.target_lines[2].contains("Leave"));
        guide.restore(&old.serialize_progress());
        assert!(guide.stats().is_complete);
        assert_eq!(guide.assemble_source(), old.assemble_source());
        assert_eq!(guide.serialize_progress(), old.serialize_progress());
    }

    #[test]
    fn comments_do_not_shift_partial_saved_input_or_block_a_completed_line() {
        let source = "// explanation\nlet x = 42; // trailing note\nprintln!(\"{x}\");";
        let specs = crate::syntax::parse_lesson_source(source);
        let mut guide = TypingSession::new_guided_rust(specs);
        guide.restore("// explan\nlet x = 42; // trail\nprintl");
        assert_eq!(guide.line_buffers[1], "let x = 42;");
        assert_eq!(guide.line_buffers[2], "printl");
        assert_eq!(guide.stats().error_count, 0);
        guide.restore("// explan\nlet x = 42;\n");
        guide.move_cursor(1, guide.target_lines[1].len());
        guide.handle_enter();
        assert_eq!(guide.cursor_line, 2);
        assert_eq!(
            guide.assemble_source().lines().nth(1),
            Some("let x = 42; // trailing note")
        );
    }

    #[test]
    fn typing_backspace_ctrl_w_enter_and_skip_tab_work() {
        let src = "/// @static fn main() {\n    let c = /*@skip*/rgb(0x22d3ee)/*@endskip*/;\n    println!(\"{c:?}\");\n/// @static }";
        let specs = parse_lesson_source(src);
        let mut session = TypingSession::new(specs);

        assert_eq!(session.cursor_line, 1);
        assert_eq!(session.cursor_col, 4);

        for ch in "let c = ".chars() {
            session.handle_char(ch);
        }
        assert!(session.active_skip_run().is_some());
        session.handle_tab();
        session.handle_char(';');
        assert_eq!(session.line_buffers[1], "    let c = rgb(0x22d3ee);");
        assert!(!session.line_has_typing_error(1));

        session.handle_enter();
        assert_eq!(session.cursor_line, 2);
        // Auto-indented 4 spaces
        assert_eq!(session.line_buffers[2], "    ");
        assert_eq!(session.cursor_col, 4);

        for ch in "bad word".chars() {
            session.handle_char(ch);
        }
        assert!(session.line_has_typing_error(2));
        session.handle_ctrl_w();
        assert_eq!(session.line_buffers[2], "    bad ");
        session.handle_backspace();
        assert_eq!(session.line_buffers[2], "    bad");
    }

    #[test]
    fn reset_auto_complete_and_restore_round_trip() {
        let src = "/// @static use std::fmt;\nlet a = 1;\nlet b = 2;";
        let specs = parse_lesson_source(src);
        let mut session = TypingSession::new(specs);

        session.auto_complete();
        assert!(session.stats().is_complete);
        let saved = session.serialize_progress();
        assert_eq!(saved, "let a = 1;\nlet b = 2;");

        session.reset();
        assert!(!session.stats().is_complete);
        assert_eq!(session.stats().typed_chars, 0);
        assert_eq!(session.cursor_line, 1);
        assert_eq!(session.cursor_col, 0);

        session.restore(&saved);
        assert!(session.stats().is_complete);
        assert_eq!(session.cursor_line, 2);
        assert_eq!(session.cursor_col, "let b = 2;".len());
    }

    #[test]
    fn starts_on_the_first_editable_token_without_recording_the_indent_as_work() {
        let src = "/// @static fn main() {\n\n        println!(\"Hi\");\n/// @static }";
        let mut session = TypingSession::new(parse_lesson_source(src));
        assert_eq!((session.cursor_line, session.cursor_col), (2, 8));
        assert_eq!(session.line_buffers[2], "        ");
        assert_eq!(session.stats().typed_chars, 0);
        assert_eq!(session.stats().matched_chars, 0);
        assert_eq!(session.serialize_progress(), "");

        session.handle_char('p');
        assert_eq!(session.line_buffers[2], "        p");
        let saved = session.serialize_progress();
        session.reset();
        assert_eq!((session.cursor_line, session.cursor_col), (2, 8));
        session.restore(&saved);
        assert_eq!((session.cursor_line, session.cursor_col), (2, 9));
        assert_eq!(session.line_buffers[2], "        p");
        session.restore("");
        assert_eq!((session.cursor_line, session.cursor_col), (2, 8));
        assert_eq!(session.serialize_progress(), "");
    }

    #[test]
    fn multibyte_utf8_editing_works() {
        let src = "let msg = \"🚀 café\";";
        let specs = parse_lesson_source(src);
        let mut session = TypingSession::new(specs);

        for ch in src.chars() {
            session.handle_char(ch);
        }
        assert!(session.stats().is_complete);
        session.handle_backspace();
        session.handle_backspace();
        assert_eq!(session.line_buffers[0], "let msg = \"🚀 café");
        session.move_left();
        session.handle_delete();
        assert_eq!(session.line_buffers[0], "let msg = \"🚀 caf");
    }
}
