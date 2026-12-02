use crate::{Selection, StudioApp};
use codestep::glossary::palette;
use gpui::{
    Context, FontWeight, IntoElement, Render, SharedString, Window, div, prelude::*, rgb, rgba,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::scroll::ScrollableElement as _;
use gpui_component::tag::Tag;
use gpui_component::{Icon, IconName, Sizable as _};

#[derive(Clone)]
struct DragChapter {
    course_idx: usize,
    chapter_idx: usize,
    label: SharedString,
}

#[derive(Clone)]
struct DragLesson {
    course_idx: usize,
    chapter_idx: usize,
    lesson_idx: usize,
    label: SharedString,
}

struct DragGhostPill {
    label: SharedString,
    accent: u32,
}

impl Render for DragGhostPill {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .px_2p5()
            .py_1()
            .rounded_md()
            .bg(rgb(palette::BG_CARD))
            .border_1()
            .border_color(rgb(self.accent))
            .shadow_md()
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(palette::TEXT_TYPED))
            .whitespace_nowrap()
            .child(self.label.clone())
    }
}

fn grip_handle() -> impl IntoElement {
    div()
        .font_family("JetBrainsMono Nerd Font")
        .text_xs()
        .text_color(rgb(palette::TEXT_DIM))
        .whitespace_nowrap()
        .flex_shrink_0()
        .child("::")
}

