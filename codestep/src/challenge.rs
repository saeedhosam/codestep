use crate::{
    CodeStepApp, chrome,
    curriculum::CourseBundle,
    layout::LayoutMetrics,
    sandbox::guessing_game::{self, ChallengeKind},
    shortcuts,
    storage::ChallengeProgress,
};
use gpui::{
    Context, Entity, Focusable as _, FontWeight, IntoElement, KeyDownEvent, MouseButton,
    Subscription, Window, div, prelude::*, px, rgb,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::input::{Editor, EditorState, InputEvent};
use gpui_component::scroll::ScrollableElement as _;
use gpui_component::{ActiveTheme as _, Sizable as _};
use std::{
    collections::BTreeMap,
    sync::{Arc, atomic::AtomicBool},
};

pub(crate) struct ChallengeSpec {
    pub id: &'static str,
    pub after_lesson: &'static str,
    pub kind: ChallengeKind,
    title: &'static str,
    prompt: &'static str,
    hints: &'static [&'static str],
}

static CHALLENGES: &[ChallengeSpec] = &[
    ChallengeSpec {
        id: "rb_c1_challenge_desk_sign",
        after_lesson: "rb_c1e02",
        kind: ChallengeKind::DeskSign,
        title: "Open the desk",
        prompt: "Your terminal is the sign at a fictional travel desk. Write a Rust program that prints these two lines, in order, with no extra text:\n\nDepartures desk\nOpen for check-in",
        hints: &[
            "A standalone Rust program starts in main.",
            "Use the printing macro from Hello, Cargo! to print one line at a time.",
        ],
    },
    ChallengeSpec {
        id: "rb_c2_challenge_one_guess",
        after_lesson: guessing_game::AFTER_LESSON_ID,
        kind: ChallengeKind::OneGuess,
        title: "One guess",
        prompt: "The secret number is 50. Read one integer from standard input, then print only Too low, Too high, or Correct. No loop or random number needed. Aim for 10 minutes.",
        hints: &[
            "Read a line into a String. Trim the newline before you parse the number.",
            "Compare the number with 50 using if / else or match.",
        ],
    },
    ChallengeSpec {
        id: "rb_c3_challenge_total_minutes",
        after_lesson: "rb_c3e03",
        kind: ChallengeKind::TotalMinutes,
        title: "Turnaround timer",
        prompt: "A turnaround schedule gives hours and minutes separately. Write fn total_minutes(hours: i32, minutes: i32) -> i32 so another part of the program gets the total minutes. Inputs are nonnegative and minutes are 0–59. Return the number; don't print it. For example, (1, 15) returns 75 and (0, 45) returns 45.",
        hints: &[
            "Put both inputs in the same unit before adding them.",
            "The final expression of an i32 function can return the number without the return keyword.",
        ],
    },
];

#[derive(Clone, Copy)]
pub(crate) struct ChallengeEntry {
    pub chapter: usize,
    pub lesson: usize,
    pub number: usize,
    pub spec: &'static ChallengeSpec,
}

impl ChallengeEntry {
    pub fn label(self) -> String {
        format!("Challenge #{}", self.number)
    }
}

pub(crate) fn entries(course: &CourseBundle) -> impl Iterator<Item = ChallengeEntry> + '_ {
    course
        .chapters
        .iter()
        .enumerate()
        .flat_map(move |(chapter, ch)| {
            ch.lessons
                .iter()
                .enumerate()
                .filter_map(move |(lesson, l)| {
                    CHALLENGES
                        .iter()
                        .find(|s| {
                            s.after_lesson == l.id && course.slug == guessing_game::COURSE_SLUG
                        })
                        .map(|spec| (chapter, lesson, spec))
                })
        })
        .enumerate()
        .map(|(index, (chapter, lesson, spec))| ChallengeEntry {
            chapter,
            lesson,
            number: index + 1,
            spec,
        })
}

#[derive(Default)]
pub(crate) struct ChallengeView {
    pub active: Option<ChallengeEntry>,
    pub drafts: BTreeMap<String, ChallengeProgress>,
    editor: Option<Entity<EditorState>>,
    edit_subscription: Option<Subscription>,
    hints_visible: usize,
    result: Option<guessing_game::CheckResult>,
}

impl ChallengeView {
    pub fn close(&mut self) {
        self.active = None;
        self.edit_subscription = None;
        self.editor = None;
        self.hints_visible = 0;
        self.result = None;
    }
}

impl CodeStepApp {
    pub(crate) fn challenge_is_open(&self) -> bool {
        self.challenge.active.is_some()
    }

    pub(crate) fn challenge_after(&self, chapter: usize, lesson: usize) -> Option<ChallengeEntry> {
        entries(self.active_course()).find(|e| e.chapter == chapter && e.lesson == lesson)
    }

