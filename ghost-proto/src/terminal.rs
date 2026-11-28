use crate::GhostProtoApp;
use crate::glossary::palette;
use gpui::{
    Context, FontWeight, IntoElement, MouseButton, SharedString, div, point, prelude::*, px, rgb,
};

impl GhostProtoApp {
    /// Builds concise rustc-style typo diagnostics for any mismatched typed characters.
    pub(crate) fn collect_typo_diagnostics(&self) -> Vec<String> {
        let ep = self.current_episode();
        let mut out = Vec::new();
        let mut offset = 0usize;
        let last_code_idx = self.current_lines.iter().rposition(|l| !l.is_static);

        for (line_idx, line) in self.current_lines.iter().enumerate() {
            if line.is_static {
                continue;
            }
            let mut col = 1usize;
            for span in &line.spans {
                for expected in span.text.chars() {
                    if let Some(&actual) = self.typed.get(offset)
                        && actual != expected
                    {
                        out.push(format!(
                            "error[typo]: expected `{}` but typed `{}` --> wild-atlas/{}:{}:{}",
                            expected.escape_debug(),
                            actual.escape_debug(),
                            ep.active_file,
                            line_idx + 1,
                            col
                        ));
                        if out.len() >= 6 {
                            return out;
                        }
                    }
                    offset += 1;
                    col += 1;
                }
            }
            if Some(line_idx) != last_code_idx {
                offset += 1;
            }
        }
        out
    }

    pub(crate) fn scroll_terminal_to_bottom(&self) {
        let max_y = f32::from(self.terminal_scroll.max_offset().y);
        if max_y > 0.0 {
            self.terminal_scroll.set_offset(point(px(0.0), px(-max_y)));
        }
    }

    pub(crate) fn render_terminal_drawer(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let status_color = match self.terminal_status.as_ref() {
            "EXIT 0" => palette::ACCENT_EMERALD,
            "FAILED" => palette::TEXT_ERROR,
            "RUNNING" => palette::ACCENT_AMBER,
            _ => palette::TEXT_DIM,
        };

        let log_lines: Vec<gpui::AnyElement> = self
            .terminal_output
            .lines()
            .enumerate()
            .map(|(idx, line)| {
                let trimmed = line.trim_start();
                let color = if trimmed.starts_with("$ ") {
                    palette::ACCENT_CYAN
                } else if trimmed.starts_with("error")
                    || trimmed.starts_with("FAILED")
                    || trimmed.contains("exited with code")
                {
                    palette::TEXT_ERROR
                } else if trimmed.starts_with("warning") {
                    palette::ACCENT_AMBER
                } else if trimmed.starts_with("Compiling")
                    || trimmed.starts_with("Checking")
                    || trimmed.starts_with("Finished")
                    || trimmed.starts_with("Running")
                {
                    palette::ACCENT_EMERALD
                } else {
                    palette::TEXT_MUTED
                };
                // Parse `--> wild-atlas/<file>:<line>:<col>` so clicking a diagnostic jumps straight to it.
                let jump_target = line.rsplit_once("--> ").and_then(|(_, loc)| {
                    let mut parts = loc.rsplitn(3, ':');
                    let col: usize = parts.next()?.trim().parse().ok()?;
                    let ln: usize = parts.next()?.trim().parse().ok()?;
                    Some((ln, col))
                });
                let text: SharedString = line.to_string().into();
                let row_id: SharedString = format!("term-line-{idx}").into();
                div()
                    .id(row_id)
                    .text_xs()
                    .text_color(rgb(color))
                    .when_some(jump_target, |el, (ln, col)| {
                        el.cursor_pointer()
                            .hover(|s| s.underline())
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _, window, cx| {
                                    this.jump_to_line_col(ln, col);
                                    window.focus(&this.focus_handle, cx);
                                    cx.notify();
                                }),
                            )
                    })
                    .child(text)
                    .into_any_element()
            })
            .collect();

        let (_, _, errors, _, done) = self.stats();
        let can_show_app = done && errors == 0;

        div()
            .id("terminal-drawer")
            .h(px(184.0))
            .w_full()
            .rounded_xl()
            .bg(rgb(0x090b0f))
            .border_1()
            .border_color(rgb(palette::BORDER_SUBTLE))
            .flex()
            .flex_col()
            .child(
                div()
                    .px_3()
                    .py_1p5()
                    .border_b_1()
                    .border_color(rgb(palette::BORDER_SUBTLE))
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
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette::TEXT_MUTED))
                                    .child("TERMINAL // cargo run"),
                            )
                            .child(
                                div()
                                    .px_1p5()
                                    .py_0p5()
                                    .rounded_sm()
                                    .bg(rgb(palette::BG_BUTTON))
                                    .text_size(px(10.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(status_color))
                                    .child(self.terminal_status.clone()),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .when(can_show_app, |row| {
                                row.child(
                                    div()
                                        .id("term-preview-btn")
                                        .px_2()
                                        .py_0p5()
                                        .rounded_sm()
                                        .bg(rgb(palette::BG_BUTTON))
                                        .border_1()
                                        .border_color(rgb(palette::BORDER_BUTTON))
                                        .text_xs()
                                        .text_color(rgb(palette::ACCENT_CYAN))
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            let ep = this.current_episode();
                                            let season_idx = this.selected_season;
                                            let ep_idx = this.selected_episode;
                                            this.preview_view.update(cx, |v, cx| {
                                                v.set_episode(
                                                    season_idx,
                                                    ep_idx,
                                                    ep.id,
                                                    ep.title,
                                                    ep.subtitle,
                                                    cx,
                                                )
                                            });
                                            this.preview_open = true;
                                            window.focus(&this.focus_handle, cx);
                                            cx.notify();
                                        }))
                                        .child("Show App"),
                                )
                            })
                            .child(
                                div()
                                    .id("term-clear-btn")
                                    .px_2()
                                    .py_0p5()
                                    .rounded_sm()
                                    .bg(rgb(palette::BG_BUTTON))
                                    .border_1()
                                    .border_color(rgb(palette::BORDER_BUTTON))
                                    .text_xs()
                                    .text_color(rgb(palette::TEXT_MUTED))
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.terminal_output = "".into();
                                        this.terminal_status = "IDLE".into();
                                        window.focus(&this.focus_handle, cx);
                                        cx.notify();
                                    }))
                                    .child("Clear"),
                            )
                            .child(
                                div()
                                    .id("term-close-btn")
                                    .px_1p5()
                                    .py_0p5()
                                    .rounded_sm()
                                    .bg(rgb(palette::BG_BUTTON))
                                    .border_1()
                                    .border_color(rgb(palette::BORDER_BUTTON))
                                    .text_xs()
                                    .text_color(rgb(palette::TEXT_MUTED))
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.terminal_open = false;
                                        window.focus(&this.focus_handle, cx);
                                        cx.notify();
                                    }))
                                    .child("×"),
                            ),
                    ),
            )
            .child(
                div()
                    .id("terminal-scroll")
                    .flex_1()
                    .min_h_0()
                    .p_3()
                    .overflow_y_scroll()
                    .track_scroll(&self.terminal_scroll)
                    .font_family("JetBrainsMono Nerd Font")
                    .flex()
                    .flex_col()
                    .gap_0p5()
                    .children(log_lines),
            )
    }
}
