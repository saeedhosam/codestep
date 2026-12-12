//! Challenge presentation only. Entry selection, persistence, and checks live in the parent.
use crate::{
    CodeStepApp, chrome,
    layout::LayoutMetrics,
    sandbox::guessing_game::{CheckMode, CheckResult, HiddenStatus},
};
use gpui::{
    AnyElement, Context, Div, Focusable as _, FontWeight, IntoElement, MouseButton, ScrollHandle,
    Window, div, prelude::*, px, rgb,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::input::{Editor, RopeExt};
use gpui_component::scroll::ScrollableElement as _;
use gpui_component::{Icon, IconName, Sizable as _};

mod brief;
mod instruments;

const BRIEF_BREAKPOINT: f32 = 900.0;

/// Desktop gets a side-by-side editor and brief. Compact layouts use a bounded
/// brief above the editor; both brief and output must leave room for editing.
fn brief_beside(width: f32, scale: f32) -> bool {
    width >= BRIEF_BREAKPOINT * scale
}

fn brief_height(height: f32) -> f32 {
    (height * 0.29).clamp(112.0, 210.0)
}

fn panel(app_colors: &chrome::AppPalette) -> Div {
    div()
        .min_h_0()
        .min_w_0()
        .overflow_hidden()
        .rounded_lg()
        .flex()
        .flex_col()
        .bg(rgb(app_colors.panel))
        .border_1()
        .border_color(rgb(app_colors.line))
}

fn header(app_colors: &chrome::AppPalette) -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .min_w_0()
        .flex_shrink_0()
        .gap_2()
        .px_3()
        .py_2()
        .border_b_1()
        .border_color(rgb(app_colors.line))
        .text_xs()
}

fn heading(app_colors: &chrome::AppPalette, icon: IconName, title: &'static str) -> Div {
    div()
        .flex()
        .items_center()
        .gap_2()
        .min_w_0()
        .font_weight(FontWeight::SEMIBOLD)
        .child(Icon::new(icon).xsmall().text_color(rgb(app_colors.accent)))
        .child(title)
}

fn section_title(app_colors: &chrome::AppPalette, title: &'static str) -> Div {
    div()
        .flex()
        .items_center()
        .font_weight(FontWeight::SEMIBOLD)
        .text_xs()
        .text_color(rgb(app_colors.accent))
        .child(title)
}

fn value_block(app_colors: &chrome::AppPalette, label: &'static str, value: String) -> Div {
    div()
        .min_w_0()
        .flex()
        .flex_col()
        .px_2()
        .py_1()
        .bg(rgb(app_colors.canvas))
        .text_xs()
        .child(div().text_color(rgb(app_colors.muted)).child(label))
        .children(value.split_terminator('\n').map(|line| {
            div()
                .whitespace_normal()
                .child(if line.is_empty() { " " } else { line }.to_owned())
        }))
        .when(value.is_empty(), |el| el.child("(empty)"))
}

fn render_diagnostic_line(
    result: Option<&CheckResult>,
    index: usize,
    line: &str,
    cx: &mut Context<CodeStepApp>,
) -> AnyElement {
    if let Some((row, col)) = result.and_then(|r| r.diagnostic_location(line)) {
        return Button::new(("challenge-diagnostic", index))
            .ghost()
            .small()
            .label(line.trim().to_owned())
            .accessibility_label(format!("Go to line {}, column {}", row + 1, col + 1))
            .on_click(cx.listener(move |this, _, window, cx| {
                if let Some(editor) = &this.challenge.editor {
                    editor.update(cx, |state, cx| {
                        let rope = state.text();
                        if row < rope.lines_len() {
                            let line = rope.slice_line(row).to_string();
                            let byte = line
                                .char_indices()
                                .nth(col)
                                .map_or(line.trim_end_matches('\r').len(), |(offset, _)| offset);
                            let pos = rope.offset_to_position(rope.line_start_offset(row) + byte);
                            state.set_cursor_position(pos, window, cx);
                            window.focus(&state.focus_handle(cx), cx);
                        }
                    });
                }
            }))
            .into_any_element();
    }

    // Preserve indentation and caret placement. Wide excerpts scroll sideways.
    div()
        .flex_shrink_0()
        .whitespace_nowrap()
        .child(if line.is_empty() { " " } else { line }.to_owned())
        .into_any_element()
}

