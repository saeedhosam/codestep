use crate::{LessonTab, Selection, StudioApp};
use codestep::diff::{
    DiffLine, FileDiffStatus, diff_file_lines, diff_file_statuses, parse_lesson_file_with_diff,
};
use codestep::syntax::{LineKind, TokenNote, TokenSpan, palette};
use codestep::typing::TypingSession;
use gpui::{
    Context, FontWeight, IntoElement, KeyDownEvent, MouseButton, SharedString, Window, deferred,
    div, prelude::*, px, rgb, rgba,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::clipboard::Clipboard;
use gpui_component::input::Editor;
use gpui_component::scroll::ScrollableElement as _;
use gpui_component::tag::Tag;
use gpui_component::{IconName, Sizable as _};
use std::collections::BTreeMap;

const PREVIEW_LINE_HEIGHT_PX: f32 = 24.0;
const SCROLLOFF_LINES: f32 = 5.0;

fn note_rgba(accent: u32, alpha: u32) -> u32 {
    ((accent & 0x00ff_ffff) << 8) | (alpha & 0xff)
}

fn render_note_dot(accent: u32, active: bool) -> impl IntoElement {
    div()
        .w(px(7.0))
        .h(px(7.0))
        .rounded_full()
        .bg(rgba(note_rgba(accent, if active { 0x55 } else { 0x33 })))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .child(div().w(px(4.0)).h(px(4.0)).rounded_full().bg(rgb(accent)))
}

fn render_anchored_note_card(
    id: SharedString,
    note: &TokenNote,
    is_pinned: bool,
    open_below: bool,
    cx: &mut Context<StudioApp>,
) -> impl IntoElement {
    let accent = note.accent.unwrap_or(palette::ACCENT_CYAN);
    let title = note
        .title
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let paragraphs: Vec<String> = note.body.split('\n').map(str::to_string).collect();
    let has_header = title.is_some() || is_pinned;
    let close_id: SharedString = format!("{id}-close").into();
    let priority = if is_pinned { 5 } else { 3 };

    div()
        .absolute()
        .left_0()
        .when(open_below, |el| el.top_full().mt_1p5())
        .when(!open_below, |el| el.bottom_full().mb_1p5())
        .child(
            deferred(
                div()
                    .id(id)
                    .occlude()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .w(px(300.0))
                    .p_2p5()
                    .rounded_lg()
                    .bg(rgb(0x111622))
                    .border_1()
                    .border_color(rgba(note_rgba(accent, 0x55)))
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .when(has_header, |card| {
                        card.child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap_1p5()
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap_1p5()
                                        .min_w_0()
                                        .child(render_note_dot(accent, true))
                                        .when_some(title, |row, t| {
                                            row.child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(rgb(palette::TEXT_TYPED))
                                                    .truncate()
                                                    .child(t),
                                            )
                                        }),
                                )
                                .when(is_pinned, |row| {
                                    row.child(
                                        div()
                                            .id(close_id)
                                            .px_1()
                                            .rounded_sm()
                                            .cursor_pointer()
                                            .flex_shrink_0()
                                            .text_xs()
                                            .text_color(rgb(palette::TEXT_DIM))
                                            .hover(|s| {
                                                s.bg(rgba(0xffffff12))
                                                    .text_color(rgb(palette::TEXT_TYPED))
                                            })
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(|this, _, _, cx| {
                                                    cx.stop_propagation();
                                                    this.preview_pinned_note = None;
                                                    cx.notify();
                                                }),
                                            )
                                            .child("×"),
                                    )
                                }),
                        )
                    })
                    .children(paragraphs.into_iter().map(|para| {
                        div()
                            .text_xs()
                            .text_color(rgb(palette::TEXT_MUTED))
                            .whitespace_normal()
                            .child(para)
                    })),
            )
            .with_priority(priority),
        )
}

fn render_preview_span_content(
    span: &TokenSpan,
    line_kind: LineKind,
    span_start: usize,
    is_cursor_line: bool,
    cursor_col: usize,
    typed_chars: &[char],
) -> gpui::AnyElement {
    if line_kind != LineKind::Added {
        let color = if line_kind == LineKind::Removed {
            palette::TEXT_ERROR
        } else {
            span.accent.unwrap_or(palette::TEXT_MUTED)
        };
        return div()
            .flex()
            .flex_row()
            .when(line_kind == LineKind::Removed, |el| el.line_through())
            .text_color(rgb(color))
            .child(span.text.clone())
            .into_any_element();
    }

    let span_chars: Vec<char> = span.text.chars().collect();
    let mut char_els: Vec<gpui::AnyElement> = Vec::with_capacity(span_chars.len());
    for (i, &expected_ch) in span_chars.iter().enumerate() {
        let abs_col = span_start + i;
        let is_caret = is_cursor_line && abs_col == cursor_col;
        let typed_opt = typed_chars.get(abs_col).copied();
        let (ch_str, fg, bg) = match typed_opt {
            Some(actual) if actual == expected_ch => (
                actual.to_string(),
                span.accent.unwrap_or(palette::TEXT_TYPED),
                if is_caret {
                    rgba(0x22d3ee44)
                } else {
                    rgba(0x00000000)
                },
            ),
            Some(actual) => (
                if actual == ' ' {
                    "·".to_string()
                } else {
                    actual.to_string()
                },
                palette::TEXT_ERROR,
                rgba(0xf43f5e33),
            ),
            None => (
                expected_ch.to_string(),
                palette::TEXT_GHOST,
                if is_caret {
                    rgba(0x22d3ee55)
                } else if span.auto_skip {
                    rgba(0xfbbf2418)
                } else {
                    rgba(0x00000000)
                },
            ),
        };
        char_els.push(
            div()
                .bg(bg)
                .border_b_2()
                .border_color(if is_caret {
                    rgb(palette::ACCENT_CYAN)
                } else {
                    rgba(0x00000000)
                })
                .text_color(rgb(fg))
                .child(ch_str)
                .into_any_element(),
        );
    }

    div()
        .flex()
        .flex_row()
        .children(char_els)
        .into_any_element()
}

