use crate::CodeStepApp;
use crate::curriculum::RunnerKind;
use crate::workspace_chrome as chrome;
use gpui::{
    Context, FontWeight, IntoElement, KeyDownEvent, MouseButton, SharedString, Window, div, font,
    prelude::*, px, rgb,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::clipboard::Clipboard;
use gpui_component::scroll::ScrollableElement as _;
use gpui_component::tag::Tag;
use gpui_component::{Disableable as _, Icon, IconName, Sizable as _};

impl CodeStepApp {
    pub(crate) fn terminal_at_bottom(&self) -> bool {
        self.terminal_scroll.max_offset().y + self.terminal_scroll.offset().y <= px(8.0)
    }

    pub(crate) fn sync_pty_size(&mut self) {
        let Some(terminal) = self.live_terminal.as_ref() else {
            return;
        };
        let bounds = self.terminal_scroll.bounds();
        let width = f32::from(bounds.size.width);
        let height = f32::from(bounds.size.height);
        if width < 100.0 || height < 45.0 {
            return;
        }
        let size = (
            ((height - 24.0) / 17.0).clamp(3.0, 100.0) as u16,
            ((width - 32.0) / 8.0).clamp(20.0, 240.0) as u16,
        );
        if size != self.terminal_size {
            self.terminal_size = size;
            terminal.resize(size.0, size.1);
        }
    }

    fn handle_terminal_key(
        &mut self,
        event: &KeyDownEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(terminal) = self.live_terminal.as_ref() else {
            return;
        };
        let key = &event.keystroke;
        let mods = &key.modifiers;
        let bytes = if (mods.control || mods.platform) && !mods.alt && key.key.as_str() == "v" {
            cx.read_from_clipboard()
                .and_then(|clip| clip.text())
                .map(|text| text.replace("\r\n", "\r").replace('\n', "\r").into_bytes())
        } else {
            terminal_key_bytes(key)
        };
        if let Some(mut bytes) = bytes {
            bytes.truncate(4096);
            self.pending_terminal_scroll = true;
            terminal.write(bytes);
            cx.stop_propagation();
            cx.notify();
        }
    }

    pub(crate) fn render_terminal_drawer(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let status_tag = match self.terminal_status.as_ref() {
            "EXIT 0" => Tag::success().outline().small().child("EXIT 0"),
            "FAILED" => Tag::danger().outline().small().child("FAILED"),
            "RUNNING" => Tag::warning().outline().small().child("RUNNING"),
            other => Tag::secondary().outline().small().child(other.to_string()),
        };

        let cursor = self
            .terminal_cursor
            .filter(|_| self.live_terminal.is_some());
        let is_focused = self.terminal_focus.is_focused(window) && window.is_window_active();
        let text_size = window.rem_size() * 0.75;
        let text_system = window.text_system();
        let cell_width = cursor
            .and_then(|_| {
                let font_id = text_system.resolve_font(&font(self.code_font_family));
                text_system.advance(font_id, text_size, '0').ok()
            })
            .map_or(text_size * 0.6, |advance| advance.width);
        // Keep blank live-prompt rows visible without putting them or the
        // cursor into the plain-text transcript copied by Clipboard.
        let output_lines: Vec<_> = self.terminal_output.lines().collect();
        let line_count = output_lines
            .len()
            .max(cursor.map_or(0, |cursor| cursor.row + 1));
        let log_lines: Vec<gpui::AnyElement> = (0..line_count)
            .map(|idx| {
                let line = output_lines.get(idx).copied().unwrap_or_default();
                let trimmed = line.trim_start();
                let color = if trimmed.starts_with("$ ") {
                    chrome::ACCENT
                } else if trimmed.starts_with("error")
                    || trimmed.starts_with("FAILED")
                    || trimmed.contains("exited with code")
                {
                    chrome::ERROR
                } else if trimmed.starts_with("warning") {
                    chrome::WARNING
                } else if trimmed.starts_with("Compiling")
                    || trimmed.starts_with("Checking")
                    || trimmed.starts_with("Finished")
                    || trimmed.starts_with("Running")
                {
                    chrome::SUCCESS
                } else if trimmed.starts_with("--> ") {
                    chrome::INFO
                } else {
                    chrome::MUTED
                };
                // Parse real rustc locations (`--> src/theme.rs:16:5` or `--> src/main.rs:16:5`)
                // so clicking any error location switches to that file and jumps the cursor directly to it.
                let jump_target = line.rsplit_once("--> ").and_then(|(_, loc)| {
                    let mut parts = loc.rsplitn(3, ':');
                    let col: usize = parts.next()?.trim().parse().ok()?;
                    let ln: usize = parts.next()?.trim().parse().ok()?;
                    let raw_file = parts.next()?.trim().replace('\\', "/");
                    let file = raw_file.strip_prefix("./").unwrap_or(&raw_file).to_string();
                    Some((file, ln, col))
                });
                let text: SharedString = line.to_string().into();
                let row_id: SharedString = format!("term-line-{idx}").into();
                div()
                    .id(row_id)
                    .relative()
                    .min_h(text_size * 1.25)
                    .whitespace_nowrap()
                    .flex_shrink_0()
                    .text_xs()
                    .text_color(rgb(color))
                    .when_some(jump_target, |el, (file, ln, col)| {
                        el.cursor_pointer().hover(|s| s.underline()).on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, window, cx| {
                                this.jump_to_file_line_col(&file, ln, col, window, cx);
                                cx.notify();
                            }),
                        )
                    })
                    .child(text)
                    .when_some(cursor.filter(|cursor| cursor.row == idx), |row, cursor| {
                        row.child(
                            div()
                                .absolute()
                                .bottom(px(1.0))
                                .left(cell_width * f32::from(cursor.column))
                                .w(cell_width)
                                .h(px(if is_focused { 2.0 } else { 1.0 }))
                                .bg(rgb(if is_focused {
                                    chrome::TEXT
                                } else {
                                    chrome::MUTED
                                })),
                        )
                    })
                    .into_any_element()
            })
            .collect();

        let (_, _, errors, _, done) = self.stats();
        let is_gpui = self.active_course().runner_kind == RunnerKind::RustGpui;
        let can_show_app =
            is_gpui && done && errors == 0 && self.terminal_status.as_ref() == "EXIT 0";
        let copy_value = self.terminal_output.clone();

        div()
            .id("terminal-drawer")
            .size_full()
            .bg(rgb(chrome::PANEL))
            .border_1()
            .border_color(rgb(chrome::LINE))
            .flex()
            .flex_col()
            .child(
                div()
                    .px_3()
                    .py_1p5()
                    .border_b_1()
                    .border_color(rgb(chrome::LINE))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(
                                Icon::new(IconName::SquareTerminal)
                                    .xsmall()
                                    .text_color(rgb(chrome::MUTED)),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(chrome::MUTED))
                                    .child("terminal"),
                            )
                            .child(status_tag)
                            .when(self.live_terminal.is_some(), |row| {
                                row.child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(chrome::MUTED))
                                        .child("Type input here"),
                                )
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_1p5()
                            .when(can_show_app, |row| {
                                row.child(
                                    Button::new("term-preview-btn")
                                        .rounded(px(0.0))
                                        .primary()
                                        .xsmall()
                                        .icon(IconName::Play)
                                        .label("Show App")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            let lesson = this.current_lesson();
                                            let chapter_idx = this.selected_chapter;
                                            let lesson_idx = this.selected_lesson;
                                            let lesson_id = lesson.id.clone();
                                            let lesson_title = lesson.title.clone();
                                            let lesson_subtitle = lesson.subtitle.clone();
                                            this.preview_view.update(cx, |v, cx| {
                                                v.set_lesson(
                                                    chapter_idx,
                                                    lesson_idx,
                                                    lesson_id,
                                                    lesson_title,
                                                    lesson_subtitle,
                                                    cx,
                                                )
                                            });
                                            this.preview_open = true;
                                            window.focus(&this.focus_handle, cx);
                                            cx.notify();
                                        })),
                                )
                            })
                            .when(!copy_value.is_empty(), |row| {
                                row.child(
                                    Clipboard::new("term-copy-btn")
                                        .value(copy_value)
                                        .tooltip("Copy terminal output"),
                                )
                            })
                            .when(self.terminal_running, |row| {
                                row.child(
                                    Button::new("terminal-stop")
                                        .rounded(px(0.0))
                                        .ghost()
                                        .xsmall()
                                        .label("Stop")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.cancel_active_run();
                                            this.terminal_status = "CANCELLED".into();
                                            this.terminal_output =
                                                format!("{}\nRun stopped.\n", this.terminal_output)
                                                    .into();
                                            this.pending_terminal_scroll = true;
                                            window.focus(&this.focus_handle, cx);
                                            cx.notify();
                                        })),
                                )
                            })
                            .child(
                                Button::new("terminal-bottom")
                                    .rounded(px(0.0))
                                    .ghost()
                                    .xsmall()
                                    .icon(IconName::ArrowDown)
                                    .accessibility_label("Scroll to live output")
                                    .tooltip("Scroll to bottom")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.pending_terminal_scroll = true;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("term-clear-btn")
                                    .rounded(px(0.0))
                                    .ghost()
                                    .xsmall()
                                    .label("Clear")
                                    .disabled(self.terminal_running)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.terminal_output = "".into();
                                        this.terminal_status = "IDLE".into();
                                        this.compiler_error_lines.clear();
                                        window.focus(&this.focus_handle, cx);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("term-close-btn")
                                    .rounded(px(0.0))
                                    .ghost()
                                    .xsmall()
                                    .icon(IconName::Close)
                                    .tooltip("Close terminal (Ctrl+`)")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.terminal_open = false;
                                        this.pending_scroll_sync = true;
                                        window.focus(&this.focus_handle, cx);
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .child(
                        div()
                            .id("terminal-scroll")
                            .track_focus(&self.terminal_focus)
                            .on_key_down(cx.listener(Self::handle_terminal_key))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, window, cx| {
                                    if this.live_terminal.is_some() {
                                        window.focus(&this.terminal_focus, cx);
                                        cx.notify();
                                    }
                                }),
                            )
                            .flex_1()
                            .min_h_0()
                            .w_full()
                            .p_3()
                            .overflow_scroll()
                            .track_scroll(&self.terminal_scroll)
                            .font_family(self.code_font_family)
                            .flex()
                            .flex_col()
                            .gap_0p5()
                            .children(log_lines),
                    )
                    .vertical_scrollbar(&self.terminal_scroll),
            )
    }
}

fn terminal_key_bytes(key: &gpui::Keystroke) -> Option<Vec<u8>> {
    let mods = &key.modifiers;
    if mods.control && !mods.alt && !mods.platform {
        let c = match key.key.as_str() {
            "c" => 3,
            "d" => 4,
            "u" => 21,
            "w" => 23,
            _ => return None,
        };
        return Some(vec![c]);
    }
    if mods.control || mods.platform || mods.alt {
        return None;
    }
    let seq = match key.key.as_str() {
        "enter" => "\r",
        "backspace" => "\x7f",
        "tab" => "\t",
        "escape" => "\x1b",
        "up" => "\x1b[A",
        "down" => "\x1b[B",
        "right" => "\x1b[C",
        "left" => "\x1b[D",
        "home" => "\x1b[H",
        "end" => "\x1b[F",
        "delete" => "\x1b[3~",
        "space" => " ",
        _ => key
            .key_char
            .as_deref()
            .filter(|s| s.chars().all(|c| !c.is_control()))?,
    };
    Some(seq.as_bytes().to_vec())
}
