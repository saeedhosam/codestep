use crate::{Selection, StudioApp};
use codestep::glossary::palette;
use gpui::{Context, FontWeight, IntoElement, SharedString, div, prelude::*, rgb, rgba};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::scroll::ScrollableElement as _;
use gpui_component::tag::Tag;
use gpui_component::{Icon, IconName, Sizable as _};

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
            let add_season_id: SharedString = format!("st-add-season-{c_idx}").into();
            let del_course_id: SharedString = format!("st-del-course-{c_idx}").into();
            let is_dirty = self.dirty_courses.contains(&course.bundle.slug);

            let mut season_rows = Vec::new();
            if expanded {
                for (s_idx, season) in course.bundle.seasons.iter().enumerate() {
                    let s_sel = self.selection
                        == Some(Selection::Season {
                            course_idx: c_idx,
                            season_idx: s_idx,
                        });
                    let s_row_id: SharedString = format!("st-s-{c_idx}-{s_idx}").into();
                    let s_up_id: SharedString = format!("st-sup-{c_idx}-{s_idx}").into();
                    let s_dn_id: SharedString = format!("st-sdn-{c_idx}-{s_idx}").into();
                    let s_del_id: SharedString = format!("st-sdel-{c_idx}-{s_idx}").into();
                    let add_ep_id: SharedString = format!("st-addep-{c_idx}-{s_idx}").into();

                    let mut ep_rows = Vec::new();
                    for (e_idx, ep) in season.episodes.iter().enumerate() {
                        let e_sel = self.selection
                            == Some(Selection::Episode {
                                course_idx: c_idx,
                                season_idx: s_idx,
                                ep_idx: e_idx,
                            });
                        let e_id: SharedString = format!("st-e-{c_idx}-{s_idx}-{e_idx}").into();
                        let e_up: SharedString = format!("st-eup-{c_idx}-{s_idx}-{e_idx}").into();
                        let e_dn: SharedString = format!("st-edn-{c_idx}-{s_idx}-{e_idx}").into();
                        let e_del: SharedString = format!("st-edel-{c_idx}-{s_idx}-{e_idx}").into();

                        ep_rows.push(
                            div()
                                .id(e_id)
                                .pl_2()
                                .pr_1()
                                .py_0p5()
                                .rounded_md()
                                .cursor_pointer()
                                .bg(if e_sel {
                                    rgba(palette::ACCENT_CYAN_HOVER)
                                } else {
                                    rgba(0x00000000)
                                })
                                .border_l_2()
                                .border_color(if e_sel {
                                    rgb(palette::ACCENT_CYAN)
                                } else {
                                    rgba(0x00000000)
                                })
                                .hover(|s| if e_sel { s } else { s.bg(rgba(0xffffff08)) })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.select(
                                        Selection::Episode {
                                            course_idx: c_idx,
                                            season_idx: s_idx,
                                            ep_idx: e_idx,
                                        },
                                        cx,
                                    );
                                }))
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap_1()
                                .child(
                                    div()
                                        .min_w_0()
                                        .flex_1()
                                        .truncate()
                                        .text_xs()
                                        .text_color(rgb(if e_sel {
                                            palette::TEXT_TYPED
                                        } else {
                                            palette::TEXT_MUTED
                                        }))
                                        .child(format!("E{} · {}", ep.number, ep.title)),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .flex_shrink_0()
                                        .gap_0p5()
                                        .child(
                                            Button::new(e_up)
                                                .ghost()
                                                .xsmall()
                                                .icon(IconName::ArrowUp)
                                                .tooltip("Move episode up")
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    cx.stop_propagation();
                                                    this.move_episode(c_idx, s_idx, e_idx, -1, cx);
                                                })),
                                        )
                                        .child(
                                            Button::new(e_dn)
                                                .ghost()
                                                .xsmall()
                                                .icon(IconName::ArrowDown)
                                                .tooltip("Move episode down")
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    cx.stop_propagation();
                                                    this.move_episode(c_idx, s_idx, e_idx, 1, cx);
                                                })),
                                        )
                                        .child(
                                            Button::new(e_del)
                                                .ghost()
                                                .xsmall()
                                                .icon(IconName::Close)
                                                .tooltip("Delete episode")
                                                .on_click(cx.listener(
                                                    move |this, _, window, cx| {
                                                        cx.stop_propagation();
                                                        this.confirm_delete_episode(
                                                            c_idx, s_idx, e_idx, window, cx,
                                                        );
                                                    },
                                                )),
                                        ),
                                ),
                        );
                    }

                    season_rows.push(
                        div()
                            .flex()
                            .flex_col()
                            .gap_0p5()
                            .child(
                                div()
                                    .id(s_row_id)
                                    .px_2()
                                    .py_0p5()
                                    .rounded_md()
                                    .cursor_pointer()
                                    .bg(if s_sel {
                                        rgba(0xc084fc22)
                                    } else {
                                        rgb(palette::BG_BUTTON)
                                    })
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.select(
                                            Selection::Season {
                                                course_idx: c_idx,
                                                season_idx: s_idx,
                                            },
                                            cx,
                                        );
                                    }))
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .gap_1()
                                    .child(
                                        div()
                                            .min_w_0()
                                            .flex_1()
                                            .truncate()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(if s_sel {
                                                palette::ACCENT_PURPLE
                                            } else {
                                                palette::TEXT_TYPED
                                            }))
                                            .child(format!(
                                                "S{} · {}",
                                                season.number, season.title
                                            )),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .flex_shrink_0()
                                            .gap_0p5()
                                            .child(
                                                Button::new(s_up_id)
                                                    .ghost()
                                                    .xsmall()
                                                    .icon(IconName::ArrowUp)
                                                    .tooltip("Move season up")
                                                    .on_click(cx.listener(
                                                        move |this, _, _, cx| {
                                                            cx.stop_propagation();
                                                            this.move_season(c_idx, s_idx, -1, cx);
                                                        },
                                                    )),
                                            )
                                            .child(
                                                Button::new(s_dn_id)
                                                    .ghost()
                                                    .xsmall()
                                                    .icon(IconName::ArrowDown)
                                                    .tooltip("Move season down")
                                                    .on_click(cx.listener(
                                                        move |this, _, _, cx| {
                                                            cx.stop_propagation();
                                                            this.move_season(c_idx, s_idx, 1, cx);
                                                        },
                                                    )),
                                            )
                                            .child(
                                                Button::new(add_ep_id)
                                                    .ghost()
                                                    .xsmall()
                                                    .icon(IconName::Plus)
                                                    .tooltip("Add episode")
                                                    .on_click(cx.listener(
                                                        move |this, _, _, cx| {
                                                            cx.stop_propagation();
                                                            this.add_episode(c_idx, s_idx, cx);
                                                        },
                                                    )),
                                            )
                                            .child(
                                                Button::new(s_del_id)
                                                    .ghost()
                                                    .xsmall()
                                                    .icon(IconName::Close)
                                                    .tooltip("Delete season")
                                                    .on_click(cx.listener(
                                                        move |this, _, window, cx| {
                                                            cx.stop_propagation();
                                                            this.confirm_delete_season(
                                                                c_idx, s_idx, window, cx,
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
                                    .children(ep_rows),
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
                        .children(season_rows)
                        .child(
                            Button::new(add_season_id)
                                .secondary()
                                .xsmall()
                                .icon(IconName::Plus)
                                .label("Add Season")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.add_season(c_idx, cx);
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
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette::TEXT_MUTED))
                            .child(format!("COURSES ({})", self.courses.len())),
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