impl StudioApp {
    fn cached_diff_lines(
        &self,
        course_idx: usize,
        chapter_idx: usize,
        lesson_idx: usize,
        target_path: &str,
    ) -> Vec<DiffLine> {
        let key = (
            self.selection,
            Some(target_path.to_string()),
            self.edit_revision,
        );
        if let Some((cached_key, cached)) = self.diff_cache.borrow().as_ref()
            && *cached_key == key
        {
            return cached.clone();
        }
        let Some(course) = self.courses.get(course_idx) else {
            return Vec::new();
        };
        let Some(lesson) = course
            .bundle
            .chapters
            .get(chapter_idx)
            .and_then(|c| c.lessons.get(lesson_idx))
        else {
            return Vec::new();
        };
        let curr_files = lesson.resolved_files();
        let prev_files = course.bundle.previous_lesson_files(chapter_idx, lesson_idx);
        let prev_src = if lesson.blank_slate {
            None
        } else {
            prev_files.get(target_path).map(String::as_str)
        };
        let curr_src = curr_files
            .get(target_path)
            .map(String::as_str)
            .unwrap_or("");
        let lines = diff_file_lines(prev_src, curr_src);
        *self.diff_cache.borrow_mut() = Some((key, lines.clone()));
        lines
    }

    pub(crate) fn render_diff_tab(
        &self,
        course_idx: usize,
        chapter_idx: usize,
        lesson_idx: usize,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let Some(course) = self.courses.get(course_idx) else {
            return div().into_any_element();
        };
        let Some(lesson) = course
            .bundle
            .chapters
            .get(chapter_idx)
            .and_then(|c| c.lessons.get(lesson_idx))
        else {
            return div().into_any_element();
        };

        let curr_files = lesson.resolved_files();
        let prev_files = course.bundle.previous_lesson_files(chapter_idx, lesson_idx);
        let statuses = diff_file_statuses(&prev_files, &curr_files, lesson.blank_slate);

        let target_path = self
            .diff_selected_file
            .clone()
            .filter(|p| statuses.contains_key(p))
            .or_else(|| {
                self.active_edit_file
                    .clone()
                    .filter(|p| statuses.contains_key(p))
            })
            .unwrap_or_else(|| lesson.active_file.clone());
        let is_deleted = statuses.get(&target_path) == Some(&FileDiffStatus::Deleted);

        let diff_lines = self.cached_diff_lines(course_idx, chapter_idx, lesson_idx, &target_path);
        let added_count = diff_lines
            .iter()
            .filter(|l| l.kind == LineKind::Added)
            .count();
        let removed_count = diff_lines
            .iter()
            .filter(|l| l.kind == LineKind::Removed)
            .count();

        let file_pills: Vec<gpui::AnyElement> = statuses
            .iter()
            .map(|(path, status)| {
                let selected = *path == target_path;
                let (badge, color) = match status {
                    FileDiffStatus::Added => ("A", palette::ACCENT_EMERALD),
                    FileDiffStatus::Modified => ("M", palette::ACCENT_AMBER),
                    FileDiffStatus::Deleted => ("D", palette::TEXT_ERROR),
                    FileDiffStatus::Unchanged => ("·", palette::TEXT_DIM),
                };
                let pill_id: SharedString = format!("st-diff-pill-{path}").into();
                let click_path = path.clone();
                let is_del = *status == FileDiffStatus::Deleted;
                div()
                    .id(pill_id)
                    .px_2()
                    .py_0p5()
                    .rounded_md()
                    .cursor_pointer()
                    .bg(if selected {
                        rgba(palette::ACCENT_CYAN_HOVER)
                    } else {
                        rgb(0x111622)
                    })
                    .border_1()
                    .border_color(rgb(if selected {
                        palette::ACCENT_CYAN
                    } else {
                        palette::BORDER_SUBTLE
                    }))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if is_del {
                            this.open_deleted_file_diff(&click_path, window, cx);
                        } else {
                            this.switch_edit_file(&click_path, window, cx);
                        }
                    }))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .font_family("JetBrainsMono Nerd Font")
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(color))
                            .whitespace_nowrap()
                            .flex_shrink_0()
                            .child(badge),
                    )
                    .child(
                        div()
                            .font_family("JetBrainsMono Nerd Font")
                            .text_xs()
                            .when(is_del, |el| el.line_through())
                            .text_color(rgb(if selected {
                                palette::TEXT_TYPED
                            } else {
                                palette::TEXT_MUTED
                            }))
                            .child(path.clone()),
                    )
                    .into_any_element()
            })
            .collect();

        let jump_path = target_path.clone();
        let diff_rows: Vec<gpui::AnyElement> = diff_lines
            .iter()
            .enumerate()
            .map(|(idx, line)| {
                let (prefix, bg, gutter_color, text_color) = match line.kind {
                    LineKind::Added => (
                        "+",
                        rgba(0x10b98118),
                        palette::ACCENT_EMERALD,
                        palette::TEXT_TYPED,
                    ),
                    LineKind::Removed => (
                        "-",
                        rgba(0xf43f5e18),
                        palette::TEXT_ERROR,
                        palette::TEXT_ERROR,
                    ),
                    LineKind::Context => (
                        " ",
                        rgba(0x00000000),
                        palette::TEXT_GHOST,
                        palette::TEXT_DIM,
                    ),
                };
                let old_str = line
                    .old_line
                    .map(|n| format!("{n:>3}"))
                    .unwrap_or_else(|| "   ".to_string());
                let new_str = line
                    .new_line
                    .map(|n| format!("{n:>3}"))
                    .unwrap_or_else(|| "   ".to_string());
                let row_id: SharedString = format!("st-diff-row-{idx}").into();
                let new_line_opt = line.new_line;
                let path_for_jump = jump_path.clone();

                div()
                    .id(row_id)
                    .min_h(px(20.0))
                    .px_2()
                    .bg(bg)
                    .when(new_line_opt.is_some() && !is_deleted, |row| {
                        row.cursor_pointer()
                            .hover(|s| s.bg(rgba(0x22d3ee1c)))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                if let Some(ln) = new_line_opt {
                                    this.jump_to_edit_line(&path_for_jump, ln, window, cx);
                                }
                            }))
                    })
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .font_family("JetBrainsMono Nerd Font")
                    .text_xs()
                    .child(
                        div()
                            .w(px(28.0))
                            .flex_shrink_0()
                            .text_color(rgb(palette::TEXT_GHOST))
                            .child(old_str),
                    )
                    .child(
                        div()
                            .w(px(28.0))
                            .flex_shrink_0()
                            .text_color(rgb(palette::TEXT_GHOST))
                            .child(new_str),
                    )
                    .child(
                        div()
                            .w(px(12.0))
                            .flex_shrink_0()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(gutter_color))
                            .child(prefix),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .whitespace_nowrap()
                            .when(line.kind == LineKind::Removed, |el| el.line_through())
                            .text_color(rgb(text_color))
                            .child(line.text.clone()),
                    )
                    .into_any_element()
            })
            .collect();

        let edit_btn_path = target_path.clone();

        let diff_surface = div()
            .id("st-diff-scroll")
            .flex_1()
            .min_h_0()
            .min_w_0()
            .py_2()
            .rounded_lg()
            .bg(rgb(0x090c12))
            .border_1()
            .border_color(rgb(palette::BORDER_SUBTLE))
            .overflow_scrollbar()
            .flex()
            .flex_col()
            .when(diff_rows.is_empty(), |col| {
                col.child(
                    div()
                        .p_4()
                        .text_xs()
                        .text_color(rgb(palette::TEXT_DIM))
                        .child("No lines to diff for this file."),
                )
            })
            .children(diff_rows);

        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex_shrink_0()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap_1p5()
                            .children(file_pills),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_1p5()
                            .flex_shrink_0()
                            .child(
                                div()
                                    .font_family("JetBrainsMono Nerd Font")
                                    .text_xs()
                                    .text_color(rgb(palette::ACCENT_EMERALD))
                                    .child(format!("+{added_count}")),
                            )
                            .child(
                                div()
                                    .font_family("JetBrainsMono Nerd Font")
                                    .text_xs()
                                    .text_color(rgb(palette::TEXT_ERROR))
                                    .child(format!("-{removed_count}")),
                            )
                            .when(!is_deleted, |row| {
                                row.child(
                                    Button::new("st-diff-sbs-btn")
                                        .xsmall()
                                        .label(if self.diff_side_by_side_edit {
                                            "Hide Editor"
                                        } else {
                                            "Side-by-Side Edit"
                                        })
                                        .when(self.diff_side_by_side_edit, |b| b.primary())
                                        .when(!self.diff_side_by_side_edit, |b| b.secondary())
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.diff_side_by_side_edit =
                                                !this.diff_side_by_side_edit;
                                            cx.notify();
                                        })),
                                )
                                .child(
                                    Button::new("st-diff-edit-btn")
                                        .primary()
                                        .xsmall()
                                        .label("Edit File")
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.switch_edit_file(&edit_btn_path, window, cx);
                                            this.set_lesson_tab(LessonTab::Edit, window, cx);
                                        })),
                                )
                            }),
                    ),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .text_xs()
                    .text_color(rgb(palette::TEXT_DIM))
                    .child("Click any added or context line to jump straight to that line in Edit mode."),
            )
            .child(if self.diff_side_by_side_edit && !is_deleted {
                div()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .flex()
                    .flex_row()
                    .gap_2()
                    .child(diff_surface)
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .min_w_0()
                            .child(Editor::new(&self.l_source).h_full()),
                    )
                    .into_any_element()
            } else {
                diff_surface.into_any_element()
            })
            .into_any_element()
    }

    /// Ensures `self.preview_sessions` are built for the currently selected lesson & revision
    /// without ever mutating `LessonData.files` or `dirty_courses`.
    pub(crate) fn ensure_preview_sessions(&mut self) {
        let Some(Selection::Lesson {
            course_idx,
            chapter_idx,
            lesson_idx,
        }) = self.selection
        else {
            self.preview_sessions.clear();
            self.preview_active_file = None;
            self.preview_session_key = None;
            return;
        };

        let key = (self.selection, self.edit_revision);
        if self.preview_session_key != Some(key) {
            let Some(course) = self.courses.get(course_idx) else {
                return;
            };
            let Some(lesson) = course
                .bundle
                .chapters
                .get(chapter_idx)
                .and_then(|c| c.lessons.get(lesson_idx))
            else {
                return;
            };
            let curr_files = lesson.resolved_files();
            let prev_files = course.bundle.previous_lesson_files(chapter_idx, lesson_idx);

            let mut sessions = BTreeMap::new();
            for (path, curr_src) in &curr_files {
                let prev_src = if lesson.blank_slate {
                    None
                } else {
                    prev_files.get(path).map(String::as_str)
                };
                let parsed = parse_lesson_file_with_diff(prev_src, curr_src);
                sessions.insert(path.clone(), TypingSession::new(parsed));
            }

            let default_file = if sessions.contains_key(&lesson.active_file) {
                lesson.active_file.clone()
            } else {
                sessions.keys().next().cloned().unwrap_or_default()
            };

            self.preview_sessions = sessions;
            if self
                .preview_active_file
                .as_ref()
                .is_none_or(|p| !self.preview_sessions.contains_key(p))
            {
                self.preview_active_file = Some(default_file);
            }
            self.preview_session_key = Some(key);
            self.preview_hovered_note = None;
            self.preview_pinned_note = None;
            self.pending_preview_scroll_sync = true;
        }

        // Sync compiler error lines from Test Compile into preview sessions.
        for (path, session) in &mut self.preview_sessions {
            if let Some(err_lines) = self.compile_error_map.get(path) {
                session.set_compiler_error_lines_1based(err_lines);
            } else {
                session.compiler_error_lines.clear();
            }
        }
    }

    pub(crate) fn sync_preview_scrolloff(&self) -> bool {
        let Some(active_file) = self.preview_active_file.as_deref() else {
            return false;
        };
        let Some(session) = self.preview_sessions.get(active_file) else {
            return false;
        };

        let viewport_h = f32::from(self.preview_scroll_handle.bounds().size.height);
        if viewport_h <= 1.0 {
            return false;
        }
        let cursor_y = session.cursor_line as f32 * PREVIEW_LINE_HEIGHT_PX;
        let scrolloff_px = SCROLLOFF_LINES * PREVIEW_LINE_HEIGHT_PX;
        let cur_offset = self.preview_scroll_handle.offset();
        let scroll_top = (-f32::from(cur_offset.y)).max(0.0);
        let max_scroll = f32::from(self.preview_scroll_handle.max_offset().y).max(0.0);

        let mut next_top = scroll_top;
        if cursor_y < scroll_top + scrolloff_px {
            next_top = (cursor_y - scrolloff_px).max(0.0);
        } else if cursor_y + PREVIEW_LINE_HEIGHT_PX + scrolloff_px > scroll_top + viewport_h {
            next_top =
                (cursor_y + PREVIEW_LINE_HEIGHT_PX + scrolloff_px - viewport_h).min(max_scroll);
        }

        if (next_top - scroll_top).abs() > 0.5 {
            self.preview_scroll_handle
                .set_offset(gpui::point(cur_offset.x, px(-next_top)));
            true
        } else {
            false
        }
    }

    fn handle_preview_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mods = &event.keystroke.modifiers;
        let key = event.keystroke.key.as_str();

        // Let global Studio shortcuts (Ctrl/Cmd + 1/2/3/S/B/Shift+E) bubble up.
        if (mods.control || mods.platform) && !mods.alt {
            if key == "w"
                && let Some(active) = self.preview_active_file.clone()
                && let Some(session) = self.preview_sessions.get_mut(&active)
            {
                session.handle_ctrl_w();
                self.pending_preview_scroll_sync = true;
                cx.stop_propagation();
                cx.notify();
            }
            return;
        }

        if key == "escape" {
            self.preview_pinned_note = None;
            cx.stop_propagation();
            cx.notify();
            return;
        }

        let Some(active) = self.preview_active_file.clone() else {
            return;
        };
        let Some(session) = self.preview_sessions.get_mut(&active) else {
            return;
        };

        let handled = match key {
            "space" => {
                session.handle_char(' ');
                true
            }
            "backspace" => {
                session.handle_backspace();
                true
            }
            "delete" => {
                session.handle_delete();
                true
            }
            "tab" => {
                session.handle_tab();
                true
            }
            "enter" => {
                session.handle_enter();
                true
            }
            "up" => {
                session.move_up();
                true
            }
            "down" => {
                session.move_down();
                true
            }
            "left" => {
                session.move_left();
                true
            }
            "right" => {
                session.move_right();
                true
            }
            "home" => {
                session.move_home();
                true
            }
            "end" => {
                session.move_end();
                true
            }
            _ => {
                if let Some(kc) = event.keystroke.key_char.as_deref()
                    && !mods.alt
                {
                    let mut typed_any = false;
                    for ch in kc.chars() {
                        if !ch.is_control() {
                            session.handle_char(ch);
                            typed_any = true;
                        }
                    }
                    typed_any
                } else {
                    false
                }
            }
        };

        if handled {
            self.preview_pinned_note = None;
            self.pending_preview_scroll_sync = true;
            window.focus(&self.preview_focus_handle, cx);
            cx.stop_propagation();
            cx.notify();
        }
    }

    pub(crate) fn render_learner_preview_tab(
        &self,
        course_idx: usize,
        chapter_idx: usize,
        lesson_idx: usize,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let Some(course) = self.courses.get(course_idx) else {
            return div().into_any_element();
        };
        let Some(lesson) = course
            .bundle
            .chapters
            .get(chapter_idx)
            .and_then(|c| c.lessons.get(lesson_idx))
        else {
            return div().into_any_element();
        };

        let curr_files = lesson.resolved_files();
        let prev_files = course.bundle.previous_lesson_files(chapter_idx, lesson_idx);
        let statuses = diff_file_statuses(&prev_files, &curr_files, lesson.blank_slate);

        let active_path = self
            .preview_active_file
            .clone()
            .filter(|p| self.preview_sessions.contains_key(p))
            .unwrap_or_else(|| lesson.active_file.clone());

        let Some(session) = self.preview_sessions.get(&active_path) else {
            return div()
                .flex_1()
                .p_4()
                .text_xs()
                .text_color(rgb(palette::TEXT_DIM))
                .child("Initializing Learner Preview...")
                .into_any_element();
        };

        let stats = session.stats();
        let pct = (stats.matched_chars * 100)
            .checked_div(stats.target_chars)
            .map_or(100, |v| v.min(100));

        let file_pills: Vec<gpui::AnyElement> = self
            .preview_sessions
            .iter()
            .map(|(path, sess)| {
                let is_cur = *path == active_path;
                let st = statuses
                    .get(path)
                    .copied()
                    .unwrap_or(FileDiffStatus::Unchanged);
                let is_changed = matches!(st, FileDiffStatus::Added | FileDiffStatus::Modified);
                let has_err = self.compile_error_map.contains_key(path);
                let done = sess.has_editable_lines() && sess.stats().is_complete;
                let pill_id: SharedString = format!("st-pv-file-{path}").into();
                let click_path = path.clone();

                div()
                    .id(pill_id)
                    .px_2()
                    .py_0p5()
                    .rounded_md()
                    .cursor_pointer()
                    .bg(if is_cur {
                        rgba(palette::ACCENT_CYAN_HOVER)
                    } else {
                        rgb(0x111622)
                    })
                    .border_1()
                    .border_color(rgb(if has_err {
                        palette::TEXT_ERROR
                    } else if is_cur {
                        palette::ACCENT_CYAN
                    } else {
                        palette::BORDER_SUBTLE
                    }))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.preview_active_file = Some(click_path.clone());
                        this.preview_hovered_note = None;
                        this.preview_pinned_note = None;
                        this.pending_preview_scroll_sync = true;
                        window.focus(&this.preview_focus_handle, cx);
                        cx.notify();
                    }))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_1()
                    .when(is_changed, |row| {
                        let (b, col) = if st == FileDiffStatus::Added {
                            ("A", palette::ACCENT_EMERALD)
                        } else {
                            ("M", palette::ACCENT_AMBER)
                        };
                        row.child(
                            div()
                                .font_family("JetBrainsMono Nerd Font")
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(col))
                                .child(b),
                        )
                    })
                    .child(
                        div()
                            .font_family("JetBrainsMono Nerd Font")
                            .text_xs()
                            .text_color(rgb(if is_cur {
                                palette::TEXT_TYPED
                            } else {
                                palette::TEXT_MUTED
                            }))
                            .child(path.clone()),
                    )
                    .when(done, |row| {
                        row.child(
                            div()
                                .text_xs()
                                .text_color(rgb(palette::ACCENT_EMERALD))
                                .child("✓"),
                        )
                    })
                    .into_any_element()
            })
            .collect();

        let active_skip = session
            .lines
            .get(session.cursor_line)
            .and_then(|_| session.active_skip_run());

        let code_rows: Vec<gpui::AnyElement> = session
            .lines
            .iter()
            .enumerate()
            .map(|(line_idx, line)| {
                let is_cursor_line = line_idx == session.cursor_line && line.is_editable();
                let has_compiler_err = session.compiler_error_lines.contains(&line_idx);
                let has_typing_err = session.line_has_typing_error(line_idx);
                let compiled_ln = session.compiled_line_number(line_idx);

                let gutter_txt = match line.kind {
                    LineKind::Removed => " -".to_string(),
                    LineKind::Context => compiled_ln
                        .map(|n| format!("{n:>2}"))
                        .unwrap_or_else(|| "··".to_string()),
                    LineKind::Added => compiled_ln
                        .map(|n| format!("{n:>2}"))
                        .unwrap_or_else(|| format!("{:>2}", line_idx + 1)),
                };

                let typed_chars: Vec<char> = session
                    .line_buffers
                    .get(line_idx)
                    .map(|s| s.chars().collect())
                    .unwrap_or_default();

                let mut col_offset = 0usize;
                let mut span_els: Vec<gpui::AnyElement> = Vec::new();
                let make_skip_pill = |cx: &mut Context<Self>| {
                    div()
                        .id("st-pv-skip-pill")
                        .ml_1()
                        .px_1p5()
                        .rounded_sm()
                        .bg(rgba(0xfbbf2428))
                        .border_1()
                        .border_color(rgb(palette::ACCENT_AMBER))
                        .text_size(px(10.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette::ACCENT_AMBER))
                        .cursor_pointer()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, window, cx| {
                                cx.stop_propagation();
                                if let Some(active) = this.preview_active_file.clone()
                                    && let Some(sess) = this.preview_sessions.get_mut(&active)
                                {
                                    sess.handle_tab();
                                    this.pending_preview_scroll_sync = true;
                                }
                                window.focus(&this.preview_focus_handle, cx);
                                cx.notify();
                            }),
                        )
                        .child("⇥ Tab")
                        .into_any_element()
                };

                let mut span_idx = 0usize;
                while span_idx < line.spans.len() {
                    let span = &line.spans[span_idx];
                    if line.kind != LineKind::Removed
                        && let (Some(note), Some(group_id)) = (&span.note, span.note_group)
                    {
                        let group_start = span_idx;
                        let mut group_end = span_idx;
                        while group_end + 1 < line.spans.len()
                            && line.spans[group_end + 1].note_group == Some(group_id)
                        {
                            group_end += 1;
                        }

                        let mut group_children: Vec<gpui::AnyElement> = Vec::new();
                        let mut trailing_skip_pill: Option<gpui::AnyElement> = None;

                        for idx in group_start..=group_end {
                            let s = &line.spans[idx];
                            let s_len = s.text.chars().count();
                            let s_start = col_offset;
                            col_offset += s_len;
                            group_children.push(render_preview_span_content(
                                s,
                                line.kind,
                                s_start,
                                is_cursor_line,
                                session.cursor_col,
                                &typed_chars,
                            ));
                            if is_cursor_line
                                && let Some((_, _, end_span_idx, _)) = &active_skip
                                && *end_span_idx == idx
                            {
                                if idx == group_end {
                                    trailing_skip_pill = Some(make_skip_pill(cx));
                                } else {
                                    group_children.push(make_skip_pill(cx));
                                }
                            }
                        }

                        let accent = note.accent.unwrap_or(palette::ACCENT_CYAN);
                        let is_pinned = self
                            .preview_pinned_note
                            .as_ref()
                            .is_some_and(|(li, gid, _)| *li == line_idx && *gid == group_id);
                        let is_hovered = self
                            .preview_hovered_note
                            .as_ref()
                            .is_some_and(|(li, gid, _)| *li == line_idx && *gid == group_id);
                        let show_note =
                            is_pinned || (self.preview_pinned_note.is_none() && is_hovered);

                        let is_active = is_hovered || is_pinned;
                        let note_el_id: SharedString =
                            format!("st-pv-note-{line_idx}-{group_id}").into();
                        let hover_note = note.clone();
                        let click_note = note.clone();
                        let hover_bg = note_rgba(accent, 0x1e);

                        let mut note_div = div()
                            .id(note_el_id)
                            .relative()
                            .flex()
                            .flex_row()
                            .rounded_sm()
                            .cursor_pointer()
                            .border_b_1()
                            .border_color(if is_active {
                                rgba(note_rgba(accent, 0x88))
                            } else {
                                rgba(0x00000000)
                            })
                            .when(is_active, |el| el.bg(rgba(hover_bg)))
                            .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                                if *hovered {
                                    this.preview_hovered_note =
                                        Some((line_idx, group_id, hover_note.clone()));
                                } else if this
                                    .preview_hovered_note
                                    .as_ref()
                                    .is_some_and(|(li, gid, _)| *li == line_idx && *gid == group_id)
                                {
                                    this.preview_hovered_note = None;
                                }
                                cx.notify();
                            }))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _, window, cx| {
                                    cx.stop_propagation();
                                    let already = this.preview_pinned_note.as_ref().is_some_and(
                                        |(li, gid, _)| *li == line_idx && *gid == group_id,
                                    );
                                    if already {
                                        this.preview_pinned_note = None;
                                    } else {
                                        this.preview_pinned_note =
                                            Some((line_idx, group_id, click_note.clone()));
                                    }
                                    window.focus(&this.preview_focus_handle, cx);
                                    cx.notify();
                                }),
                            )
                            .children(group_children)
                            .child(
                                div()
                                    .absolute()
                                    .top(px(-2.0))
                                    .right(px(-3.0))
                                    .child(render_note_dot(accent, is_active)),
                            );

                        if show_note {
                            let tip_id: SharedString =
                                format!("st-pv-tip-{line_idx}-{group_id}").into();
                            note_div = note_div.child(render_anchored_note_card(
                                tip_id,
                                note,
                                is_pinned,
                                line_idx < 3,
                                cx,
                            ));
                        }

                        span_els.push(note_div.into_any_element());
                        if let Some(pill) = trailing_skip_pill {
                            span_els.push(pill);
                        }
                        span_idx = group_end + 1;
                    } else {
                        let span_len = span.text.chars().count();
                        let span_start = col_offset;
                        col_offset += span_len;

                        span_els.push(
                            div()
                                .flex()
                                .flex_row()
                                .border_b_1()
                                .border_color(rgba(0x00000000))
                                .child(render_preview_span_content(
                                    span,
                                    line.kind,
                                    span_start,
                                    is_cursor_line,
                                    session.cursor_col,
                                    &typed_chars,
                                ))
                                .into_any_element(),
                        );

                        if is_cursor_line
                            && let Some((_, _, end_span_idx, _)) = &active_skip
                            && *end_span_idx == span_idx
                        {
                            span_els.push(make_skip_pill(cx));
                        }
                        span_idx += 1;
                    }
                }

                // Extra typed characters past target EOL rendered in red (with '·' for spaces).
                let target_len = session
                    .target_lines
                    .get(line_idx)
                    .map_or(0, |s| s.chars().count());
                if line.kind == LineKind::Added && typed_chars.len() > target_len {
                    for (extra_i, &extra_ch) in typed_chars[target_len..].iter().enumerate() {
                        let abs_col = target_len + extra_i;
                        let is_caret = is_cursor_line && abs_col == session.cursor_col;
                        let ch_str = if extra_ch == ' ' {
                            "·".to_string()
                        } else {
                            extra_ch.to_string()
                        };
                        span_els.push(
                            div()
                                .bg(rgba(0xf43f5e33))
                                .border_b_2()
                                .border_color(if is_caret {
                                    rgb(palette::ACCENT_CYAN)
                                } else {
                                    rgba(0x00000000)
                                })
                                .text_color(rgb(palette::TEXT_ERROR))
                                .child(ch_str)
                                .into_any_element(),
                        );
                    }
                }

                // Trailing caret when cursor is at end of editable line.
                if is_cursor_line && session.cursor_col >= target_len.max(typed_chars.len()) {
                    span_els.push(
                        div()
                            .w(px(7.0))
                            .h(px(16.0))
                            .bg(rgba(0x22d3ee55))
                            .border_b_2()
                            .border_color(rgb(palette::ACCENT_CYAN))
                            .into_any_element(),
                    );
                }

                let row_id: SharedString = format!("st-pv-line-{line_idx}").into();
                let is_editable = line.is_editable();
                div()
                    .id(row_id)
                    .h(px(PREVIEW_LINE_HEIGHT_PX))
                    .px_2()
                    .rounded_sm()
                    .bg(if has_compiler_err {
                        rgba(0xf43f5e1a)
                    } else if is_cursor_line {
                        rgba(0x22d3ee10)
                    } else if line.kind == LineKind::Removed {
                        rgba(0xf43f5e10)
                    } else if line.kind == LineKind::Context {
                        rgba(0xffffff04)
                    } else {
                        rgba(0x00000000)
                    })
                    .when(is_editable, |r| {
                        r.cursor_text().on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, window, cx| {
                                if let Some(active) = this.preview_active_file.clone()
                                    && let Some(sess) = this.preview_sessions.get_mut(&active)
                                {
                                    let col = sess
                                        .line_buffers
                                        .get(line_idx)
                                        .map_or(0, |b| b.chars().count());
                                    sess.move_cursor(line_idx, col);
                                    this.pending_preview_scroll_sync = true;
                                }
                                this.preview_pinned_note = None;
                                window.focus(&this.preview_focus_handle, cx);
                                cx.notify();
                            }),
                        )
                    })
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .w(px(12.0))
                            .flex_shrink_0()
                            .text_xs()
                            .text_color(rgb(palette::TEXT_ERROR))
                            .child(if has_compiler_err || has_typing_err {
                                "●"
                            } else {
                                ""
                            }),
                    )
                    .child(
                        div()
                            .w(px(26.0))
                            .flex_shrink_0()
                            .text_xs()
                            .text_color(rgb(match line.kind {
                                LineKind::Removed => palette::TEXT_ERROR,
                                LineKind::Context => palette::TEXT_GHOST,
                                LineKind::Added => palette::TEXT_LINE_NUM,
                            }))
                            .child(gutter_txt),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .whitespace_nowrap()
                            .text_sm()
                            .children(span_els),
                    )
                    .into_any_element()
            })
            .collect();

        let reset_path = active_path.clone();
        let complete_path = active_path.clone();

        let editor_canvas = div()
            .id("studio-learner-preview-canvas")
            .track_focus(&self.preview_focus_handle)
            .on_key_down(cx.listener(Self::handle_preview_key))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.preview_pinned_note = None;
                    window.focus(&this.preview_focus_handle, cx);
                    cx.notify();
                }),
            )
            .flex_1()
            .min_h_0()
            .min_w_0()
            .p_3()
            .rounded_lg()
            .bg(rgb(0x090c12))
            .border_1()
            .border_color(rgb(if stats.is_complete && session.has_editable_lines() {
                palette::ACCENT_EMERALD
            } else {
                palette::ACCENT_CYAN
            }))
            .font_family("JetBrainsMono Nerd Font")
            .overflow_scroll()
            .track_scroll(&self.preview_scroll_handle)
            .flex()
            .flex_col()
            .children(code_rows);

        let lore_drawer = div()
            .id("studio-preview-lore-drawer")
            .w(px(280.0))
            .flex_shrink_0()
            .h_full()
            .p_3()
            .rounded_lg()
            .bg(rgb(0x111622))
            .border_1()
            .border_color(rgb(palette::BORDER_SUBTLE))
            .overflow_y_scrollbar()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(palette::ACCENT_PURPLE))
                    .child("BRIDGE COMMS · LORE"),
            )
            .children(lesson.lore.split("\n\n").map(|para| {
                let color = if para.starts_with('[') {
                    palette::TEXT_DIM
                } else if para.starts_with("VEX:") {
                    palette::ACCENT_CYAN
                } else if para.starts_with("SERA") {
                    palette::ACCENT_AMBER
                } else {
                    palette::TEXT_TYPED
                };
                div()
                    .text_xs()
                    .text_color(rgb(color))
                    .child(para.to_string())
            }));

        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex_shrink_0()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap_1p5()
                            .children(file_pills),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_1p5()
                            .flex_shrink_0()
                            .child(
                                Tag::secondary()
                                    .small()
                                    .child(format!("{pct}% · {}% acc", stats.accuracy)),
                            )
                            .child(
                                Button::new("st-pv-reset-btn")
                                    .secondary()
                                    .xsmall()
                                    .label("Reset Typing")
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        if let Some(sess) =
                                            this.preview_sessions.get_mut(&reset_path)
                                        {
                                            sess.reset();
                                            this.pending_preview_scroll_sync = true;
                                        }
                                        window.focus(&this.preview_focus_handle, cx);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("st-pv-complete-btn")
                                    .secondary()
                                    .xsmall()
                                    .label("Auto-Complete")
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        if let Some(sess) =
                                            this.preview_sessions.get_mut(&complete_path)
                                        {
                                            sess.auto_complete();
                                            this.pending_preview_scroll_sync = true;
                                        }
                                        window.focus(&this.preview_focus_handle, cx);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("st-pv-lore-btn")
                                    .xsmall()
                                    .icon(IconName::BookOpen)
                                    .label("Lore")
                                    .when(self.preview_lore_open, |b| b.primary())
                                    .when(!self.preview_lore_open, |b| b.secondary())
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.preview_lore_open = !this.preview_lore_open;
                                        window.focus(&this.preview_focus_handle, cx);
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .flex()
                    .flex_row()
                    .gap_2()
                    .child(editor_canvas)
                    .when(self.preview_lore_open, |row| row.child(lore_drawer)),
            )
            .when_some(self.compile_output.clone(), |pane, (ok, out)| {
                let copy_text = out.clone();
                pane.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .flex_shrink_0()
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(if ok {
                                    Tag::success().outline().small().child("COMPILE OK")
                                } else {
                                    Tag::danger().outline().small().child("COMPILE ERROR")
                                })
                                .child(
                                    Clipboard::new("st-pv-copy-compile-out")
                                        .value(copy_text)
                                        .tooltip("Copy compiler output"),
                                ),
                        )
                        .child(
                            div()
                                .id("studio-pv-compile-out")
                                .max_h(px(120.0))
                                .p_2()
                                .rounded_lg()
                                .bg(rgb(0x090b0f))
                                .border_1()
                                .border_color(rgb(if ok {
                                    palette::ACCENT_EMERALD
                                } else {
                                    palette::TEXT_ERROR
                                }))
                                .font_family("JetBrainsMono Nerd Font")
                                .text_xs()
                                .text_color(rgb(if ok {
                                    palette::ACCENT_EMERALD
                                } else {
                                    palette::TEXT_ERROR
                                }))
                                .overflow_scrollbar()
                                .child(out),
                        ),
                )
            })
            .into_any_element()
    }
}
