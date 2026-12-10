use crate::CodeStepApp;
use crate::layout::LayoutMetrics;
use crate::shortcuts;
use crate::workspace_chrome as chrome;
use gpui::{
    Context, FontWeight, IntoElement, MouseButton, SharedString, deferred, div, prelude::*, px,
    rgb, rgba,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::scroll::ScrollableElement as _;
use gpui_component::tag::Tag;
use gpui_component::{Disableable as _, Icon, IconName, Sizable as _};

impl CodeStepApp {
    pub(crate) fn render_topbar(
        &self,
        metrics: &LayoutMetrics,
        done: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let chapter = self.current_chapter();
        let lesson = self.current_lesson();
        let challenge = self.challenge.active;
        let entry_title = challenge.map_or_else(|| lesson.title.clone(), |entry| entry.label());
        let entry_number = if challenge.is_some() {
            chapter.number.clone()
        } else {
            format!("{}/{}", chapter.number, lesson.number)
        };
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap_3()
            .pb_2p5()
            .flex_shrink_0()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2p5()
                    .min_w_0()
                    .flex_1()
                    .child(
                        Button::new("back-to-home-btn")
                            .rounded(px(0.0))
                            .ghost()
                            .small()
                            .icon(IconName::ArrowLeft)
                            .label("Courses")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.return_to_home(window, cx);
                            })),
                    )
                    .child(
                        div()
                            .relative()
                            .min_w_0()
                            .flex_shrink(1.0)
                            .child(
                                div()
                                    .id("lesson-selector-pill")
                                    .px_2()
                                    .py_1()
                                    .when(self.selector_open, |el| el.bg(rgb(chrome::HOVER)))
                                    .hover(|style| style.bg(rgb(chrome::HOVER)))
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(chrome::ACCENT))
                                    .whitespace_nowrap()
                                    .cursor_pointer()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap_1p5()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|_, _, _, cx| {
                                            cx.stop_propagation();
                                        }),
                                    )
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.selector_open = !this.selector_open;
                                        if this.selector_open {
                                            this.expanded_chapter = Some(this.selected_chapter);
                                        }
                                        window.focus(&this.focus_handle, cx);
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .flex_shrink_0()
                                            .text_color(rgb(chrome::MUTED))
                                            .child(entry_number),
                                    )
                                    .child(
                                        div()
                                            .min_w_0()
                                            .truncate()
                                            .text_color(rgb(chrome::TEXT))
                                            .child(entry_title),
                                    )
                                    .child(
                                        Icon::new(IconName::ChevronDown)
                                            .xsmall()
                                            .text_color(rgb(chrome::ACCENT)),
                                    ),
                            )
                            .when(self.selector_open, |el| {
                                el.child(self.render_selector_dropdown(metrics, cx))
                            }),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .flex_shrink_0()
                    .gap_2()
                    .when(done, |el| {
                        el.when_some(self.next_practice_label(), |el, label| {
                            el.child(
                                Button::new("next-lesson-btn")
                                    .rounded(px(0.0))
                                    .ghost()
                                    .small()
                                    .label(label)
                                    .tooltip(shortcuts::NEXT_HINT)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.navigate_practice(true, window, cx);
                                    })),
                            )
                        })
                    })
                    .child(self.render_settings_button(cx))
                    .when(self.is_export_lesson(), |actions| {
                        actions.child(self.render_export_button(cx))
                    })
                    .when(challenge.is_some(), |el| {
                        el.child(
                            Button::new("challenge-check")
                                .rounded(px(0.0))
                                .primary()
                                .small()
                                .disabled(self.terminal_running)
                                .label(if self.terminal_running {
                                    "Checking…"
                                } else {
                                    "Check solution"
                                })
                                .tooltip("Check solution (Ctrl+Enter)")
                                .on_click(cx.listener(|this, _, _, cx| this.check_challenge(cx))),
                        )
                    })
                    .when(challenge.is_none(), |el| {
                        el.child(
                            Button::new("run-btn")
                                .rounded(px(0.0))
                                .ghost()
                                .small()
                                .border_1()
                                .border_color(rgba((chrome::ACCENT << 8) | 0x90))
                                .icon(Icon::new(IconName::Play).text_color(rgb(chrome::ACCENT)))
                                .accessibility_label("Run lesson")
                                .tooltip(shortcuts::RUN_HINT)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.trigger_run(window, cx);
                                })),
                        )
                    }),
            )
    }

    pub(crate) fn render_selector_dropdown(
        &self,
        metrics: &LayoutMetrics,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let mut chapter_blocks = Vec::new();
        let chapters = &self.active_course().chapters;

        for (chapter_idx, chapter) in chapters.iter().enumerate() {
            let is_expanded = self.expanded_chapter == Some(chapter_idx);
            let is_current_chapter = self.selected_chapter == chapter_idx;
            let chapter_id: SharedString = format!("chapter-hdr-{}", chapter.number).into();

            let mut lesson_rows = Vec::new();
            if is_expanded {
                for (lesson_idx, lesson) in chapter.lessons.iter().enumerate() {
                    let is_selected = chapter_idx == self.selected_chapter
                        && lesson_idx == self.selected_lesson
                        && !self.challenge_is_open();
                    let pct = self.lesson_completion_pct(lesson);
                    let row_id: SharedString = format!("dd-{}", lesson.id).into();

                    lesson_rows.push(
                        div()
                            .id(row_id)
                            .ml_2()
                            .px_2p5()
                            .py_1p5()
                            .border_1()
                            .border_color(if is_selected {
                                rgb(chrome::ACCENT)
                            } else {
                                rgba(0x00000000)
                            })
                            .bg(if is_selected {
                                rgba(chrome::ACCENT_SOFT)
                            } else {
                                rgba(0x00000000)
                            })
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.select_lesson(chapter_idx, lesson_idx, window, cx);
                            }))
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    .min_w_0()
                                    .flex_1()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(if is_selected {
                                                chrome::ACCENT
                                            } else {
                                                chrome::MUTED
                                            }))
                                            .child(lesson.number.clone()),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .truncate()
                                            .text_color(rgb(if is_selected {
                                                chrome::TEXT
                                            } else {
                                                chrome::MUTED
                                            }))
                                            .child(lesson.title.clone()),
                                    ),
                            )
                            .child(if pct == 100 {
                                Tag::success().outline().small().child("100%")
                            } else if is_selected || pct > 0 {
                                Tag::secondary().outline().small().child(format!("{pct}%"))
                            } else {
                                Tag::secondary().small().child("0%")
                            })
                            .into_any_element(),
                    );

                    if let Some(entry) = self.challenge_after(chapter_idx, lesson_idx) {
                        let selected = self
                            .challenge
                            .active
                            .is_some_and(|e| e.spec.id == entry.spec.id);
                        let passed = self
                            .challenge
                            .drafts
                            .get(entry.spec.id)
                            .is_some_and(|draft| draft.passed);
                        lesson_rows.push(
                            div()
                                .id(SharedString::from(format!("dd-{}", entry.spec.id)))
                                .ml_2()
                                .px_2p5()
                                .py_1p5()
                                .border_1()
                                .border_color(if selected {
                                    rgb(chrome::ACCENT)
                                } else {
                                    rgba(0x00000000)
                                })
                                .bg(if selected {
                                    rgba(chrome::ACCENT_SOFT)
                                } else {
                                    rgba(0x00000000)
                                })
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.open_challenge_entry(entry, window, cx);
                                }))
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .min_w_0()
                                        .text_xs()
                                        .text_color(rgb(if selected {
                                            chrome::TEXT
                                        } else {
                                            chrome::MUTED
                                        }))
                                        .child(
                                            Icon::new(IconName::SquareTerminal)
                                                .xsmall()
                                                .text_color(rgb(chrome::ACCENT)),
                                        )
                                        .child(entry.label()),
                                )
                                .child(if passed {
                                    Tag::success().outline().small().child("Passed")
                                } else {
                                    Tag::secondary().small().child("Practice")
                                })
                                .into_any_element(),
                        );
                    }
                }
            }

            chapter_blocks.push(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .id(chapter_id)
                            .px_2()
                            .py_1p5()
                            .bg(rgb(if is_expanded {
                                chrome::HOVER
                            } else {
                                chrome::PANEL
                            }))
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if this.expanded_chapter == Some(chapter_idx) {
                                    this.expanded_chapter = None;
                                } else {
                                    this.expanded_chapter = Some(chapter_idx);
                                }
                                cx.notify();
                            }))
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .min_w_0()
                                    .truncate()
                                    .text_color(rgb(if is_current_chapter {
                                        chrome::ACCENT
                                    } else {
                                        chrome::MUTED
                                    }))
                                    .child(format!(
                                        "CHAPTER {} · {}",
                                        chapter.number,
                                        chapter.title.to_uppercase()
                                    )),
                            )
                            .child(
                                Icon::new(if is_expanded {
                                    IconName::ChevronDown
                                } else {
                                    IconName::ChevronRight
                                })
                                .xsmall()
                                .flex_shrink_0()
                                .text_color(rgb(chrome::MUTED)),
                            ),
                    )
                    .children(lesson_rows),
            );
        }

        // The border belongs to the fixed viewport, outside the scroll content.
        // Subtract both edges so the frame still fits the dropdown's height budget.
        let frame_border = px(1.0);
        let scroll_max_h = px(metrics.selector_max_h) - frame_border * 2.0;

        div().absolute().top_full().left_0().mt_2().child(
            deferred(
                // Keep the blocking hitbox outside the scrollable. Putting it
                // on the wrapped content blocks its own scroll area's hitbox.
                div()
                    .id("lesson-selector-dropdown")
                    .w(px(metrics.selector_w))
                    .bg(rgb(chrome::PANEL))
                    .border(frame_border)
                    .border_color(rgb(chrome::ACCENT))
                    .shadow_lg()
                    .occlude()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|_, _, _, cx| {
                            cx.stop_propagation();
                        }),
                    )
                    .child(
                        div()
                            .id("lesson-selector-scroll")
                            .w_full()
                            .max_h(scroll_max_h)
                            .p_3()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .overflow_y_scrollbar()
                            .children(chapter_blocks),
                    ),
            )
            .with_priority(8),
        )
    }
}
