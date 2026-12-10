use crate::{CodeStepApp, chrome, storage::TypingStyle};
use gpui::{Context, Entity, Focusable as _, IntoElement, Keystroke, Window, div, prelude::*, rgb};
use gpui_component::{
    WindowExt,
    input::{Delete, EditorState, RopeExt, Undo},
    tooltip::Tooltip,
};
use std::borrow::Cow;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum Mode {
    #[default]
    Normal,
    Insert,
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
    Normal,
    Move(Motion),
    Delete,
    Undo,
}

fn command(mode: Mode, event: &Keystroke) -> Command {
    use Command::{Append, Delete, Ignore, Insert, Move, Normal, Pass, Undo};
    use Motion::{Down, End, Left, NextWord, PrevWord, Right, Start, Up};

    let mods = event.modifiers;
    if mods.control || mods.alt || mods.platform || mods.function {
        return Pass;
    }
    let key = event.key.as_str();
    if mode == Mode::Insert {
        return if key == "escape" { Normal } else { Pass };
    }
    if key == "$" || event.key_char.as_deref() == Some("$") {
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
        "x" | "delete" => Delete,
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

// Both editors share logical motions, with guided context rows filtered out.
fn target<'a>(
    row: usize,
    col: usize,
    motion: Motion,
    line_count: usize,
    line_at: impl Fn(usize) -> Option<Cow<'a, str>>,
) -> (usize, usize) {
    let Some(line) = line_at(row) else {
        return (row, col);
    };
    let end = line.chars().count().saturating_sub(1);
    match motion {
        Motion::Left => (row, col.saturating_sub(1).min(end)),
        Motion::Right => (row, col.saturating_add(1).min(end)),
        Motion::Start => (row, 0),
        Motion::End => (row, end),
        Motion::Up | Motion::Down => {
            let next = if motion == Motion::Up {
                (0..row).rev().find_map(|r| line_at(r).map(|s| (r, s)))
            } else {
                ((row + 1)..line_count).find_map(|r| line_at(r).map(|s| (r, s)))
            };
            next.map_or((row, col), |(r, s)| {
                (r, col.min(s.chars().count().saturating_sub(1)))
            })
        }
        Motion::NextWord | Motion::PrevWord => {
            let forward = motion == Motion::NextWord;
            if let Some(c) = word_column(&line, col, forward) {
                return (row, c);
            }
            let next = if forward {
                ((row + 1)..line_count).find_map(|r| {
                    let s = line_at(r)?;
                    s.chars().position(|ch| !ch.is_whitespace()).map(|c| (r, c))
                })
            } else {
                (0..row).rev().find_map(|r| {
                    let s = line_at(r)?;
                    word_column(&s, s.chars().count(), false).map(|c| (r, c))
                })
            };
            next.unwrap_or((row, if forward { end } else { 0 }))
        }
    }
}

impl CodeStepApp {
    pub(crate) fn reset_vim_mode(&mut self) {
        self.vim_mode = Mode::default();
    }

    pub(crate) fn vim_enabled(&self) -> bool {
        self.all_progress.typing_style() == TypingStyle::Vim
    }

    pub(crate) fn render_vim_indicator(&self, guided: bool) -> impl IntoElement {
        let help = if guided {
            "i/a insert · Esc normal · hjkl / w b / 0 $ move · x delete · no guided undo"
        } else {
            "i/a insert · Esc normal · hjkl / w b / 0 $ move · x delete · u undo"
        };
        div()
            .id("vim-mode")
            .text_xs()
            .flex_shrink_0()
            .whitespace_nowrap()
            .text_color(rgb(chrome::ACCENT))
            .child(match self.vim_mode {
                Mode::Normal => "Vim NORMAL",
                Mode::Insert => "Vim INSERT",
            })
            .tooltip(move |window, cx| Tooltip::new(help).build(window, cx))
    }

    pub(super) fn route_guided_vim(
        &mut self,
        key: &Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.vim_enabled()
            || self.preview_open
            || self.selector_open
            || self.viewing_file.is_some()
            || !self.focus_handle.is_focused(window)
            || window.has_active_dialog(cx)
        {
            return false;
        }
        let cmd = command(self.vim_mode, key);
        if cmd == Command::Pass {
            return false;
        }
        let Some(session) = self.active_session_mut() else {
            return false;
        };
        let row = session.cursor_line;
        let col = session.cursor_col;
        match cmd {
            Command::Insert => self.vim_mode = Mode::Insert,
            Command::Append => {
                session.move_cursor(row, col.saturating_add(1));
                self.vim_mode = Mode::Insert;
            }
            Command::Normal => {
                session.move_cursor(row, col.saturating_sub(1));
                self.vim_mode = Mode::Normal;
            }
            Command::Move(motion) => {
                let (r, c) = target(row, col, motion, session.lines.len(), |r| {
                    let spec = session.lines.get(r)?;
                    spec.is_editable()
                        .then(|| Cow::Borrowed(session.line_buffers[r].as_str()))
                });
                session.move_cursor(r, c);
            }
            Command::Delete => {
                session.handle_delete();
                if let Some(text) = session.line_buffers.get(row) {
                    session.move_cursor(row, col.min(text.chars().count().saturating_sub(1)));
                }
                self.sync_active_compiler_errors();
                self.persist_progress();
            }
            // Guided state has no transaction history; never undo lesson-owned text.
            Command::Undo | Command::Ignore => return true,
            Command::Pass => unreachable!(),
        }
        self.code_selection.clear();
        self.clear_note_hover();
        self.request_scroll_sync();
        cx.notify();
        true
    }

    pub(crate) fn route_free_vim(
        &mut self,
        key: &Keystroke,
        editor: Entity<EditorState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.vim_enabled()
            || self.selector_open
            || self.terminal_running
            || window.has_active_dialog(cx)
            || !editor.read(cx).focus_handle(cx).is_focused(window)
        {
            return false;
        }
        let cmd = command(self.vim_mode, key);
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
                self.vim_mode = Mode::Insert;
                None
            }
            Command::Append => {
                self.vim_mode = Mode::Insert;
                Some((row, col.saturating_add(1).min(len)))
            }
            Command::Normal => {
                self.vim_mode = Mode::Normal;
                Some((row, col.saturating_sub(1)))
            }
            Command::Move(motion) => Some(target(row, col, motion, rope.lines_len(), |r| {
                (r < rope.lines_len()).then(|| {
                    let mut s = rope.slice_line(r).to_string();
                    if s.ends_with('\r') {
                        s.pop();
                    }
                    Cow::Owned(s)
                })
            })),
            Command::Delete => {
                // GPUI Delete can join lines at EOL; Vim x must not.
                if col < len {
                    window.dispatch_action(Box::new(Delete), cx);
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
                let pos = rope.offset_to_position(rope.line_start_offset(r) + byte);
                state.set_cursor_position(pos, window, cx);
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
    fn motions_skip_guided_context_rows_and_keep_unicode_character_columns() {
        let lines = [Some("foo"), None, Some("  café_id = a")];
        let at = |row: usize| lines.get(row).copied().flatten().map(Cow::Borrowed);
        assert_eq!(target(0, 2, Motion::Right, lines.len(), at), (0, 2));
        assert_eq!(target(0, 2, Motion::NextWord, lines.len(), at), (2, 2));
        assert_eq!(target(2, 2, Motion::NextWord, lines.len(), at), (2, 10));
        assert_eq!(target(2, 7, Motion::Up, lines.len(), at), (0, 2));
    }
}