impl StudioApp {
    pub(crate) fn render_tree(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut course_rows = Vec::new();

        for (c_idx, course) in self.courses.iter().enumerate() {
            let expanded = self.expanded_courses.contains(&c_idx);
            let is_course_sel = self.selection == Some(Selection::CourseSettings(c_idx));
            let is_gloss_sel = self.selection == Some(Selection::CourseGlossary(c_idx));
            let toggle_id: SharedString = format!("st-course-{c_idx}").into();
            let settings_id: SharedString = format!("st-cset-{c_idx}").into();
            let gloss_id: SharedString = format!("st-cgloss-{c_idx}").into();
            let add_chapter_id: SharedString = format!("st-add-chapter-{c_idx}").into();
            let del_course_id: SharedString = format!("st-del-course-{c_idx}").into();
            let is_dirty = self.dirty_courses.contains(&course.bundle.slug);

            let mut chapter_rows = Vec::new();
            if expanded {
                for (ch_idx, chapter) in course.bundle.chapters.iter().enumerate() {
                    let ch_sel = self.selection
                        == Some(Selection::Chapter {
                            course_idx: c_idx,
                            chapter_idx: ch_idx,
                        });
                    let ch_row_id: SharedString = format!("st-ch-{c_idx}-{ch_idx}").into();
                    let ch_group: SharedString = format!("st-chg-{c_idx}-{ch_idx}").into();
                    let ch_del_id: SharedString = format!("st-chdel-{c_idx}-{ch_idx}").into();
                    let add_lesson_id: SharedString = format!("st-addl-{c_idx}-{ch_idx}").into();
                    let ch_label: SharedString =
                        format!("C{} · {}", chapter.number, chapter.title).into();

                    let mut lesson_rows = Vec::new();
                    for (l_idx, lesson) in chapter.lessons.iter().enumerate() {
                        let l_sel = self.selection
                            == Some(Selection::Lesson {
                                course_idx: c_idx,
                                chapter_idx: ch_idx,
                                lesson_idx: l_idx,
                            });
                        let l_id: SharedString = format!("st-l-{c_idx}-{ch_idx}-{l_idx}").into();
                        let l_group: SharedString =
                            format!("st-lg-{c_idx}-{ch_idx}-{l_idx}").into();
                        let l_del: SharedString =
                            format!("st-ldel-{c_idx}-{ch_idx}-{l_idx}").into();
                        let l_label: SharedString =
                            format!("L{} · {}", lesson.number, lesson.title).into();
                        let is_blank_slate = lesson.blank_slate;
                        let drag_lesson = DragLesson {
                            course_idx: c_idx,
                            chapter_idx: ch_idx,
                            lesson_idx: l_idx,
                            label: l_label.clone(),
                        };

                        let row_el = div()
                            .id(l_id)
                            .group(l_group.clone())
                            .relative()
                            .pl_1p5()
                            .pr_1p5()
                            .pt(gpui::px(2.0))
                            .pb(gpui::px(2.0))
                            .rounded_md()
                            .cursor_grab()
                            .bg(if l_sel {
                                rgba(palette::ACCENT_CYAN_HOVER)
                            } else {
                                rgba(0x00000000)
                            })
                            .border_t_2()
                            .border_b_2()
                            .border_color(rgba(0x00000000))
                            .hover(|s| if l_sel { s } else { s.bg(rgba(0xffffff08)) })
                            .on_drag(drag_lesson, |drag, _, _, cx| {
                                cx.new(|_| DragGhostPill {
                                    label: drag.label.clone(),
                                    accent: palette::ACCENT_CYAN,
                                })
                            })
                            .can_drop(move |any, _, _| {
                                any.downcast_ref::<DragLesson>().is_some_and(|d| {
                                    d.course_idx == c_idx
                                        && (d.chapter_idx != ch_idx || d.lesson_idx != l_idx)
                                })
                            })
                            .drag_over::<DragLesson>(move |style, d, _, _| {
                                if d.course_idx == c_idx
                                    && (d.chapter_idx != ch_idx || d.lesson_idx != l_idx)
                                {
                                    let styled = style
                                        .bg(rgba(palette::ACCENT_CYAN_HOVER))
                                        .border_color(rgb(palette::ACCENT_CYAN));
                                    if d.chapter_idx == ch_idx && d.lesson_idx < l_idx {
                                        styled.border_t_0().pt(gpui::px(4.0)).border_b_2()
                                    } else {
                                        styled.border_b_0().pb(gpui::px(4.0)).border_t_2()
                                    }
                                } else {
                                    style
                                }
                            })
                            .on_drop(cx.listener(move |this, d: &DragLesson, _, cx| {
                                this.move_lesson(
                                    d.course_idx,
                                    d.chapter_idx,
                                    d.lesson_idx,
                                    c_idx,
                                    ch_idx,
                                    Some(l_idx),
                                    cx,
                                );
                            }))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.select(
                                    Selection::Lesson {
                                        course_idx: c_idx,
                                        chapter_idx: ch_idx,
                                        lesson_idx: l_idx,
                                    },
                                    cx,
                                );
                            }))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_1p5()
                            .child(
                                div()
                                    .w(gpui::px(2.0))
                                    .h(gpui::px(12.0))
                                    .rounded_full()
                                    .flex_shrink_0()
                                    .bg(if l_sel {
                                        rgb(palette::ACCENT_CYAN)
                                    } else {
                                        rgba(0x00000000)
                                    }),
                            )
                            .child(grip_handle())
                            .child(
                                div()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .text_xs()
                                    .text_color(rgb(if l_sel {
                                        palette::TEXT_TYPED
                                    } else {
                                        palette::TEXT_MUTED
                                    }))
                                    .child(l_label),
                            )
                            .when(is_blank_slate, |row| {
                                row.child(
                                    div()
                                        .px_1()
                                        .py(gpui::px(1.0))
                                        .rounded_sm()
                                        .bg(rgba(0xfbbf2422))
                                        .border_1()
                                        .border_color(rgb(palette::ACCENT_AMBER))
                                        .text_size(gpui::px(9.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(palette::ACCENT_AMBER))
                                        .whitespace_nowrap()
                                        .flex_shrink_0()
                                        .child("BLANK"),
                                )
                            })
                            .child(
                                div()
                                    .absolute()
                                    .right_1()
                                    .top_0()
                                    .bottom_0()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .px_0p5()
                                    .rounded_md()
                                    .bg(rgb(if l_sel { 0x132936 } else { 0x141a28 }))
                                    .invisible()
                                    .group_hover(l_group, |s| s.visible())
                                    .child(
                                        Button::new(l_del)
                                            .ghost()
                                            .xsmall()
                                            .icon(IconName::Close)
                                            .tooltip("Delete lesson")
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                cx.stop_propagation();
                                                this.confirm_delete_lesson(
                                                    c_idx, ch_idx, l_idx, window, cx,
                                                );
                                            })),
                                    ),
                            );

