use crate::CodeStepApp;
use crate::glossary::palette;
use crate::layout::LayoutMetrics;
use crate::shortcuts::render_shortcut;
use gpui::{
    Context, FontWeight, IntoElement, MouseButton, SharedString, deferred, div, prelude::*, px,
    rgb, rgba,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::scroll::ScrollableElement as _;
use gpui_component::tag::Tag;
use gpui_component::{Icon, IconName, Sizable as _};

impl CodeStepApp {
    pub(crate) fn render_topbar(
        &self,
        metrics: &LayoutMetrics,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let chapter = self.current_chapter();
        let lesson = self.current_lesson();
        let (typed_len, total, _errors, accuracy, done) = self.stats();
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap_3()
            .pb_2p5()
            .border_b_1()
            .border_color(rgb(palette::BORDER_SUBTLE))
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
                            .secondary()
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
                            .flex_shrink_0()
                            .child(
                                div()
                                    .id("lesson-selector-pill")
                                    .px_3()
                                    .py_1()
                                    .rounded_md()
                                    .bg(rgb(palette::BG_BUTTON))
                                    .border_1()
                                    .border_color(rgb(if self.selector_open {
                                        palette::ACCENT_CYAN
                                    } else {
                                        palette::BORDER_BUTTON
                                    }))
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette::ACCENT_CYAN))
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
                                    .child(format!(
                                        "C{} · L{} — {}",
                                        chapter.number, lesson.number, lesson.title
                                    ))
                                    .child(
                                        Icon::new(IconName::ChevronDown)
                                            .xsmall()
                                            .text_color(rgb(palette::ACCENT_CYAN)),
                                    ),
                            )
                            .when(self.selector_open, |el| {
                                el.child(self.render_selector_dropdown(metrics, cx))
                            }),
                    )
                    .when(metrics.show_topbar_subtitle, |el| {
                        el.child(
                            div()
                                .min_w_0()
                                .truncate()
                                .text_xs()
                                .text_color(rgb(palette::TEXT_MUTED))
                                .child(lesson.subtitle.clone()),
                        )
                    })
                    .child(
                        div()
                            .flex_shrink_0()
                            .whitespace_nowrap()
                            .text_xs()
                            .text_color(rgb(palette::TEXT_DIM))
                            .child(format!("{typed_len}/{total} chars · {accuracy}% acc")),
                    )
                    .when(done, |el| {
                        el.child(Tag::success().outline().small().child("COMPLETE"))
                    }),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .flex_shrink_0()
                    .gap_2()
                    .when(done, |el| {
                        el.when_some(self.next_lesson_target(), |el, (nc, nl, label)| {
                            el.child(
                                Button::new("next-lesson-btn")
                                    .primary()
                                    .small()
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.select_lesson(nc, nl, window, cx);
                                    }))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap_1p5()
                                            .child(label)
                                            .child(render_shortcut(
                                                &["⌃", "."],
                                                palette::ACCENT_CYAN,
                                            )),
                                    ),
                            )
                        })
                    })
                    .child(
                        Button::new("run-btn")
                            .success()
                            .small()
                            .icon(IconName::Play)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.trigger_run(window, cx);
                            }))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap_1p5()
                                    .child("Run")
                                    .child(render_shortcut(&["⌃", "↵"], palette::ACCENT_EMERALD)),
                            ),
                    ),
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
                    let is_selected =
                        chapter_idx == self.selected_chapter && lesson_idx == self.selected_lesson;
                    let pct = self.lesson_completion_pct(lesson);
                    let row_id: SharedString = format!("dd-{}", lesson.id).into();

                    lesson_rows.push(
                        div()
                            .id(row_id)
                            .ml_2()
                            .px_2p5()
                            .py_1p5()
                            .rounded_md()
                            .border_1()
                            .border_color(if is_selected {
                                rgb(palette::ACCENT_CYAN)
                            } else {
                                rgba(0x00000000)
                            })
                            .bg(if is_selected {
                                rgba(palette::ACCENT_CYAN_HOVER)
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
                                                palette::ACCENT_CYAN
                                            } else {
                                                palette::TEXT_DIM
                                            }))
                                            .child(lesson.number.clone()),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .truncate()
                                            .text_color(rgb(if is_selected {
                                                palette::TEXT_TYPED
                                            } else {
                                                palette::TEXT_MUTED
                                            }))
                                            .child(lesson.title.clone()),
                                    ),
                            )
                            .child(if pct == 100 {
                                Tag::success().outline().small().child("100%")
                            } else if is_selected || pct > 0 {
                                Tag::info().outline().small().child(format!("{pct}%"))
                            } else {
                                Tag::secondary().small().child("0%")
                            }),
                    );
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
                            .rounded_md()
                            .bg(rgb(if is_expanded {
                                palette::BG_BUTTON
                            } else {
                                palette::BG_CARD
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
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(if is_current_chapter {
                                        palette::ACCENT_CYAN
                                    } else {
                                        palette::TEXT_MUTED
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
                                .text_color(rgb(palette::TEXT_DIM)),
                            ),
                    )
                    .children(lesson_rows),
            );
        }

        div().absolute().top_full().left_0().mt_2().child(
            deferred(
                div()
                    .id("lesson-selector-dropdown")
                    .occlude()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|_, _, _, cx| {
                            cx.stop_propagation();
                        }),
                    )
                    .w(px(metrics.selector_w))
                    .max_h(px(metrics.selector_max_h))
                    .p_3()
                    .rounded_xl()
                    .bg(rgba(palette::BG_POPUP))
                    .border_1()
                    .border_color(rgb(palette::ACCENT_CYAN))
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .overflow_y_scrollbar()
                    .children(chapter_blocks),
            )
            .with_priority(8),
        )
    }
}
