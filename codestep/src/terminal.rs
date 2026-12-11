use crate::CodeStepApp;
use crate::curriculum::RunnerKind;
use crate::workspace_chrome as chrome;
use gpui::{
    Context, Edges, FontWeight, IntoElement, MouseButton, SharedString, Window, div, prelude::*,
    px, rgb,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::clipboard::Clipboard;
use gpui_component::scroll::ScrollableElement as _;
use gpui_component::tag::Tag;
use gpui_component::{Disableable as _, Icon, IconName, Sizable as _};
use gpui_terminal::{ColorPalette, TerminalConfig, TerminalView};
use std::io::Write;

use crate::sandbox::terminal::LessonTerminal;

struct LessonInput(LessonTerminal);

fn terminal_palette(colors: &chrome::AppPalette) -> ColorPalette {
    let [_, bg_r, bg_g, bg_b] = colors.panel.to_be_bytes();
    let [_, fg_r, fg_g, fg_b] = colors.text.to_be_bytes();
    let [_, accent_r, accent_g, accent_b] = colors.accent.to_be_bytes();
    let [_, error_r, error_g, error_b] = colors.error.to_be_bytes();
    let [_, success_r, success_g, success_b] = colors.success.to_be_bytes();
    let [_, warning_r, warning_g, warning_b] = colors.warning.to_be_bytes();
    let [_, info_r, info_g, info_b] = colors.info.to_be_bytes();

    ColorPalette::builder()
        .background(bg_r, bg_g, bg_b)
        .foreground(fg_r, fg_g, fg_b)
        .cursor(accent_r, accent_g, accent_b)
        .red(error_r, error_g, error_b)
        .green(success_r, success_g, success_b)
        .yellow(warning_r, warning_g, warning_b)
        .magenta(accent_r, accent_g, accent_b)
        .cyan(info_r, info_g, info_b)
        .build()
}

impl Write for LessonInput {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        // Preserve terminal input's size limit and keep writes off the UI thread.
        let n = bytes.len().min(4096);
        self.0.write(bytes[..n].to_vec());
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl CodeStepApp {
    pub(crate) fn terminal_at_bottom(&self) -> bool {
        self.terminal_scroll.max_offset().y + self.terminal_scroll.offset().y <= px(8.0)
    }

    pub(crate) fn sync_terminal_zoom(&self, window: &Window, cx: &mut Context<Self>) {
        let Some(view) = &self.terminal_view else {
            return;
        };
        let font_size = window.rem_size() * 0.75;
        let padding = Edges::all(px(12.0 * self.app_scale()));
        let config = view.read(cx).config();
        if config.font_size != font_size || config.padding != padding {
            let mut config = config.clone();
            config.font_size = font_size;
            config.padding = padding;
            view.update(cx, |view, cx| view.update_config(config, cx));
        }
    }

    pub(crate) fn update_terminal_theme(&self, cx: &mut Context<Self>) {
        if let Some(view) = &self.terminal_view {
            let colors = terminal_palette(self.app_palette());
            view.update(cx, |view, cx| {
                let mut config = view.config().clone();
                config.colors = colors;
                view.update_config(config, cx);
            });
        }
    }

    pub(crate) fn open_terminal_view(
        &mut self,
        prefix: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> LessonTerminal {
        let font_size = window.rem_size() * 0.75;
        let cols =
            ((f32::from(window.viewport_size().width) - 65.0) / 8.0).clamp(40.0, 240.0) as u16;
        let (lesson, output) = LessonTerminal::with_view(12, cols);
        let config = TerminalConfig {
            font_family: self.code_font_family.into(),
            font_size,
            cols: usize::from(cols),
            rows: 12,
            scrollback: 600,
            padding: Edges::all(px(12.0 * self.app_scale())),
            colors: terminal_palette(self.app_palette()),
            ..TerminalConfig::default()
        };
        let resize = lesson.clone();
        let input = LessonInput(lesson.clone());
        let view = cx.new(|cx| {
            let mut view = TerminalView::new(input, output, config, cx).with_resize_callback(
                move |cols, rows| {
                    resize.resize(rows.clamp(2, 200) as u16, cols.clamp(2, 400) as u16);
                },
            );
            // The view starts empty; supply the app's command and preview label.
            view.feed_bytes(prefix.replace('\n', "\r\n").as_bytes(), cx);
            view
        });
        self.terminal_focus = view.read(cx).focus_handle().clone();
        self.terminal_view = Some(view);
        window.focus(&self.terminal_focus, cx);
        lesson
    }

    pub(crate) fn render_terminal_drawer(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let app_colors = self.app_palette();
        let status_tag = match self.terminal_status.as_ref() {
            "EXIT 0" => Tag::success().outline().small().child("EXIT 0"),
            "FAILED" => Tag::danger().outline().small().child("FAILED"),
            "RUNNING" => Tag::warning().outline().small().child("RUNNING"),
            other => Tag::secondary().outline().small().child(other.to_string()),
        };

        let log_lines: Vec<gpui::AnyElement> = self
            .terminal_output
            .lines()
            .enumerate()
            .map(|(idx, line)| {
                let trimmed = line.trim_start();
                let color = if trimmed.starts_with("$ ") {
                    app_colors.accent
                } else if trimmed.starts_with("error")
                    || trimmed.starts_with("FAILED")
                    || trimmed.contains("exited with code")
                {
                    app_colors.error
                } else if trimmed.starts_with("warning") {
                    app_colors.warning
                } else if trimmed.starts_with("Compiling")
                    || trimmed.starts_with("Checking")
                    || trimmed.starts_with("Finished")
                    || trimmed.starts_with("Running")
                {
                    app_colors.success
                } else if trimmed.starts_with("--> ") {
                    app_colors.info
                } else {
                    app_colors.muted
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
                    .into_any_element()
            })
            .collect();

        let (_, _, errors, _, done) = self.stats();
        let is_gpui = self.active_course().runner_kind == RunnerKind::RustGpui;
        let can_show_app =
            is_gpui && done && errors == 0 && self.terminal_status.as_ref() == "EXIT 0";
        let gpui_app_active = is_gpui && self.gpui_app_active();
        let copy_value = self.terminal_output.clone();

        div()
            .id("terminal-drawer")
            .size_full()
            .bg(rgb(app_colors.panel))
            .border_1()
            .border_color(rgb(app_colors.line))
            .flex()
            .flex_col()
            .child(
                div()
                    .px_3()
                    .py_1p5()
                    .border_b_1()
                    .border_color(rgb(app_colors.line))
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
                                    .text_color(rgb(app_colors.muted)),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(app_colors.muted))
                                    .child("terminal"),
                            )
                            .child(status_tag)
                            .when(self.live_terminal.is_some(), |row| {
                                row.child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(app_colors.muted))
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
                                            this.set_preview_modal(true, window, cx);
                                            window.focus(&this.focus_handle, cx);
                                        })),
                                )
                            })
                            .when(gpui_app_active, |row| {
                                row.child(
                                    Button::new("term-stop-app-btn")
                                        .rounded(px(0.0))
                                        .danger()
                                        .xsmall()
                                        .icon(IconName::Close)
                                        .label("Stop App")
                                        .tooltip("Stop running native GPUI app")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.stop_gpui_app_with_log(cx);
                                            window.focus(&this.focus_handle, cx);
                                        })),
                                )
                            })
                            .when(!gpui_app_active && can_show_app, |row| {
                                row.child(
                                    Button::new("term-run-app-btn")
                                        .rounded(px(0.0))
                                        .secondary()
                                        .xsmall()
                                        .icon(IconName::Play)
                                        .label("Run App")
                                        .tooltip("Build and launch native GPUI window")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.launch_native_gpui_app(cx);
                                            window.focus(&this.focus_handle, cx);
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
                                        if let Some(view) = this.terminal_view.as_ref() {
                                            view.update(cx, |view, cx| view.scroll_to_bottom(cx));
                                        } else {
                                            this.pending_terminal_scroll = true;
                                        }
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
                                        this.terminal_view = None;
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
                    .overflow_hidden()
                    .map(|body| {
                        if let Some(view) = self.terminal_view.as_ref() {
                            body.child(view.clone())
                        } else {
                            body.child(
                                div()
                                    .id("terminal-scroll")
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
                            .vertical_scrollbar(&self.terminal_scroll)
                        }
                    }),
            )
    }
}
