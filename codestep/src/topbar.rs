use crate::CodeStepApp;
use crate::layout::LayoutMetrics;
use crate::shortcuts::render_shortcut;
use crate::workspace_chrome as chrome;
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
        let pct = (typed_len * 100).checked_div(total).unwrap_or(100);
        let stat_label = if accuracy < 100 {
            format!("{pct}% · {accuracy}% acc")
        } else {
            format!("{pct}%")
        };
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap_3()
            .pb_2p5()
            .border_b_1()
            .border_color(rgb(chrome::LINE))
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
                        div()
                            .flex_shrink_0()
                            .font_family(chrome::MONO)
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(chrome::ACCENT))
                            .child("$ codestep"),
                    )
                    .child(
                        Button::new("back-to-home-btn")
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
                                    .rounded_sm()
                                    .when(self.selector_open, |el| el.bg(rgb(chrome::HOVER)))
                                    .hover(|style| style.bg(rgb(chrome::HOVER)))
                                    .font_family(chrome::MONO)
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
                                            .child(format!("{}/{}", chapter.number, lesson.number)),
                                    )
                                    .child(
                                        div()
                                            .min_w_0()
                                            .truncate()
                                            .text_color(rgb(chrome::TEXT))
                                            .child(lesson.title.clone()),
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
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .whitespace_nowrap()
                            .text_xs()
                            .text_color(rgb(chrome::MUTED))
                            .child(stat_label),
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
                        el.when_some(self.next_lesson_target(), |el, (nc, nl, label)| {
                            el.child(
                                Button::new("next-lesson-btn")
                                    .ghost()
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
                                            .child(render_shortcut(&["⌃", "."], chrome::ACCENT)),
                                    ),
                            )
                        })
                    })
                    .child(
                        Button::new("run-btn")
                            .ghost()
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
                                    .child(
                                        div()
                                            .font_family(chrome::MONO)
                                            .text_color(rgb(chrome::ACCENT))
                                            .child("Run"),
                                    )
                                    .child(render_shortcut(&["⌃", "↵"], chrome::ACCENT)),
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
                            .rounded_sm()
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
                            .rounded_sm()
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
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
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
                                .text_color(rgb(chrome::MUTED)),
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
                    .rounded_sm()
                    .bg(rgb(chrome::PANEL))
                    .border_1()
                    .border_color(rgb(chrome::ACCENT))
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
