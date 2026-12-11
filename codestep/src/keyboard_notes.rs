use crate::CodeStepApp;
use codestep::syntax::{LineSpec, TokenNote};
use gpui::{Context, FontWeight, KeyDownEvent, ScrollHandle, Window, div, prelude::*, px};
use gpui_component::text::{MarkdownExtensions, TextView};
use gpui_component::{ActiveTheme as _, WindowExt as _, scroll::ScrollableElement as _};

struct FileNote {
    line: usize,
    title: String,
    body: String,
}

fn file_notes(lines: &[LineSpec], current_row: usize) -> Vec<FileNote> {
    let mut notes = Vec::new();
    let mut display_line = 0;
    for (row, line) in lines.iter().enumerate() {
        if line.is_removed() {
            continue;
        }
        display_line += 1;
        let mut previous_group = None;
        for span in &line.spans {
            let Some(TokenNote { title, body, .. }) = &span.note else {
                continue;
            };
            if span.note_group.is_some() && span.note_group == previous_group {
                continue;
            }
            previous_group = span.note_group;
            notes.push((
                row != current_row,
                FileNote {
                    line: display_line,
                    title: title.clone().unwrap_or_else(|| span.text.clone()),
                    body: body.clone(),
                },
            ));
        }
    }
    notes.sort_by_key(|(later, _)| *later);
    notes.into_iter().map(|(_, note)| note).collect()
}

impl CodeStepApp {
    pub(crate) fn open_keyboard_notes(&self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(session) = self.active_session() else {
            return;
        };
        if self.selector_open || window.has_active_dialog(cx) {
            return;
        }
        let notes = file_notes(&session.lines, session.cursor_line);
        let font = self.code_font_family;
        let scroll = ScrollHandle::new();
        let focus = cx.focus_handle();
        let startup_focus = focus.clone();
        window.open_dialog(cx, move |dialog, window, cx| {
            let accent = cx.theme().colors.primary;
            let width = (window.rem_size() * 42.).min(window.viewport_size().width - px(32.));
            let max_height = window.viewport_size().height * 0.55;
            dialog
                .title("Inline explanations")
                .width(width)
                .centered()
                .rounded_none()
                .font_family(font)
                .child(
                    div()
                        .id("keyboard-note-list")
                        .max_h(max_height)
                        .overflow_scroll()
                        .track_scroll(&scroll)
                        .vertical_scrollbar(&scroll)
                        .track_focus(&focus)
                        .tab_index(0)
                        .on_key_down({
                            let scroll = scroll.clone();
                            move |event: &KeyDownEvent, window, cx| {
                                let delta = match event.keystroke.key.as_str() {
                                    "up" => px(28.),
                                    "down" => px(-28.),
                                    "pageup" => max_height,
                                    "pagedown" => -max_height,
                                    _ => return,
                                };
                                let mut offset = scroll.offset();
                                offset.y = (offset.y + delta).clamp(-scroll.max_offset().y, px(0.));
                                scroll.set_offset(offset);
                                window.refresh();
                                cx.stop_propagation();
                            }
                        })
                        .flex()
                        .flex_col()
                        .gap_3()
                        .when(notes.is_empty(), |list| {
                            list.child("This file has no inline explanations.")
                        })
                        .children(notes.iter().enumerate().map(|(index, note)| {
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(accent)
                                        .child(format!("Line {} · {}", note.line, note.title)),
                                )
                                .child(
                                    TextView::markdown(("keyboard-note", index), note.body.clone())
                                        .markdown_extensions(
                                            MarkdownExtensions::default().raw_html(false),
                                        ),
                                )
                        })),
                )
        });
        window.defer(cx, move |window, cx| window.focus(&startup_focus, cx));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use codestep::syntax::{LineKind, TokenSpan};

    #[test]
    fn keyboard_notes_prioritize_the_cursor_line_and_skip_deleted_source() {
        let note = |title: &str, kind| LineSpec {
            kind,
            spans: vec![
                TokenSpan {
                    text: title.into(),
                    accent: None,
                    note: Some(TokenNote {
                        title: Some(title.into()),
                        body: "Explanation".into(),
                        accent: None
                    }),
                    note_group: Some(1),
                    auto_skip: false,
                };
                2
            ],
        };
        let notes = file_notes(
            &[
                note("First", LineKind::Context),
                note("Deleted", LineKind::Removed),
                note("Current", LineKind::Added),
            ],
            2,
        );
        assert_eq!(
            notes
                .iter()
                .map(|note| (note.line, note.title.as_str()))
                .collect::<Vec<_>>(),
            [(2, "Current"), (1, "First")]
        );
    }
}