    pub(crate) fn open_challenge_entry(
        &mut self,
        entry: ChallengeEntry,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if (self.selected_chapter, self.selected_lesson) != (entry.chapter, entry.lesson) {
            self.select_lesson(entry.chapter, entry.lesson, window, cx);
        }
        self.cancel_active_run();
        self.challenge.close();
        self.challenge.active = Some(entry);
        self.selector_open = false;
        self.preview_open = false;
        let draft = self
            .challenge
            .drafts
            .get(entry.spec.id)
            .map_or_else(String::new, |saved| saved.draft.clone());
        let editor = codestep::editor_kit::new_code_editor("rust", "", window, cx);
        if !draft.is_empty() {
            editor.update(cx, |state, cx| state.set_value(draft, window, cx));
        }
        self.challenge.edit_subscription = Some(cx.subscribe(
            &editor,
            move |this, editor, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change)
                    && this
                        .challenge
                        .active
                        .is_some_and(|e| e.spec.id == entry.spec.id)
                {
                    let new_text = editor.read(cx).value().to_string();
                    // Avoid huge saves; the runner also caps checked drafts at 64 KiB.
                    if new_text.len() <= 64 * 1024 {
                        let saved = this
                            .challenge
                            .drafts
                            .entry(entry.spec.id.to_owned())
                            .or_default();
                        if saved.draft != new_text {
                            saved.draft = new_text;
                            saved.passed = false;
                            this.challenge.result = None;
                            this.persist_progress();
                            cx.notify();
                        }
                    }
                }
            },
        ));
        window.focus(&editor.read(cx).focus_handle(cx), cx);
        self.challenge.editor = Some(editor);
        self.persist_progress();
        cx.notify();
    }

    pub(crate) fn check_challenge(&mut self, cx: &mut Context<Self>) {
        if self.terminal_running {
            return;
        }
        let Some((entry, editor)) = self.challenge.active.zip(self.challenge.editor.as_ref())
        else {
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
                .background_spawn(async move {
                    guessing_game::check_challenge(entry.spec.kind, &source, &cancel)
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                if view.run_generation != generation
                    || !view
                        .challenge
                        .active
                        .is_some_and(|current| current.spec.id == entry.spec.id)
                {
                    return;
                }
                view.terminal_running = false;
                view.run_cancel = None;
                view.run_task = None;
                if result.passed {
                    view.challenge
                        .drafts
                        .entry(entry.spec.id.to_owned())
                        .or_default()
                        .passed = true;
                    view.persist_progress();
                }
                view.challenge.result = Some(result);
                cx.notify();
            });
        }));
        cx.notify();
    }

    pub(crate) fn render_challenge(
        &self,
        metrics: &LayoutMetrics,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active = self
            .challenge
            .active
            .expect("challenge screen has an entry");
        let checking = self.terminal_running;
        let shown = self.challenge.hints_visible;
        let editor_font = cx.theme().mono_font_size * self.app_scale();
        let passed = self
            .challenge
            .drafts
            .get(active.spec.id)
            .is_some_and(|d| d.passed);
        div()
            .size_full()
            .min_h_0()
            .p(px(metrics.root_pad))
            .gap_3()
            .flex()
            .flex_col()
            .bg(rgb(chrome::CANVAS))
            .text_color(rgb(chrome::TEXT))
            .font_family(self.code_font_family)
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if this.handle_lesson_navigation(event, window, cx) {
                    cx.stop_propagation();
                } else if shortcuts::is_run_key(&event.keystroke) {
                    cx.stop_propagation();
                    if !event.is_held {
                        this.check_challenge(cx);
                    }
                }
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.selector_open {
                        this.selector_open = false;
                        cx.notify();
                    }
                }),
            )
            .child(self.render_topbar(metrics, passed, cx))
            .child(
                div()
                    .text_lg()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(active.spec.title),
            )
            .child(
                div()
                    .text_sm()
                    .whitespace_normal()
                    .child(active.spec.prompt),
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
                            .label(if shown == active.spec.hints.len() {
                                "Hide hints"
                            } else if shown > 0 {
                                "Next hint"
                            } else {
                                "Show hint"
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.challenge.hints_visible = if shown == active.spec.hints.len() {
                                    0
                                } else {
                                    shown + 1
                                };
                                cx.notify();
                            })),
                    ),
            )
            .children(
                active
                    .spec
                    .hints
                    .iter()
                    .take(shown)
                    .map(|hint| div().text_sm().child(*hint)),
            )
            .when_some(self.challenge.editor.as_ref(), |el, editor| {
                el.child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .w_full()
                        .border_1()
                        .border_color(rgb(chrome::LINE))
                        .child(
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
                            .label(if checking {
                                "Checking…"
                            } else {
                                "Check solution"
                            })
                            .on_click(cx.listener(|this, _, _, cx| this.check_challenge(cx))),
                    )
                    .child(div().text_xs().child(if passed {
                        "Passed"
                    } else {
                        "Drafts are saved locally."
                    })),
            )
            .when_some(self.challenge.result.as_ref(), |el, result| {
                el.child(
                    div()
                        .id("challenge-results")
                        .h(px(90.0))
                        .flex_shrink_0()
                        .bg(rgb(chrome::PANEL))
                        .border_1()
                        .border_color(rgb(chrome::LINE))
                        .p_2()
                        .overflow_y_scrollbar()
                        .text_sm()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbering_follows_the_whole_course_without_restarting() {
        let mut course = codestep::courses::bundled_courses().remove(0);
        let records = entries(&course)
            .map(|e| (e.chapter, e.number, e.label(), e.spec.kind))
            .collect::<Vec<_>>();
        assert_eq!(
            records,
            [
                (0, 1, "Challenge #1".into(), ChallengeKind::DeskSign),
                (1, 2, "Challenge #2".into(), ChallengeKind::OneGuess),
                (2, 3, "Challenge #3".into(), ChallengeKind::TotalMinutes),
            ]
        );
        course.slug = "custom".into();
        assert!(entries(&course).next().is_none());
    }
}
