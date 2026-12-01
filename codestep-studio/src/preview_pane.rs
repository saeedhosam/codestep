use crate::StudioApp;
use codestep::glossary::{palette, parse_lesson_source_with_glossary};
use gpui::{Context, FontWeight, IntoElement, SharedString, div, prelude::*, px, rgb, rgba};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::clipboard::Clipboard;
use gpui_component::scroll::ScrollableElement as _;
use gpui_component::tag::Tag;
use gpui_component::{IconName, Sizable as _};

impl StudioApp {
    pub(crate) fn render_lesson_preview_pane(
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
        let parsed = parse_lesson_source_with_glossary(&lesson.source, &course.bundle.glossary);

        let mut typed_chars = 0usize;
        let mut static_lines = 0usize;
        let mut doc_tokens = 0usize;

        let line_rows: Vec<gpui::AnyElement> = parsed
            .iter()
            .enumerate()
            .map(|(line_idx, line)| {
                if line.is_static {
                    static_lines += 1;
                } else {
                    for s in &line.spans {
                        typed_chars += s.text.chars().count();
                    }
                }

                let spans: Vec<gpui::AnyElement> = line
                    .spans
                    .iter()
                    .enumerate()
                    .map(|(span_idx, span)| {
                        if span.doc.is_some() {
                            doc_tokens += 1;
                        }
                        let color = span.accent.unwrap_or(if line.is_static {
                            palette::TEXT_MUTED
                        } else {
                            palette::TEXT_TYPED
                        });
                        let tok_id: SharedString = format!("pv-tok-{line_idx}-{span_idx}").into();
                        let doc_clone = span.doc.clone();
                        div()
                            .id(tok_id)
                            .when(span.auto_skip, |el| el.bg(rgba(0xfbbf241a)).rounded_sm())
                            .when(span.doc.is_some(), |el| {
                                el.cursor_pointer()
                                    .hover(|s| s.bg(rgba(palette::ACCENT_CYAN_HOVER)).rounded_sm())
                            })
                            .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                                if *hovered {
                                    this.preview_hovered_doc = doc_clone.clone();
                                } else {
                                    this.preview_hovered_doc = None;
                                }
                                cx.notify();
                            }))
                            .text_color(rgb(color))
                            .child(span.text.clone())
                            .into_any_element()
                    })
                    .collect();

                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .min_h(px(20.0))
                    .px_1()
                    .rounded_sm()
                    .when(line.is_static, |row| row.bg(rgba(0xffffff05)))
                    .child(
                        div()
                            .w(px(26.0))
                            .flex_shrink_0()
                            .text_xs()
                            .text_color(rgb(if line.is_static {
                                palette::TEXT_GHOST
                            } else {
                                palette::TEXT_LINE_NUM
                            }))
                            .child(if line.is_static {
                                "··".to_string()
                            } else {
                                format!("{:02}", line_idx + 1)
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .whitespace_nowrap()
                            .text_xs()
                            .children(spans),
                    )
                    .into_any_element()
            })
            .collect();

        div()
            .id("studio-preview-pane")
            .size_full()
            .p_3()
            .rounded_xl()
            .bg(rgb(palette::BG_CARD))
            .border_1()
            .border_color(rgb(palette::BORDER_SUBTLE))
            .flex()
            .flex_col()
            .gap_2p5()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .pb_2()
                    .border_b_1()
                    .border_color(rgb(palette::BORDER_SUBTLE))
                    .flex_shrink_0()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .min_w_0()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette::ACCENT_CYAN))
                                    .child("LIVE GHOST-TYPE PREVIEW"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(palette::TEXT_DIM))
                                    .child(format!(
                                        "{typed_chars} typed chars · {static_lines} static · {doc_tokens} tooltips"
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_1p5()
                            .flex_shrink_0()
                            .when(self.compile_running, |row| {
                                row.child(
                                    Button::new("studio-cancel-compile-btn")
                                        .danger()
                                        .small()
                                        .icon(IconName::Close)
                                        .label("Cancel")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.cancel_test_compile(true, cx);
                                        })),
                                )
                            })
                            .child(
                                Button::new("studio-test-compile-btn")
                                    .success()
                                    .small()
                                    .icon(IconName::Play)
                                    .loading(self.compile_running)
                                    .label(if self.compile_running {
                                        "Compiling..."
                                    } else {
                                        "Test Compile"
                                    })
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.run_test_compile(
                                            course_idx,
                                            chapter_idx,
                                            lesson_idx,
                                            cx,
                                        );
                                    })),
                            ),
                    ),
            )
            .child(
                div()
                    .id("studio-preview-code")
                    .flex_1()
                    .min_h_0()
                    .p_2p5()
                    .rounded_lg()
                    .bg(rgb(0x090c12))
                    .border_1()
                    .border_color(rgb(palette::BORDER_SUBTLE))
                    .font_family("JetBrainsMono Nerd Font")
                    .overflow_scrollbar()
                    .flex()
                    .flex_col()
                    .children(line_rows),
            )
            .child(if let Some(doc) = self.preview_hovered_doc.clone() {
                div()
                    .id("studio-preview-doc-slot")
                    .h(px(76.0))
                    .p_2p5()
                    .rounded_lg()
                    .bg(rgb(0x111622))
                    .border_1()
                    .border_color(rgb(doc.accent))
                    .overflow_y_scrollbar()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .flex_shrink_0()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_1p5()
                            .flex_shrink_0()
                            .child(Tag::secondary().small().child(doc.badge.to_string()))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette::TEXT_TYPED))
                                    .child(doc.title.to_string()),
                            ),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(palette::TEXT_MUTED))
                            .child(doc.summary.to_string()),
                    )
                    .into_any_element()
            } else {
                div()
                    .id("studio-preview-doc-slot")
                    .h(px(76.0))
                    .p_2p5()
                    .rounded_lg()
                    .bg(rgb(0x111622))
                    .border_1()
                    .border_color(rgb(palette::BORDER_SUBTLE))
                    .flex()
                    .items_center()
                    .flex_shrink_0()
                    .text_xs()
                    .text_color(rgb(palette::TEXT_DIM))
                    .child("Hover any highlighted token above to inspect its glossary tooltip.")
                    .into_any_element()
            })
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
                                    Clipboard::new("st-copy-compile-out")
                                        .value(copy_text)
                                        .tooltip("Copy compiler output"),
                                ),
                        )
                        .child(
                            div()
                                .id("studio-compile-out")
                                .max_h(px(150.0))
                                .p_2p5()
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
