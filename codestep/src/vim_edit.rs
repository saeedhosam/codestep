mod extended;
mod motions;
mod replay;
use crate::{CodeStepApp, storage::TypingStyle};
pub(crate) use extended::Keys;
use gpui::{
    Context, Entity, EntityInputHandler, Focusable as _, IntoElement, Keystroke, Window, canvas,
    div, fill, font, prelude::*, px, rgb,
};
use gpui_component::{
    WindowExt,
    input::{Delete, EditorState, MoveLeft, Redo, Rope, RopeExt, Undo},
    tooltip::Tooltip,
};
use std::ops::Range;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum Mode {
    #[default]
    Normal,
    Insert,
    OperatorPending(Operator, usize),
    WordObjectPending(Operator, WordScope, usize),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Operator {
    Change,
    Delete,
    Yank,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum WordScope {
    Inner,
    Around,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Motion {
    Left,
    Down,
    Up,
    Right,
    NextWord,
    PrevWord,
    Start,
    End,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Command {
    Pass,
    Ignore,
    Insert,
    Append,
    InsertIndented,
    AppendLine,
    Normal,
    BeginOperator(Operator),
    BeginWordObject(Operator, WordScope),
    ApplyWordObject(Operator, WordScope, bool),
    Put { after: bool },
    HoverDocs,
    Move(Motion),
    Edit(Edit),
    Undo,
    Redo,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Edit {
    DeleteChar,
    SubstituteChar,
    ChangeLine,
    ChangeTail,
    DeleteTail,
}

fn command(mode: Mode, event: &Keystroke) -> Command {
    use Command::{Append, Ignore, Insert, Move, Normal, Pass, Undo};
    use Motion::{Down, End, Left, NextWord, PrevWord, Right, Start, Up};

    let mods = event.modifiers;
    let key = event.key.as_str();
    // Never pass these through to the component's indentation bindings in Vim mode.
    if mods.control && !mods.alt && !mods.platform && !mods.function && !mods.shift {
        if key == "[" {
            return if mode == Mode::Insert { Normal } else { Ignore };
        }
        if key == "]" {
            return Ignore;
        }
    }
    if mode == Mode::Normal
        && mods.control
        && !mods.alt
        && !mods.platform
        && !mods.function
        && !mods.shift
        && event.key == "r"
    {
        return Command::Redo;
    }
    if mode == Mode::Insert {
        let exit = !mods.alt
            && !mods.platform
            && !mods.function
            && ((!mods.control && key == "escape") || (mods.control && !mods.shift && key == "c"));
        return if exit { Normal } else { Pass };
    }
    if mods.control || mods.alt || mods.platform || mods.function {
        return Pass;
    }
    let typed = event.key_char.as_deref().unwrap_or(key);
    match mode {
        Mode::OperatorPending(operator, _) => {
            return match (key, mods.shift) {
                ("escape", _) => Ignore,
                ("c", false) if operator == Operator::Change => Command::Edit(Edit::ChangeLine),
                ("i", false) => Command::BeginWordObject(operator, WordScope::Inner),
                ("a", false) => Command::BeginWordObject(operator, WordScope::Around),
                _ => Ignore,
            };
        }
        Mode::WordObjectPending(operator, scope, _) => {
            return if key == "w" || matches!(typed, "w" | "W") {
                Command::ApplyWordObject(operator, scope, mods.shift || typed == "W")
            } else {
                Ignore
            };
        }
        _ => {}
    }
    match (key, typed, mods.shift) {
        ("s", _, true) | (_, "S", _) => return Command::Edit(Edit::ChangeLine),
        ("c", _, true) | (_, "C", _) => return Command::Edit(Edit::ChangeTail),
        ("d", _, true) | (_, "D", _) => return Command::Edit(Edit::DeleteTail),
        ("i", _, true) | (_, "I", _) => return Command::InsertIndented,
        ("a", _, true) | (_, "A", _) => return Command::AppendLine,
        ("k", _, true) | (_, "K", _) => return Command::HoverDocs,
        ("p", _, true) | (_, "P", _) => return Command::Put { after: false },
        _ => {}
    }
    if key == "$" || typed == "$" {
        return Move(End);
    }
    if mods.shift {
        return Ignore;
    }
    match key {
        "i" => Insert,
        "a" => Append,
        "h" | "left" => Move(Left),
        "j" | "down" => Move(Down),
        "k" | "up" => Move(Up),
        "l" | "right" => Move(Right),
        "w" => Move(NextWord),
        "b" => Move(PrevWord),
        "0" | "home" => Move(Start),
        "end" => Move(End),
        "c" => Command::BeginOperator(Operator::Change),
        "d" => Command::BeginOperator(Operator::Delete),
        "y" => Command::BeginOperator(Operator::Yank),
        "p" => Command::Put { after: true },
        "s" => Command::Edit(Edit::SubstituteChar),
        "x" | "delete" => Command::Edit(Edit::DeleteChar),
        "u" => Undo,
        "escape" => Pass,
        // Normal mode does not interpret ':' or enter a command mode.
        _ => Ignore,
    }
}

fn word_kind(ch: char) -> u8 {
    if ch.is_whitespace() {
        0
    } else if ch.is_alphanumeric() || ch == '_' {
        1
    } else {
        2
    }
}

// Vim's small words distinguish identifiers from punctuation; a big WORD
// is any nonblank run. Work in UTF-8 offsets so GPUI's range conversion
// can also handle non-ASCII source and supplementary-plane characters.
fn word_object(line: &str, offset: usize, scope: WordScope, big: bool) -> Option<Range<usize>> {
    let class = |ch| word_object_kind(ch, big);
    let Some((cursor, ch)) = line.char_indices().rev().find(|(i, _)| *i <= offset) else {
        return (scope == WordScope::Inner).then_some(0..0);
    };
    let kind = class(ch);
    let mut start = cursor;
    let mut end = cursor + ch.len_utf8();
    for (i, ch) in line[..cursor].char_indices().rev() {
        if class(ch) != kind {
            break;
        }
        start = i;
    }
    for ch in line[end..].chars() {
        if class(ch) != kind {
            break;
        }
        end += ch.len_utf8();
    }
    if scope == WordScope::Around {
        if kind == 0 {
            // On blanks, include the following word, not its trailing space.
            let next_kind = class(line[end..].chars().next()?);
            end += line[end..]
                .chars()
                .take_while(|&ch| class(ch) == next_kind)
                .map(char::len_utf8)
                .sum::<usize>();
        } else {
            let trailing = line[end..]
                .chars()
                .take_while(|&ch| class(ch) == 0)
                .map(char::len_utf8)
                .sum::<usize>();
            if trailing > 0 {
                end += trailing;
            } else {
                // Use preceding blanks between tokens, but preserve indentation.
                let leading = line[..start]
                    .chars()
                    .rev()
                    .take_while(|&ch| class(ch) == 0)
                    .map(char::len_utf8)
                    .sum::<usize>();
                if leading < start {
                    start -= leading;
                }
            }
        }
    }
    Some(start..end)
}

fn word_object_kind(ch: char, big: bool) -> u8 {
    let kind = word_kind(ch);
    if big && kind != 0 { 1 } else { kind }
}

fn word_object_in_buffer(
    rope: &Rope,
    row: usize,
    line: &str,
    offset: usize,
    scope: WordScope,
    big: bool,
) -> Option<Range<usize>> {
    let line_start = rope.line_start_offset(row);
    if let Some(range) = word_object(line, offset, scope, big) {
        return Some(line_start + range.start..line_start + range.end);
    }
    // An around object starting on trailing whitespace may continue to the
    // next word on a later line. Starting *on a word* never eats its newline.
    let start = line.trim_end_matches(char::is_whitespace).len();
    let end = ((row + 1)..rope.lines_len()).find_map(|next_row| {
        let next_line = rope.slice_line(next_row).to_string();
        let next_line = next_line.trim_start_matches(char::is_whitespace);
        let kind = word_object_kind(next_line.chars().next()?, big);
        let end = next_line
            .chars()
            .take_while(|&ch| word_object_kind(ch, big) == kind)
            .map(char::len_utf8)
            .sum::<usize>();
        let line_len = rope.slice_line(next_row).len();
        Some(rope.line_start_offset(next_row) + line_len - next_line.len() + end)
    })?;
    Some(line_start + start..end)
}

fn word_column(line: &str, col: usize, forward: bool) -> Option<usize> {
    let classes: Vec<_> = line.chars().map(word_kind).collect();
    let mut col = col.min(classes.len());
    if forward {
        let initial = *classes.get(col)?;
        while classes.get(col) == Some(&initial) {
            col += 1;
        }
        while classes.get(col) == Some(&0) {
            col += 1;
        }
        (col < classes.len()).then_some(col)
    } else {
        col = col.checked_sub(1)?;
        while col > 0 && classes[col] == 0 {
            col -= 1;
        }
        let initial = classes[col];
        if initial == 0 {
            return None;
        }
        while col > 0 && classes[col - 1] == initial {
            col -= 1;
        }
        Some(col)
    }
}

fn target(
    row: usize,
    col: usize,
    motion: Motion,
    line_count: usize,
    line_at: impl Fn(usize) -> String,
) -> (usize, usize) {
    let line = line_at(row);
    let end = line.chars().count().saturating_sub(1);
    match motion {
        Motion::Left => (row, col.saturating_sub(1).min(end)),
        Motion::Right => (row, col.saturating_add(1).min(end)),
        Motion::Start => (row, 0),
        Motion::End => (row, end),
        Motion::Up | Motion::Down => {
            let next_row = if motion == Motion::Up {
                row.checked_sub(1)
            } else {
                (row + 1 < line_count).then_some(row + 1)
            };
            next_row.map_or((row, col), |r| {
                (r, col.min(line_at(r).chars().count().saturating_sub(1)))
            })
        }
        Motion::NextWord | Motion::PrevWord => {
            let forward = motion == Motion::NextWord;
            if let Some(c) = word_column(&line, col, forward) {
                return (row, c);
            }
            let next = if forward {
                ((row + 1)..line_count).find_map(|r| {
                    let s = line_at(r);
                    if s.is_empty() {
                        Some((r, 0))
                    } else {
                        s.chars().position(|ch| !ch.is_whitespace()).map(|c| (r, c))
                    }
                })
            } else {
                (0..row).rev().find_map(|r| {
                    let s = line_at(r);
                    if s.is_empty() {
                        Some((r, 0))
                    } else {
                        word_column(&s, s.chars().count(), false).map(|c| (r, c))
                    }
                })
            };
            next.unwrap_or((row, if forward { end } else { 0 }))
        }
    }
}

fn indentation_bytes(line: &str) -> usize {
    line.bytes()
        .take_while(|ch| matches!(ch, b' ' | b'\t'))
        .count()
}

fn line_edit_range(line: &str, byte_offset: usize, edit: Edit) -> Range<usize> {
    let start = if edit == Edit::ChangeLine {
        indentation_bytes(line)
    } else {
        byte_offset.min(line.len())
    };
    start..line.len()
}

fn move_to_byte(
    state: &mut EditorState,
    byte: usize,
    window: &mut Window,
    cx: &mut Context<EditorState>,
) {
    let position = state.text().offset_to_position(byte);
    state.set_cursor_position(position, window, cx);
}

pub(crate) struct ChangeSession {
    original: Rope,
    after_delete: Rope,
    cursor: usize,
}

// Keep the unchanged prefix and suffix out of the history entry. If the net
// change only inserts text, include one unchanged neighbor so GPUI treats
// this replay as a replacement rather than a new interactive keystroke.
fn net_replacement<'a>(before: &str, after: &'a str) -> (Range<usize>, &'a str) {
    let commons = |a: char, b: char| (a == b).then_some(a.len_utf8());
    let prefix = before
        .chars()
        .zip(after.chars())
        .map_while(|(a, b)| commons(a, b))
        .sum::<usize>();
    let mut suffix = before[prefix..]
        .chars()
        .rev()
        .zip(after[prefix..].chars().rev())
        .map_while(|(a, b)| commons(a, b))
        .sum::<usize>();
    let mut start = prefix;
    if before.len() - suffix == prefix {
        if let Some(prev) = before[..prefix].chars().next_back() {
            start -= prev.len_utf8();
        } else if let Some(next) = before[prefix..].chars().next() {
            suffix -= next.len_utf8();
        }
    }
    (
        start..before.len() - suffix,
        &after[start..after.len() - suffix],
    )
}

// The pinned editor exposes no transaction bracket for a client. Rewind
// only this Insert session using the editor's own undo stack, then record the
// net replacement once through the standard range-edit API. Native undo and
// redo can then operate on the result with no separate Vim history stack.
fn finish_change(
    change: ChangeSession,
    editor: &Entity<EditorState>,
    window: &mut Window,
    cx: &mut Context<CodeStepApp>,
) {
    let state = editor.read(cx);
    let final_text = state.text().clone();
    if change.after_delete == change.original {
        return;
    }
    let final_cursor = state.cursor();
    let focus = state.focus_handle(cx);
    let mut rewound = 0;
    // Bounded so a broken/missing native history boundary cannot stall input.
    // Native redo of those same steps restores the final draft on failure.
    // Always unwind the first change even when the learner retyped the exact
    // original. Buffer equality alone cannot tell those history positions apart.
    while rewound < 128 && (rewound == 0 || editor.read(cx).text() != &change.original) {
        let previous = editor.read(cx).text().clone();
        focus.dispatch_action(&Undo, window, cx);
        if editor.read(cx).text() == &previous {
            break;
        }
        rewound += 1;
    }
    if editor.read(cx).text() != &change.original {
        for _ in 0..rewound {
            focus.dispatch_action(&Redo, window, cx);
        }
        editor.update(cx, |state, cx| {
            restore_final_draft(state, &final_text, final_cursor, window, cx);
        });
        return;
    }
    if final_text == change.original {
        editor.update(cx, |state, cx| {
            move_to_byte(state, final_cursor, window, cx)
        });
        return;
    }
    let before = change.original.to_string();
    let after = final_text.to_string();
    let (range, replacement) = net_replacement(&before, &after);
    let range = change.original.offset_to_offset_utf16(range.start)
        ..change.original.offset_to_offset_utf16(range.end);
    editor.update(cx, |state, cx| {
        move_to_byte(state, change.cursor, window, cx);
        state.replace_text_in_range(Some(range), replacement, window, cx);
        restore_final_draft(state, &final_text, final_cursor, window, cx);
    });
}

fn restore_final_draft(
    state: &mut EditorState,
    text: &Rope,
    cursor: usize,
    window: &mut Window,
    cx: &mut Context<EditorState>,
) {
    // Normally the replay or rollback already restored the exact buffer. If
    // the native editor normalizes an unexpected input, keep the learner's
    // final draft rather than persisting any intermediate history state.
    if state.text() != text {
        let whole = 0..state.text().len_utf16();
        state.replace_text_in_range(Some(whole), &text.to_string(), window, cx);
    }
    move_to_byte(state, cursor, window, cx);
}

impl CodeStepApp {
    pub(crate) fn reset_vim_mode(&mut self) {
        self.challenge.keys = Keys::default();
        self.challenge.vim_mode = Mode::default();
        self.challenge.vim_change = None;
    }

    pub(crate) fn finish_vim_change_before_format(
        &mut self,
        editor: &Entity<EditorState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(change) = self.challenge.vim_change.take() {
            editor.update(cx, |state, cx| state.unmark_text(window, cx));
            finish_change(change, editor, window, cx);
        }
    }

    pub(crate) fn challenge_vim_enabled(&self) -> bool {
        self.challenge_is_open() && self.all_progress.typing_style() == TypingStyle::Vim
    }

    pub(crate) fn vim_block_cursor(&self, editor: Entity<EditorState>) -> impl IntoElement + use<> {
        let colors = self.app_palette();
        let font_size = px(self.scaled_code_font());
        let family = self.code_font_family;
        // Paint after the editor so we use this frame's scrolled caret and cover
        // the native blinking beam without changing the selection or global theme.
        canvas(
            |_, _, _| (),
            move |_, _, window, cx| {
                let state = editor.read(cx);
                if !window.is_window_active() || !state.focus_handle(cx).is_focused(window) {
                    return;
                }
                let Some(geometry) = state.prepaint_caret_geometry() else {
                    return;
                };
                let mut cell = geometry.cursor_bounds();
                cell.origin.y +=
                    geometry.scroll_offset().y + (cell.size.height - geometry.line_height()) / 2.;
                cell.size.height = geometry.line_height();
                let ch = state
                    .text()
                    .char_at(state.cursor())
                    .filter(|c| !c.is_control())
                    .unwrap_or(' ');
                let run = gpui::TextRun {
                    len: ch.len_utf8(),
                    font: font(family),
                    color: rgb(colors.panel).into(),
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                let glyph =
                    window
                        .text_system()
                        .shape_line(ch.to_string().into(), font_size, &[run], None);
                cell.size.width = glyph.width;
                window.with_content_mask(
                    Some(gpui::ContentMask {
                        bounds: geometry.input_bounds(),
                    }),
                    |window| {
                        window.paint_quad(fill(cell, rgb(colors.accent)));
                        let _ = glyph.paint(
                            cell.origin,
                            cell.size.height,
                            gpui::TextAlign::Left,
                            None,
                            window,
                            cx,
                        );
                    },
                );
            },
        )
        .absolute()
        .size_full()
    }

    pub(crate) fn render_vim_indicator(&self) -> impl IntoElement {
        let app_colors = self.app_palette();
        let help = "v/V/Ctrl+V select · dd/yy line · % pair · gg/G jump · / search · gd definition · i/a/I/A insert · Esc / Ctrl+[ / Ctrl+C normal · hjkl / w b / 0 $ move · s/S/cc/C change · c/d/y + iw/aw/iW/aW · p/P put · x/D delete · u undo / Ctrl+r redo";
        div()
            .id("vim-mode")
            .text_xs()
            .flex_shrink_0()
            .whitespace_nowrap()
            .px_3()
            .py_1()
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .bg(rgb(if self.challenge.vim_mode == Mode::Insert {
                app_colors.success
            } else {
                app_colors.accent
            }))
            .text_color(rgb(app_colors.canvas))
            .child(self.challenge.keys.label().unwrap_or_else(|| {
                match self.challenge.vim_mode {
                    Mode::Normal | Mode::OperatorPending(..) | Mode::WordObjectPending(..) => {
                        "NORMAL"
                    }
                    Mode::Insert => "INSERT",
                }
                .to_string()
            }))
            .tooltip(move |window, cx| Tooltip::new(help).build(window, cx))
    }

    pub(crate) fn route_free_vim(
        &mut self,
        key: &Keystroke,
        editor: Entity<EditorState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.challenge_vim_enabled()
            || self.selector_open
            || window.has_active_dialog(cx)
            || !editor.read(cx).focus_handle(cx).is_focused(window)
        {
            return false;
        }
        if self.terminal_running {
            return false;
        }
        self.record_or_apply(key, editor, window, cx)
    }
    fn apply_vim_key(
        &mut self,
        key: &Keystroke,
        editor: Entity<EditorState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.extended(key, &editor, window, cx) {
            return true;
        }
        let mut mode = self.challenge.vim_mode;
        if let Mode::OperatorPending(_, offset) | Mode::WordObjectPending(_, _, offset) = mode {
            self.challenge.vim_mode = Mode::Normal;
            if editor.read(cx).cursor() != offset {
                mode = Mode::Normal;
            }
        }
        let cmd = command(mode, key);
        match cmd {
            Command::Pass => return false,
            Command::Ignore => return true,
            Command::HoverDocs => {
                self.open_challenge_docs(window, cx);
                return true;
            }
            _ => {}
        }
        if cmd == Command::Normal
            && let Some(change) = self.challenge.vim_change.take()
        {
            // Finish platform composition before consolidating its edits.
            editor.update(cx, |state, cx| state.unmark_text(window, cx));
            finish_change(change, &editor, window, cx);
        }
        let state = editor.read(cx);
        let row = state.cursor_position().line as usize;
        let rope = state.text();
        let line = rope.slice_line(row).to_string();
        let line = line.trim_end_matches('\r');
        let offset = state.cursor().saturating_sub(rope.line_start_offset(row));
        let col = line
            .char_indices()
            .take_while(|(byte, _)| *byte < offset)
            .count();
        let len = line.chars().count();
        let next = match cmd {
            Command::Insert => {
                self.challenge.vim_mode = Mode::Insert;
                None
            }
            Command::Append => {
                self.challenge.vim_mode = Mode::Insert;
                Some((row, col.saturating_add(1).min(len)))
            }
            Command::InsertIndented => {
                self.challenge.vim_mode = Mode::Insert;
                Some((row, indentation_bytes(line)))
            }
            Command::AppendLine => {
                self.challenge.vim_mode = Mode::Insert;
                Some((row, len))
            }
            Command::BeginOperator(operator) => {
                self.challenge.vim_mode = Mode::OperatorPending(operator, state.cursor());
                None
            }
            Command::BeginWordObject(operator, scope) => {
                self.challenge.vim_mode = Mode::WordObjectPending(operator, scope, state.cursor());
                None
            }
            Command::ApplyWordObject(operator, scope, big) => {
                if let Some(range) = word_object_in_buffer(rope, row, line, offset, scope, big) {
                    self.challenge.vim_word_register = rope.slice(range.clone()).to_string();
                    let cursor = state.cursor();
                    let start = range.start;
                    if operator == Operator::Yank {
                        extended::flash(
                            &editor,
                            std::slice::from_ref(&range),
                            self.app_palette().accent,
                            cx,
                        );
                        editor.update(cx, |state, cx| move_to_byte(state, start, window, cx));
                    } else {
                        let insert = operator == Operator::Change;
                        let original = (insert && !range.is_empty()).then(|| rope.clone());
                        let utf16 = rope.offset_to_offset_utf16(start)
                            ..rope.offset_to_offset_utf16(range.end);
                        editor.update(cx, |state, cx| {
                            move_to_byte(state, cursor, window, cx);
                            if !utf16.is_empty() {
                                state.replace_text_in_range(Some(utf16), "", window, cx);
                            }
                            let text = state.text();
                            let line = text.slice_line(row).to_string();
                            let line = line.trim_end_matches('\r');
                            let line_start = text.line_start_offset(row);
                            let normal_cursor = if !insert && start >= line_start + line.len() {
                                line.char_indices()
                                    .next_back()
                                    .map_or(start, |(i, _)| line_start + i)
                            } else {
                                start
                            };
                            move_to_byte(state, normal_cursor, window, cx);
                        });
                        if insert {
                            self.challenge.vim_mode = Mode::Insert;
                        }
                        if let Some(original) = original {
                            self.challenge.vim_change = Some(ChangeSession {
                                original,
                                after_delete: editor.read(cx).text().clone(),
                                cursor,
                            });
                        }
                    }
                }
                None
            }
            Command::Put { after } => {
                let text = &self.challenge.vim_word_register;
                if !text.is_empty() {
                    let column = if after { (col + 1).min(len) } else { col };
                    let byte = line
                        .char_indices()
                        .nth(column)
                        .map_or(line.len(), |(i, _)| i);
                    let start = rope.line_start_offset(row) + byte;
                    let utf16 = rope.offset_to_offset_utf16(start);
                    let last = text.char_indices().next_back().map_or(0, |(i, _)| i);
                    editor.update(cx, |state, cx| {
                        move_to_byte(state, start, window, cx);
                        state.replace_text_in_range(Some(utf16..utf16), text, window, cx);
                        move_to_byte(state, start + last, window, cx);
                    });
                }
                None
            }
            Command::Normal => {
                self.challenge.vim_mode = Mode::Normal;
                Some((row, col.saturating_sub(1)))
            }
            Command::Move(motion) => Some(target(row, col, motion, rope.lines_len(), |r| {
                let mut line = rope.slice_line(r).to_string();
                if line.ends_with('\r') {
                    line.pop();
                }
                line
            })),
            Command::Edit(Edit::DeleteChar | Edit::SubstituteChar) => {
                let substitute = cmd == Command::Edit(Edit::SubstituteChar);
                if substitute {
                    self.challenge.vim_mode = Mode::Insert;
                }
                if col < len {
                    // Use the editor's grapheme-aware Delete, but never a
                    // mouse selection or the newline at the end of the row.
                    let cursor = state.cursor();
                    if substitute {
                        let original = state.text().clone();
                        let focus = state.focus_handle(cx);
                        // Close preceding history coalescing before the change.
                        editor.update(cx, |state, cx| move_to_byte(state, cursor, window, cx));
                        focus.dispatch_action(&Delete, window, cx);
                        self.challenge.vim_change = Some(ChangeSession {
                            original,
                            after_delete: editor.read(cx).text().clone(),
                            cursor,
                        });
                    } else {
                        if state.selected_text().len() != 0 {
                            editor.update(cx, |state, cx| move_to_byte(state, cursor, window, cx));
                        }
                        window.dispatch_action(Box::new(Delete), cx);
                        let edited = editor.clone();
                        window.defer(cx, move |window, cx| {
                            let state = edited.read(cx);
                            let text = state.text();
                            let line = text.slice_line(row).to_string();
                            let len = line.trim_end_matches('\r').len();
                            if len > 0 && state.cursor() == text.line_start_offset(row) + len {
                                window.dispatch_action(Box::new(MoveLeft), cx);
                            }
                        });
                    }
                }
                None
            }
            Command::Edit(edit) => {
                let line_start = rope.line_start_offset(row);
                let range = line_edit_range(line, offset, edit);
                let insert = edit != Edit::DeleteTail;
                if insert {
                    self.challenge.vim_mode = Mode::Insert;
                }
                let utf16 = rope.offset_to_offset_utf16(line_start + range.start)
                    ..rope.offset_to_offset_utf16(line_start + range.end);
                let cursor = state.cursor();
                let original = (insert && !range.is_empty()).then(|| state.text().clone());
                editor.update(cx, |state, cx| {
                    if !utf16.is_empty() {
                        move_to_byte(state, cursor, window, cx);
                        state.replace_text_in_range(Some(utf16), "", window, cx);
                    }
                    move_to_byte(state, line_start + range.start, window, cx);
                });
                if let Some(original) = original {
                    self.challenge.vim_change = Some(ChangeSession {
                        original,
                        after_delete: editor.read(cx).text().clone(),
                        cursor,
                    });
                }
                if !insert && range.start > 0 {
                    window.dispatch_action(Box::new(MoveLeft), cx);
                }
                None
            }
            Command::Undo => {
                window.dispatch_action(Box::new(Undo), cx);
                None
            }
            Command::Redo => {
                window.dispatch_action(Box::new(Redo), cx);
                None
            }
            Command::Pass | Command::Ignore | Command::HoverDocs => {
                unreachable!()
            }
        };
        if let Some((r, c)) = next {
            editor.update(cx, |state, cx| {
                let rope = state.text();
                let line = rope.slice_line(r).to_string();
                let line = line.trim_end_matches('\r');
                let byte = line.char_indices().nth(c).map_or(line.len(), |(i, _)| i);
                move_to_byte(state, rope.line_start_offset(r) + byte, window, cx);
            });
        }
        cx.notify();
        // Consume mode changes before the editor can copy or dismiss the workspace.
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(key: &str, text: Option<&str>, shift: bool) -> Keystroke {
        Keystroke {
            key: key.to_owned(),
            key_char: text.map(str::to_owned),
            modifiers: gpui::Modifiers {
                shift,
                ..Default::default()
            },
        }
    }

    #[test]
    fn insert_exit_chords_are_scoped_to_insert_mode() {
        for binding in ["escape", "ctrl-[", "ctrl-c"] {
            let stroke = Keystroke::parse(binding).unwrap();
            assert_eq!(command(Mode::Insert, &stroke), Command::Normal, "{binding}");
            let normal = if binding == "ctrl-[" {
                Command::Ignore
            } else {
                Command::Pass
            };
            assert_eq!(command(Mode::Normal, &stroke), normal, "{binding}");
        }
        for binding in ["[", "c", "cmd-c", "ctrl-shift-c", "ctrl-alt-[", "ctrl-v"] {
            let stroke = Keystroke::parse(binding).unwrap();
            assert_eq!(command(Mode::Insert, &stroke), Command::Pass, "{binding}");
        }
    }

    #[test]
    fn bracket_chords_do_not_reach_editor_indentation_in_vim() {
        let left = Keystroke::parse("ctrl-[").unwrap();
        let right = Keystroke::parse("ctrl-]").unwrap();
        for mode in [
            Mode::Normal,
            Mode::Insert,
            Mode::OperatorPending(Operator::Change, 0),
            Mode::WordObjectPending(Operator::Yank, WordScope::Inner, 0),
        ] {
            assert_eq!(
                command(mode, &left),
                if mode == Mode::Insert {
                    Command::Normal
                } else {
                    Command::Ignore
                }
            );
            assert_eq!(command(mode, &right), Command::Ignore);
        }
    }

    #[test]
    fn all_twelve_word_object_sequences_parse() {
        for (op_key, op) in [
            ("c", Operator::Change),
            ("d", Operator::Delete),
            ("y", Operator::Yank),
        ] {
            assert_eq!(
                command(Mode::Normal, &key(op_key, None, false)),
                Command::BeginOperator(op)
            );
            let pending = Mode::OperatorPending(op, 7);
            for (scope_key, scope) in [("i", WordScope::Inner), ("a", WordScope::Around)] {
                assert_eq!(
                    command(pending, &key(scope_key, None, false)),
                    Command::BeginWordObject(op, scope)
                );
                let word = Mode::WordObjectPending(op, scope, 7);
                for (stroke, big) in [("w", false), ("shift-w", true)] {
                    assert_eq!(
                        command(word, &Keystroke::parse(stroke).unwrap()),
                        Command::ApplyWordObject(op, scope, big)
                    );
                }
                assert_eq!(
                    command(word, &key("w", Some("W"), false)),
                    Command::ApplyWordObject(op, scope, true)
                );
                assert_eq!(command(word, &key("escape", None, false)), Command::Ignore);
                assert_eq!(command(word, &key("x", None, false)), Command::Ignore);
            }
        }
    }

    #[test]
    fn word_ranges_distinguish_inner_around_and_punctuation() {
        let line = "  élan::item  next";
        let cursor = line.find("lan").unwrap();
        let selection =
            |offset, scope, big| word_object(line, offset, scope, big).map(|r| &line[r]);
        assert_eq!(selection(cursor, WordScope::Inner, false), Some("élan"));
        assert_eq!(
            selection(cursor, WordScope::Inner, true),
            Some("élan::item")
        );
        assert_eq!(
            selection(cursor, WordScope::Around, true),
            Some("élan::item  ")
        );
        assert_eq!(
            selection(line.find("::").unwrap(), WordScope::Inner, false),
            Some("::")
        );
        assert_eq!(
            selection(line.find("item").unwrap(), WordScope::Around, false),
            Some("item  ")
        );
        assert_eq!(
            selection(line.find("next").unwrap(), WordScope::Around, false),
            Some("  next")
        );
        assert_eq!(selection(0, WordScope::Around, false), Some("  élan"));
        assert_eq!(selection(0, WordScope::Inner, false), Some("  "));
        assert_eq!(
            word_object("  last", 4, WordScope::Around, false),
            Some(2..6)
        );
        assert_eq!(word_object("x  ", 1, WordScope::Around, false), None);
        assert_eq!(word_object("", 0, WordScope::Inner, false), Some(0..0));
    }

    #[test]
    fn around_whitespace_can_reach_the_next_word_but_inner_stays_local() {
        let line = "abc  ";
        let rope = Rope::from("abc  \r\n  🦀foo");
        let selected = |scope, big| {
            let range = word_object_in_buffer(&rope, 0, line, 4, scope, big).unwrap();
            rope.slice(range).to_string()
        };
        assert_eq!(selected(WordScope::Inner, false), "  ");
        assert_eq!(selected(WordScope::Around, false), "  \r\n  🦀");
        assert_eq!(selected(WordScope::Around, true), "  \r\n  🦀foo");
    }

    #[test]
    fn uppercase_k_only_requests_hover_in_vim_normal() {
        let upper = key("k", Some("K"), true);
        let lower = key("k", Some("k"), false);
        assert_eq!(command(Mode::Normal, &upper), Command::HoverDocs);
        assert_eq!(command(Mode::Insert, &upper), Command::Pass);
        assert_eq!(command(Mode::Normal, &lower), Command::Move(Motion::Up));
        assert_eq!(
            command(Mode::OperatorPending(Operator::Change, 0), &upper),
            Command::Ignore
        );
        assert_eq!(
            command(Mode::Normal, &Keystroke::parse("ctrl-shift-k").unwrap()),
            Command::Pass,
        );
    }

    #[test]
    fn colon_is_inert_in_normal_and_types_in_insert() {
        let colon = key(";", Some(":"), true);
        assert_eq!(command(Mode::Normal, &colon), Command::Ignore);
        assert_eq!(command(Mode::Insert, &colon), Command::Pass);
        assert_eq!(
            command(Mode::Insert, &key("escape", None, false)),
            Command::Normal
        );
    }

    #[test]
    fn dollar_is_the_printed_character_not_a_specific_keyboard_key() {
        assert_eq!(
            command(Mode::Normal, &key("4", Some("$"), true)),
            Command::Move(Motion::End)
        );
        assert_eq!(
            command(Mode::Normal, &key("4", Some("£"), true)),
            Command::Ignore
        );
    }

    #[test]
    fn motions_cross_lines_and_keep_unicode_character_columns() {
        let lines = ["foo", "", "  café_id = a"];
        let at = |row: usize| lines[row].to_owned();
        assert_eq!(target(0, 2, Motion::Right, lines.len(), at), (0, 2));
        assert_eq!(target(0, 2, Motion::NextWord, lines.len(), at), (1, 0));
        assert_eq!(target(2, 2, Motion::PrevWord, lines.len(), at), (1, 0));
        assert_eq!(target(2, 2, Motion::NextWord, lines.len(), at), (2, 10));
        assert_eq!(target(2, 7, Motion::Up, lines.len(), at), (1, 0));
        assert_eq!(target(0, 2, Motion::Up, lines.len(), at), (0, 2));
        assert_eq!(target(2, 7, Motion::Down, lines.len(), at), (2, 7));
    }

    #[test]
    fn normal_change_commands_match_case_and_only_cc_completes_prefix() {
        assert_eq!(
            command(Mode::Normal, &key("s", Some("S"), true)),
            Command::Edit(Edit::ChangeLine)
        );
        assert_eq!(
            command(Mode::Normal, &key("s", Some("s"), false)),
            Command::Edit(Edit::SubstituteChar)
        );
        assert_eq!(
            command(Mode::Normal, &key("c", Some("c"), false)),
            Command::BeginOperator(Operator::Change)
        );
        assert_eq!(
            command(
                Mode::OperatorPending(Operator::Change, 0),
                &key("c", Some("c"), false)
            ),
            Command::Edit(Edit::ChangeLine)
        );
        assert_eq!(
            command(
                Mode::OperatorPending(Operator::Change, 0),
                &key("escape", None, false)
            ),
            Command::Ignore
        );
        assert_eq!(
            command(
                Mode::OperatorPending(Operator::Change, 0),
                &key("w", Some("w"), false)
            ),
            Command::Ignore
        );
        assert_eq!(
            command(Mode::Normal, &key("c", Some("C"), true)),
            Command::Edit(Edit::ChangeTail)
        );
        assert_eq!(
            command(Mode::Normal, &key("d", Some("D"), true)),
            Command::Edit(Edit::DeleteTail)
        );
        assert_eq!(
            command(Mode::Normal, &key("i", Some("I"), true)),
            Command::InsertIndented
        );
        assert_eq!(
            command(Mode::Normal, &key("a", Some("A"), true)),
            Command::AppendLine
        );
    }

    #[test]
    fn line_change_preserves_indentation_and_does_not_cross_eol() {
        let text = " \técafé";
        assert_eq!(line_edit_range(text, 0, Edit::ChangeLine), 2..text.len());
        assert_eq!(line_edit_range(text, 4, Edit::ChangeTail), 4..text.len());
        assert_eq!(
            line_edit_range(text, text.len(), Edit::DeleteTail),
            text.len()..text.len()
        );
        assert_eq!(line_edit_range(" \t", 0, Edit::ChangeLine), 2..2);
    }

    #[test]
    fn consolidation_replacement_preserves_unicode_and_unchanged_document() {
        for (before, after) in [
            ("match α {\n    old\n}", "match α {\n    new\n}"),
            ("abc", "aXbc"),
            ("é", "𐐷é"),
            ("tail", "tail!"),
            ("one\ntwo", "one\n"),
        ] {
            let (range, replacement) = net_replacement(before, after);
            let mut value = before.to_owned();
            value.replace_range(range, replacement);
            assert_eq!(value, after);
        }
    }
}