                        lesson_rows.push(
                            div()
                                .flex()
                                .flex_col()
                                .when(is_blank_slate, |wrap| {
                                    wrap.mt_1()
                                        .pt_1()
                                        .border_t_1()
                                        .border_color(rgb(palette::ACCENT_AMBER))
                                })
                                .child(row_el),
                        );
                    }

                    let drag_chapter = DragChapter {
                        course_idx: c_idx,
                        chapter_idx: ch_idx,
                        label: ch_label.clone(),
                    };

                    chapter_rows.push(
                        div()
                            .flex()
                            .flex_col()
                            .gap_0p5()
                            .child(
                                div()
                                    .id(ch_row_id)
                                    .group(ch_group.clone())
                                    .relative()
                                    .px_1p5()
                                    .pt(gpui::px(2.0))
                                    .pb(gpui::px(2.0))
                                    .rounded_md()
                                    .cursor_grab()
                                    .bg(if ch_sel {
                                        rgba(0xc084fc22)
                                    } else {
                                        rgb(palette::BG_BUTTON)
                                    })
                                    .border_t_2()
                                    .border_b_2()
                                    .border_color(rgba(0x00000000))
                                    .on_drag(drag_chapter, |drag, _, _, cx| {
                                        cx.new(|_| DragGhostPill {
                                            label: drag.label.clone(),
                                            accent: palette::ACCENT_PURPLE,
                                        })
                                    })
                                    .can_drop(move |any, _, _| {
                                        any.downcast_ref::<DragChapter>().is_some_and(|d| {
                                            d.course_idx == c_idx && d.chapter_idx != ch_idx
                                        }) || any.downcast_ref::<DragLesson>().is_some_and(|d| {
                                            d.course_idx == c_idx && d.chapter_idx != ch_idx
                                        })
                                    })
                                    .drag_over::<DragChapter>(move |style, d, _, _| {
                                        if d.course_idx == c_idx && d.chapter_idx != ch_idx {
                                            let styled = style
                                                .bg(rgba(0xc084fc22))
                                                .border_color(rgb(palette::ACCENT_PURPLE));
                                            if d.chapter_idx < ch_idx {
                                                styled.border_t_0().pt(gpui::px(4.0)).border_b_2()
                                            } else {
                                                styled.border_b_0().pb(gpui::px(4.0)).border_t_2()
                                            }
                                        } else {
                                            style
                                        }
                                    })
                                    .drag_over::<DragLesson>(move |style, d, _, _| {
                                        if d.course_idx == c_idx && d.chapter_idx != ch_idx {
                                            style
                                                .bg(rgba(palette::ACCENT_CYAN_HOVER))
                                                .border_color(rgb(palette::ACCENT_CYAN))
                                        } else {
                                            style
                                        }
                                    })
                                    .on_drop(cx.listener(move |this, d: &DragChapter, _, cx| {
                                        this.reorder_chapter(
                                            d.course_idx,
                                            c_idx,
                                            d.chapter_idx,
                                            ch_idx,
                                            cx,
                                        );
                                    }))
                                    .on_drop(cx.listener(move |this, d: &DragLesson, _, cx| {
                                        this.move_lesson(
                                            d.course_idx,
                                            d.chapter_idx,
                                            d.lesson_idx,
                                            c_idx,
                                            ch_idx,
                                            None,
                                            cx,
                                        );
                                    }))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.select(
                                            Selection::Chapter {
                                                course_idx: c_idx,
                                                chapter_idx: ch_idx,
                                            },
                                            cx,
                                        );
                                    }))
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap_1p5()
                                    .child(grip_handle())
                                    .child(
                                        div()
                                            .min_w_0()
                                            .flex_1()
                                            .truncate()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(if ch_sel {
                                                palette::ACCENT_PURPLE
                                            } else {
                                                palette::TEXT_TYPED
                                            }))
                                            .child(ch_label),
                                    )
                                    .child(
                                        div()
                                            .absolute()
                                            .right_1()
                                            .top_0()
                                            .bottom_0()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap_0p5()
                                            .px_0p5()
                                            .rounded_md()
                                            .bg(rgb(if ch_sel {
                                                0x28213e
                                            } else {
                                                palette::BG_BUTTON
                                            }))
                                            .invisible()
                                            .group_hover(ch_group, |s| s.visible())
                                            .child(
                                                Button::new(add_lesson_id)
                                                    .ghost()
                                                    .xsmall()
                                                    .icon(IconName::Plus)
                                                    .tooltip("Add lesson")
                                                    .on_click(cx.listener(
                                                        move |this, _, _, cx| {
                                                            cx.stop_propagation();
                                                            this.add_lesson(c_idx, ch_idx, cx);
                                                        },
                                                    )),
                                            )
                                            .child(
                                                Button::new(ch_del_id)
                                                    .ghost()
                                                    .xsmall()
                                                    .icon(IconName::Close)
                                                    .tooltip("Delete chapter")
                                                    .on_click(cx.listener(
                                                        move |this, _, window, cx| {
                                                            cx.stop_propagation();
                                                            this.confirm_delete_chapter(
                                                                c_idx, ch_idx, window, cx,
                                                            );
                                                        },
                                                    )),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .ml_2()
                                    .pl_1p5()
                                    .border_l_1()
                                    .border_color(rgb(palette::BORDER_SUBTLE))
                                    .flex()
                                    .flex_col()
                                    .gap_0p5()
                                    .when(lesson_rows.is_empty(), |col| {
                                        let empty_id: SharedString =
                                            format!("st-empty-{c_idx}-{ch_idx}").into();
                                        col.child(
                                            div()
                                                .id(empty_id)
                                                .px_2()
                                                .py_0p5()
                                                .rounded_md()
                                                .border_t_2()
                                                .border_b_2()
                                                .border_color(rgba(0x00000000))
                                                .can_drop(move |any, _, _| {
                                                    any.downcast_ref::<DragLesson>().is_some_and(
                                                        |d| {
                                                            d.course_idx == c_idx
                                                                && d.chapter_idx != ch_idx
                                                        },
                                                    )
                                                })
                                                .drag_over::<DragLesson>(move |style, d, _, _| {
                                                    if d.course_idx == c_idx
                                                        && d.chapter_idx != ch_idx
                                                    {
                                                        style
                                                            .bg(rgba(palette::ACCENT_CYAN_HOVER))
                                                            .border_color(rgb(palette::ACCENT_CYAN))
                                                    } else {
                                                        style
                                                    }
                                                })
                                                .on_drop(cx.listener(
                                                    move |this, d: &DragLesson, _, cx| {
                                                        this.move_lesson(
                                                            d.course_idx,
                                                            d.chapter_idx,
                                                            d.lesson_idx,
                                                            c_idx,
                                                            ch_idx,
                                                            None,
                                                            cx,
                                                        );
                                                    },
                                                ))
                                                .text_xs()
                                                .text_color(rgb(palette::TEXT_DIM))
                                                .child("No lessons yet — hover chapter & click +"),
                                        )
                                    })
                                    .children(lesson_rows),
                            ),
                    );
                }
            }

            let settings_btn = Button::new(settings_id)
                .xsmall()
                .icon(IconName::Settings)
                .label("Settings")
                .flex_1()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.select(Selection::CourseSettings(c_idx), cx);
                }));
            let settings_btn = if is_course_sel {
                settings_btn.primary()
            } else {
                settings_btn.secondary()
            };

            let gloss_btn = Button::new(gloss_id)
                .xsmall()
                .icon(IconName::BookOpen)
                .label(format!("Glossary ({})", course.bundle.glossary.len()))
                .flex_1()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.select(Selection::CourseGlossary(c_idx), cx);
                }));
            let gloss_btn = if is_gloss_sel {
                gloss_btn.primary()
            } else {
                gloss_btn.secondary()
            };

            course_rows.push(
                div()
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .p_2()
                    .rounded_lg()
                    .bg(rgb(0x111622))
                    .border_1()
                    .border_color(rgb(if is_dirty {
                        palette::ACCENT_AMBER
                    } else {
                        palette::BORDER_SUBTLE
                    }))
                    .child(
                        div()
                            .id(toggle_id)
                            .cursor_pointer()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap_1()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if !this.expanded_courses.remove(&c_idx) {
                                    this.expanded_courses.insert(c_idx);
                                }
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .min_w_0()
                                    .flex_1()
                                    .gap_1p5()
                                    .child(
                                        Icon::new(if expanded {
                                            IconName::ChevronDown
                                        } else {
                                            IconName::ChevronRight
                                        })
                                        .xsmall()
                                        .text_color(rgb(palette::TEXT_DIM)),
                                    )
                                    .child(
                                        div()
                                            .min_w_0()
                                            .flex_1()
                                            .truncate()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(course.bundle.accent_color))
                                            .child(course.bundle.title.clone()),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .flex_shrink_0()
                                    .gap_1()
                                    .child(if course.published {
                                        Tag::success().outline().small().child("LIVE")
                                    } else {
                                        Tag::warning().outline().small().child("DRAFT")
                                    })
                                    .child(
                                        Button::new(del_course_id)
                                            .ghost()
                                            .xsmall()
                                            .icon(IconName::Close)
                                            .tooltip("Delete course")
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                cx.stop_propagation();
                                                this.confirm_delete_course(c_idx, window, cx);
                                            })),
                                    ),
                            ),
                    )
                    .when(expanded, |col| {
                        col.child(
                            div()
                                .flex()
                                .flex_row()
                                .gap_1()
                                .child(settings_btn)
                                .child(gloss_btn),
                        )
                        .children(chapter_rows)
                        .child(
                            Button::new(add_chapter_id)
                                .secondary()
                                .xsmall()
                                .icon(IconName::Plus)
                                .label("Add Chapter")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.add_chapter(c_idx, cx);
                                })),
                        )
                    }),
            );
        }

        let ws_display = self.workspace_root.display().to_string();

        div()
            .id("studio-tree")
            .size_full()
            .p_3()
            .rounded_xl()
            .bg(rgb(palette::BG_CARD))
            .border_1()
            .border_color(rgb(palette::BORDER_SUBTLE))
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .pb_2()
                    .border_b_1()
                    .border_color(rgb(palette::BORDER_SUBTLE))
                    .flex_shrink_0()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette::TEXT_MUTED))
                                    .child(format!("COURSES ({})", self.courses.len())),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(palette::TEXT_DIM))
                                    .child("Drag rows to reorder"),
                            ),
                    )
                    .child(
                        Button::new("st-new-course-btn")
                            .success()
                            .xsmall()
                            .icon(IconName::Plus)
                            .label("Course")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.add_course(cx);
                            })),
                    ),
            )
            .child(
                div()
                    .id("studio-tree-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scrollbar()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .when(self.courses.is_empty(), |col| {
                        col.child(
                            div()
                                .p_3()
                                .rounded_lg()
                                .bg(rgb(0x111622))
                                .border_1()
                                .border_color(rgb(palette::BORDER_SUBTLE))
                                .text_xs()
                                .text_color(rgb(palette::TEXT_DIM))
                                .child("No courses found. Click + Course or Pull Live Catalog."),
                        )
                    })
                    .children(course_rows),
            )
            .child(
                div()
                    .pt_2()
                    .border_t_1()
                    .border_color(rgb(palette::BORDER_SUBTLE))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap_1p5()
                    .flex_shrink_0()
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette::TEXT_DIM))
                                    .child("WORKSPACE"),
                            )
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .text_xs()
                                    .text_color(rgb(palette::TEXT_MUTED))
                                    .child(ws_display.clone()),
                            ),
                    )
                    .child(
                        Button::new("st-workspace-btn")
                            .secondary()
                            .xsmall()
                            .icon(IconName::Folder)
                            .label("Change")
                            .tooltip(ws_display)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_workspace_dialog(window, cx);
                            })),
                    ),
            )
    }
}
