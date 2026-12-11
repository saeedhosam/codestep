use crate::{CodeStepApp, storage::TypingStyle};
use gpui::{
    Context, Entity, Focusable as _, IntoElement, Keystroke, Window, canvas, div, fill, font,
    prelude::*, px, rgb,
};
use gpui_component::{
    WindowExt,
    input::{Delete, EditorState, RopeExt, Undo},
    tooltip::Tooltip,
};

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
    let key = event.key.as_str();
    if mode == Mode::Insert {
        let exit = !mods.alt
            && !mods.platform
            && !mods.function
            && ((!mods.control && key == "escape")
                || (mods.control && !mods.shift && matches!(key, "[" | "c")));
        return if exit { Normal } else { Pass };
    }
    if mods.control || mods.alt || mods.platform || mods.function {
        return Pass;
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
                    s.chars().position(|ch| !ch.is_whitespace()).map(|c| (r, c))
                })
            } else {
                (0..row).rev().find_map(|r| {
                    let s = line_at(r);
                    word_column(&s, s.chars().count(), false).map(|c| (r, c))
                })
            };
            next.unwrap_or((row, if forward { end } else { 0 }))
        }
    }
}

impl CodeStepApp {
    pub(crate) fn reset_vim_mode(&mut self) {
        self.challenge.vim_mode = Mode::default();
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
        let help =
            "i/a insert · Esc / Ctrl+[ / Ctrl+C normal · hjkl / w b / 0 $ move · x delete · u undo";
        div()
            .id("vim-mode")
            .text_xs()
            .flex_shrink_0()
            .whitespace_nowrap()
            .text_color(rgb(app_colors.accent))
            .child(match self.challenge.vim_mode {
                Mode::Normal => "Vim NORMAL",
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
            || (self.terminal_running && self.challenge.vim_mode != Mode::Insert)
            || window.has_active_dialog(cx)
            || !editor.read(cx).focus_handle(cx).is_focused(window)
        {
            return false;
        }
        let cmd = command(self.challenge.vim_mode, key);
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
            assert_eq!(command(Mode::Normal, &stroke), Command::Pass, "{binding}");
        }
        for binding in ["[", "c", "cmd-c", "ctrl-shift-c", "ctrl-alt-[", "ctrl-v"] {
            let stroke = Keystroke::parse(binding).unwrap();
            assert_eq!(command(Mode::Insert, &stroke), Command::Pass, "{binding}");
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
        assert_eq!(target(0, 2, Motion::NextWord, lines.len(), at), (2, 2));
        assert_eq!(target(2, 2, Motion::NextWord, lines.len(), at), (2, 10));
        assert_eq!(target(2, 7, Motion::Up, lines.len(), at), (1, 0));
        assert_eq!(target(0, 2, Motion::Up, lines.len(), at), (0, 2));
        assert_eq!(target(2, 7, Motion::Down, lines.len(), at), (2, 7));
    }
}
