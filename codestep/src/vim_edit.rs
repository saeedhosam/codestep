use crate::{CodeStepApp, storage::TypingStyle};
use gpui::{
    Context, Entity, EntityInputHandler, Focusable as _, IntoElement, Keystroke, Window, div,
    prelude::*, rgb,
};
use gpui_component::{
    WindowExt,
    input::{Delete, EditorState, MoveLeft, RopeExt, Undo},
    tooltip::Tooltip,
};
use std::ops::Range;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum Mode {
    #[default]
    Normal,
    Insert,
    ChangePending(usize),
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
    BeginChange,
    Move(Motion),
    Edit(Edit),
    Undo,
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
    use Command::{Append, BeginChange, Ignore, Insert, Move, Normal, Pass, Undo};
    use Motion::{Down, End, Left, NextWord, PrevWord, Right, Start, Up};

    let mods = event.modifiers;
    if mods.control || mods.alt || mods.platform || mods.function {
        return Pass;
    }
    let key = event.key.as_str();
    if mode == Mode::Insert {
        return if key == "escape" { Normal } else { Pass };
    }
    if matches!(mode, Mode::ChangePending(_)) {
        return if key == "c" && !mods.shift {
            Command::Edit(Edit::ChangeLine)
        } else if key == "escape" {
            Pass
        } else {
            Ignore
        };
    }
    let typed = event.key_char.as_deref().unwrap_or(key);
    match (key, typed, mods.shift) {
        ("s", _, true) | (_, "S", _) => return Command::Edit(Edit::ChangeLine),
        ("c", _, true) | (_, "C", _) => return Command::Edit(Edit::ChangeTail),
        ("d", _, true) | (_, "D", _) => return Command::Edit(Edit::DeleteTail),
        ("i", _, true) | (_, "I", _) => return Command::InsertIndented,
        ("a", _, true) | (_, "A", _) => return Command::AppendLine,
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
        "c" => BeginChange,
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

impl CodeStepApp {
    pub(crate) fn reset_vim_mode(&mut self) {
        self.challenge.vim_mode = Mode::default();
    }

    pub(crate) fn challenge_vim_enabled(&self) -> bool {
        self.challenge_is_open() && self.all_progress.typing_style() == TypingStyle::Vim
    }

    pub(crate) fn render_vim_indicator(&self) -> impl IntoElement {
        let app_colors = self.app_palette();
        let help = "i/a/I/A insert · Esc normal · hjkl / w b / 0 $ move · s/S/cc/C change · x/D delete · u undo";
        div()
            .id("vim-mode")
            .text_xs()
            .flex_shrink_0()
            .whitespace_nowrap()
            .text_color(rgb(app_colors.accent))
            .child(match self.challenge.vim_mode {
                Mode::Normal | Mode::ChangePending(_) => "Vim NORMAL",
                Mode::Insert => "Vim INSERT",
            })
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
            || self.terminal_running
            || window.has_active_dialog(cx)
            || !editor.read(cx).focus_handle(cx).is_focused(window)
        {
            return false;
        }
        let mode = self.challenge.vim_mode;
        if let Mode::ChangePending(offset) = mode {
            self.challenge.vim_mode = Mode::Normal;
            if editor.read(cx).cursor() != offset {
                return command(Mode::Normal, key) != Command::Pass;
            }
        }
        let cmd = command(mode, key);
        match cmd {
            Command::Pass => return false,
            Command::Ignore => return true,
            _ => {}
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
            Command::BeginChange => {
                self.challenge.vim_mode = Mode::ChangePending(state.cursor());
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
                    if state.selected_text().len() != 0 {
                        let cursor = state.cursor();
                        editor.update(cx, |state, cx| move_to_byte(state, cursor, window, cx));
                    }
                    window.dispatch_action(Box::new(Delete), cx);
                    if !substitute {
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
                editor.update(cx, |state, cx| {
                    if !utf16.is_empty() {
                        state.replace_text_in_range(Some(utf16), "", window, cx);
                    }
                    move_to_byte(state, line_start + range.start, window, cx);
                });
                if !insert && range.start > 0 {
                    window.dispatch_action(Box::new(MoveLeft), cx);
                }
                None
            }
            Command::Undo => {
                window.dispatch_action(Box::new(Undo), cx);
                None
            }
            Command::Pass | Command::Ignore => unreachable!(),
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
        // GPUI still dismisses its own menus/selections on Escape.
        cmd != Command::Normal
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
            Command::BeginChange
        );
        assert_eq!(
            command(Mode::ChangePending(0), &key("c", Some("c"), false)),
            Command::Edit(Edit::ChangeLine)
        );
        assert_eq!(
            command(Mode::ChangePending(0), &key("escape", None, false)),
            Command::Pass
        );
        assert_eq!(
            command(Mode::ChangePending(0), &key("w", Some("w"), false)),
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
}