impl CodeStepApp {
    pub(crate) fn render_challenge(
        &self,
        metrics: &LayoutMetrics,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let app_colors = self.app_palette();
        let active = self
            .challenge
            .active
            .expect("challenge screen has an entry");
        let checking = self.terminal_running;
        let passed = self
            .challenge
            .drafts
            .get(active.spec.id)
            .is_some_and(|d| d.passed);
        let scale = self.app_scale();
        let height = f32::from(window.viewport_size().height);
        let wide = brief_beside(metrics.vp_w, scale);
        let gap = px(metrics.panel_gap);
        let editor = self.render_challenge_editor(checking, passed, cx);
        let work_area = div().flex().flex_1().min_h_0().min_w_0();
        let work_area = if self.challenge.brief_hidden {
            work_area.child(editor)
        } else {
            let brief = self.render_challenge_brief(active, wide, window, cx);
            if wide {
                let w = (metrics.vp_w * 0.38).clamp(350. * scale, 500. * scale);
                let half = px(metrics.panel_gap * 0.5);
                work_area.child(
                    chrome::with_gutter_grip(gpui_component::h_resizable("challenge-split"))
                        .child(
                            gpui_component::resizable_panel()
                                .pr(half)
                                .size_range(px(380. * scale)..px(4000.))
                                .child(editor.size_full()),
                        )
                        .child(
                            gpui_component::resizable_panel()
                                .fixed()
                                .size(px(w))
                                .size_range(
                                    px(335. * scale)..px((metrics.vp_w * 0.55).min(760. * scale)),
                                )
                                .pl(half)
                                .child(brief.size_full()),
                        ),
                )
            } else {
                work_area
                    .flex_col()
                    .gap(gap)
                    .child(brief.h(px(brief_height(height))).w_full().flex_shrink_0())
                    .child(editor)
            }
        };

        div()
            .id("challenge-workspace")
            .size_full()
            .min_h_0()
            .min_w_0()
            .p(px(metrics.root_pad))
            .gap(gap)
            .flex()
            .flex_col()
            .bg(rgb(app_colors.canvas))
            .text_color(rgb(app_colors.text))
            .font_family(self.code_font_family)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    if this.selector_open {
                        this.selector_open = false;
                        this.restore_challenge_editor_focus(window, cx);
                        cx.notify();
                    }
                }),
            )
            .child(self.render_topbar(metrics, passed, cx))
            .children(self.render_progress_warning("challenge-progress-warning"))
            .child(work_area)
            .when(checking || self.challenge.result.is_some(), |el| {
                let content = self.render_challenge_output(checking, window, cx);
                el.child(self.render_bottom_pane(height, content, cx))
            })
    }

    fn render_challenge_editor(&self, checking: bool, passed: bool, cx: &mut Context<Self>) -> Div {
        let app_colors = self.app_palette();
        panel(app_colors)
            .flex_1()
            .child(
                header(app_colors)
                    .child(heading(app_colors, IconName::FileText, "main.rs"))
                    .child(self.render_editor_tools(cx))
                    .child(
                        Button::new("toggle-brief")
                            .ghost()
                            .xsmall()
                            .label(if self.challenge.brief_hidden {
                                "Show brief"
                            } else {
                                "Hide brief"
                            })
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.challenge.brief_hidden = !this.challenge.brief_hidden;
                                this.restore_challenge_editor_focus(window, cx);
                                cx.notify();
                            })),
                    ),
            )
            .when_some(self.challenge.editor.as_ref(), |el, editor| {
                el.child(
                    div()
                        .relative()
                        .flex_1()
                        .min_h_0()
                        .min_w_0()
                        .overflow_hidden()
                        .child(
                            Editor::new(editor)
                                .text_size(px(self.scaled_code_font()))
                                .readonly(checking && !self.challenge_formatting)
                                .bordered(false)
                                .appearance(false)
                                .h_full(),
                        )
                        .when(
                            self.challenge_vim_enabled()
                                && matches!(
                                    self.challenge.vim_mode,
                                    crate::vim_edit::Mode::Normal
                                        | crate::vim_edit::Mode::OperatorPending(..)
                                        | crate::vim_edit::Mode::WordObjectPending(..)
                                ),
                            |el| el.child(self.vim_block_cursor(editor.clone())),
                        ),
                )
            })
            .when_some(self.challenge.editor.as_ref(), |el, editor| {
                let state = editor.read(cx);
                let pos = state.cursor_position();
                let pct = ((pos.line as usize + 1) * 100) / state.text().lines_len().max(1);
                el.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .flex_shrink_0()
                        .gap_2()
                        .border_t_1()
                        .border_color(rgb(app_colors.line))
                        .bg(rgb(app_colors.canvas))
                        .text_xs()
                        .pr_3()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .flex_shrink_0()
                                .whitespace_nowrap()
                                .when(self.challenge_vim_enabled(), |d| {
                                    d.child(self.render_vim_indicator())
                                })
                                .child(
                                    div()
                                        .px_2()
                                        .py_1()
                                        .text_color(rgb(if passed {
                                            app_colors.success
                                        } else {
                                            app_colors.muted
                                        }))
                                        .child(if passed { "Passed" } else { "Local draft" }),
                                ),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_center()
                                .text_color(rgb(app_colors.muted))
                                .child(self.challenge.analysis.clone()),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .whitespace_nowrap()
                                .text_color(rgb(app_colors.muted))
                                .child(format!("{}:{}   {pct}%", pos.line + 1, pos.character + 1)),
                        ),
                )
            })
    }

    fn render_challenge_output(
        &self,
        checking: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let app_colors = self.app_palette();
        let scroll = window
            .use_keyed_state(
                ("challenge-output-scroll-state", self.run_generation),
                cx,
                |_, _| ScrollHandle::default(),
            )
            .read(cx)
            .clone();
        let result = self.challenge.result.as_ref();
        let mode = self.challenge_running_mode.or(self.challenge_feedback_mode);
        let title = if mode == Some(CheckMode::Submit) {
            "Submission results"
        } else {
            "Test results"
        };
        let (status, color) = match (checking, mode, result.map(|r| r.passed)) {
            (true, Some(CheckMode::Submit), _) => ("Submitting…", app_colors.muted),
            (true, _, _) => ("Testing…", app_colors.muted),
            (_, Some(CheckMode::Submit), Some(true)) => ("Passed", app_colors.success),
            (_, _, Some(true)) => ("Visible tests passed", app_colors.success),
            _ if result.is_some_and(|r| r.compiler_diagnostics.is_some()) => {
                ("Compilation failed", app_colors.error)
            }
            _ if result.is_some_and(|r| r.message.contains("timed out")) => {
                ("Timed out", app_colors.warning)
            }
            _ if mode == Some(CheckMode::Submit) => ("Submission failed", app_colors.error),
            _ => ("Test failed", app_colors.error),
        };
        let message = result.map_or(
            if self.challenge_formatting {
                "Formatting your draft before checking…"
            } else {
                "Compiling your draft…"
            },
            |r| r.message.as_str(),
        );
        let message = if result.is_some_and(|r| {
            matches!(r.hidden, Some(HiddenStatus::Failed)) && r.visible_passed == r.visible_total
        }) {
            match self.challenge.active.map(|a| a.spec.id) {
                Some("rb_c3e05_ladder_challenge_priority") => {
                    "The example passed. Check negative minutes, both ends of the boarding window and a departure more than 10 minutes away."
                }
                Some("rb_c3e05_loop_value_challenge_smallest_power") => {
                    "The example passed. Try an empty buffer, an exact fit and one item beyond a power of two."
                }
                _ => {
                    "The examples passed, but this draft failed an additional case. Review the requirements and try boundary values. Test runs public examples. Submit also runs hidden cases."
                }
            }
        } else if result.is_some_and(|r| r.passed) && mode == Some(CheckMode::Test) {
            "Submit to check the complete requirements and record your result."
        } else {
            message
        };
        let diagnostics = result.and_then(|r| r.compiler_diagnostics.as_deref());
        panel(app_colors)
            .size_full()
            .child(
                header(app_colors)
                    .child(heading(app_colors, IconName::SquareTerminal, title))
                    .child(div().text_color(rgb(color)).child(status)),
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
                            .id("challenge-output-scroll")
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_h_0()
                            .min_w_0()
                            .w_full()
                            .p_3()
                            .pr_4()
                            .overflow_scroll()
                            .track_scroll(&scroll)
                            .text_sm()
                            .gap_2()
                            .when_some(result.filter(|r| r.visible_total > 0), |el, result| {
                                el.child(section_title(app_colors, "Visible test results").child(
                                    format!(
                                        " · {}/{} passed",
                                        result.visible_passed, result.visible_total
                                    ),
                                ))
                            })
                            .children(result.into_iter().flat_map(|r| &r.comparisons).map(
                                |comparison| {
                                    div()
                                        .mb_1()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(
                                            div()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .child(comparison.case.clone()),
                                        )
                                        .child(value_block(
                                            app_colors,
                                            "Expected",
                                            comparison.expected.clone(),
                                        ))
                                        .child(value_block(
                                            app_colors,
                                            "Actual",
                                            comparison.actual.clone(),
                                        ))
                                },
                            ))
                            .when_some(result.and_then(|r| r.hidden.as_ref()), |el, hidden| {
                                let (text, color) = match hidden {
                                    HiddenStatus::Passed => ("Passed", app_colors.success),
                                    HiddenStatus::Failed => ("Failed", app_colors.error),
                                };
                                el.child(section_title(app_colors, "Hidden tests").child(
                                    div().text_color(rgb(color)).child(format!(" · {text}")),
                                ))
                            })
                            .when(!message.trim().is_empty(), |el| {
                                el.child(
                                    div()
                                        .text_sm()
                                        .whitespace_normal()
                                        .child(message.to_owned()),
                                )
                            })
                            .when(diagnostics.is_some(), |el| {
                                el.child(section_title(app_colors, "Rust compiler diagnostics"))
                            })
                            .children(
                                diagnostics
                                    .into_iter()
                                    .flat_map(str::lines)
                                    .enumerate()
                                    .map(|(index, line)| {
                                        render_diagnostic_line(result, index, line, cx)
                                    }),
                            ),
                    )
                    .vertical_scrollbar(&scroll)
                    .horizontal_scrollbar(&scroll),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn challenge_layout_prioritizes_the_editor_at_desktop_and_minimum_size() {
        assert!(brief_beside(1280.0, 1.0));
        assert!(!brief_beside(760.0, 1.0));
        assert!(!brief_beside(1280.0, 1.5));
    }
}
