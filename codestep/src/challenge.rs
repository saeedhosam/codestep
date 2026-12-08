use crate::{CodeStepApp, chrome, sandbox::guessing_game};
use gpui::{
    Context, Entity, Focusable as _, FontWeight, IntoElement, Window, div, prelude::*, px, rgb,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::input::{Editor, EditorState};
use gpui_component::scroll::ScrollableElement as _;
use gpui_component::{ActiveTheme as _, Sizable as _};
use std::sync::{Arc, atomic::AtomicBool};

#[derive(Default)]
pub(crate) struct ChallengeView {
    open: bool,
    editor: Option<Entity<EditorState>>,
    hint_visible: bool,
    result: Option<guessing_game::CheckResult>,
}

impl CodeStepApp {
    pub(crate) fn can_open_challenge(&self) -> bool {
        self.active_course().slug == guessing_game::COURSE_SLUG
            && self.current_lesson().id == guessing_game::AFTER_LESSON_ID
    }

    pub(crate) fn challenge_is_open(&self) -> bool {
        self.challenge.open
    }

    pub(crate) fn open_challenge(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.terminal_running {
            self.cancel_active_run();
            self.terminal_status = "CANCELLED".into();
            self.terminal_output = "Lesson run cancelled when the challenge opened.".into();
        }
        self.challenge.open = true;
        let editor = self
            .challenge
            .editor
            .get_or_insert_with(|| codestep::editor_kit::new_code_editor("rust", "", window, cx));
        window.focus(&editor.read(cx).focus_handle(cx), cx);
        cx.notify();
    }

    fn close_challenge(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.cancel_active_run();
        self.challenge.open = false;
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    fn check_challenge(&mut self, cx: &mut Context<Self>) {
        if self.terminal_running {
            return;
        }
        let Some(editor) = &self.challenge.editor else {
            return;
        };
        let source = editor.read(cx).value().to_string();
        self.cancel_active_run();
        let generation = self.run_generation;
        let cancel = Arc::new(AtomicBool::new(false));
        self.run_cancel = Some(cancel.clone());
        self.terminal_running = true;
        self.challenge.result = None;
        self.run_task = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { guessing_game::check(&source, &cancel) })
                .await;
            let _ = this.update(cx, |view, cx| {
                if view.run_generation != generation || !view.challenge.open {
                    return;
                }
                view.terminal_running = false;
                view.run_cancel = None;
                view.run_task = None;
                view.challenge.result = Some(result);
                cx.notify();
            });
        }));
        cx.notify();
    }

    pub(crate) fn render_challenge(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let checking = self.terminal_running;
        let hint = self.challenge.hint_visible;
        let editor_font = cx.theme().mono_font_size * self.app_scale();
        div()
            .size_full()
            .min_h_0()
            .p_4()
            .gap_3()
            .flex()
            .flex_col()
            .bg(rgb(chrome::CANVAS))
            .text_color(rgb(chrome::TEXT))
            .font_family(self.code_font_family)
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .gap_2()
                    .pb_2()
                    .border_b_1()
                    .border_color(rgb(chrome::LINE))
                    .child(
                        div()
                            .text_xl()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Challenge: One guess"),
                    )
                    .child(
                        Button::new("challenge-back")
                            .small()
                            .label("Back to lesson")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.close_challenge(window, cx)
                            })),
                    ),
            )
            .child(
                div()
                    .text_sm()
                    .child("The secret number is 50. Read one integer from standard input, then print only Too low, Too high, or Correct. No loop or random number needed. Aim for 10 minutes."),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child("main.rs")
                    .child(
                        Button::new("challenge-hint")
                            .small()
                            .label(if hint { "Hide hint" } else { "Show hint" })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.challenge.hint_visible = !this.challenge.hint_visible;
                                cx.notify();
                            })),
                    ),
            )
            .when(hint, |el| {
                el.child(
                    div().text_sm().child("Read a line into a String, then trim it before parsing. Compare the number with 50 using if / else or match."),
                )
            })
            .when_some(self.challenge.editor.as_ref(), |el, editor| {
                el.child(
                    div().flex_1().min_h_0().w_full().border_1().border_color(rgb(chrome::LINE)).child(
                        Editor::new(editor)
                            .text_size(editor_font)
                            .readonly(checking)
                            .h_full(),
                    ),
                )
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        Button::new("challenge-run")
                            .primary()
                            .label(if checking { "Checking…" } else { "Check solution" })
                            .on_click(cx.listener(|this, _, _, cx| this.check_challenge(cx))),
                    )
                    .child(div().text_xs().child("Draft kept while CodeStep is open.")),
            )
            .when_some(self.challenge.result.as_ref(), |el, result| {
                el.child(
                    div()
                        .id("challenge-results")
                        .h(px(110.0))
                        .flex_shrink_0()
                        .bg(rgb(chrome::PANEL))
                        .border_1()
                        .border_color(rgb(chrome::LINE))
                        .p_2()
                        .overflow_y_scrollbar()
                        .text_sm()
                        .font_family(self.code_font_family)
                        .text_color(rgb(if result.passed {
                            chrome::SUCCESS
                        } else {
                            chrome::TEXT
                        }))
                        .child(format!("Last check\n{}", result.message)),
                )
            })
    }
}
