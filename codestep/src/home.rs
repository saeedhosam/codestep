use crate::CodeStepApp;
use crate::courses::CourseSummary;
use crate::curriculum::CourseBundle;
use crate::glossary::palette;
use crate::layout::LayoutMetrics;
use gpui::{Context, FontWeight, IntoElement, SharedString, div, prelude::*, px, rgb};
use gpui_component::alert::Alert;
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::progress::Progress;
use gpui_component::scroll::ScrollableElement as _;
use gpui_component::spinner::Spinner;
use gpui_component::tag::Tag;
use gpui_component::{IconName, Sizable as _, WindowExt as _};

impl CodeStepApp {
    pub(crate) fn render_home(
        &self,
        metrics: &LayoutMetrics,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let content_w = (metrics.vp_w - metrics.root_pad * 2.0).max(320.0);
        let cols: usize = if content_w >= 1260.0 {
            3
        } else if content_w >= 760.0 {
            2
        } else {
            1
        };
        let gap = 14.0_f32;
        let card_w = ((content_w - gap * (cols as f32 - 1.0)) / cols as f32).floor();

        let status_tag = if self.catalog_loading {
            Tag::warning().outline().small().child("SYNCING")
        } else if self.catalog_error.is_some() {
            Tag::danger().outline().small().child("OFFLINE")
        } else {
            Tag::success().outline().small().child("SUPABASE LIVE")
        };

        let continue_course: Option<&CourseBundle> = self
            .all_progress
            .last_course
            .as_deref()
            .and_then(|slug| self.installed_courses.iter().find(|c| c.slug == slug));

        let installed_cards: Vec<gpui::AnyElement> = self
            .installed_courses
            .iter()
            .map(|course| self.render_installed_course_card(course, card_w, cx))
            .collect();

        let catalog_cards: Vec<gpui::AnyElement> = self
            .remote_catalog
            .iter()
            .map(|summary| self.render_catalog_course_card(summary, card_w, cx))
            .collect();

        div()
            .id("home-root")
            .flex()
            .flex_col()
            .size_full()
            .p(px(metrics.root_pad))
            .gap(px(metrics.root_gap))
            .bg(rgb(palette::BG_WINDOW))
            .text_color(rgb(palette::TEXT_TYPED))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .pb_3()
                    .border_b_1()
                    .border_color(rgb(palette::BORDER_SUBTLE))
                    .flex_shrink_0()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_3()
                            .child(Tag::primary().outline().child("CodeStep"))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(palette::TEXT_TYPED))
                                            .child("Interactive Coding Courses"),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(palette::TEXT_DIM))
                                            .child(
                                                "Download any course for offline practice and real compiler feedback",
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(status_tag)
                            .child(
                                Button::new("home-refresh-btn")
                                    .secondary()
                                    .small()
                                    .icon(IconName::RefreshCw)
                                    .loading(self.catalog_loading)
                                    .label("Refresh Catalog")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.refresh_catalog(cx);
                                    })),
                            ),
                    ),
            )
            .child(
                div()
                    .id("home-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scrollbar()
                    .flex()
                    .flex_col()
                    .gap_5()
                    .when_some(continue_course, |body, course| {
                        let slug = course.slug.clone();
                        let (done_lessons, total_lessons) = self.course_lesson_progress(course);
                        body.child(
                            div()
                                .p_4()
                                .rounded_xl()
                                .bg(rgb(palette::BG_CARD))
                                .border_1()
                                .border_color(rgb(course.accent_color))
                                .flex()
                                .flex_row()
                                .flex_wrap()
                                .items_center()
                                .justify_between()
                                .gap_3()
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .min_w_0()
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(rgb(course.accent_color))
                                                .child("CONTINUE LEARNING"),
                                        )
                                        .child(
                                            div()
                                                .text_base()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(rgb(palette::TEXT_TYPED))
                                                .child(course.title.clone()),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(rgb(palette::TEXT_MUTED))
                                                .child(format!(
                                                    "{done_lessons} / {total_lessons} lessons completed · {}",
                                                    course.tagline
                                                )),
                                        ),
                                )
                                .child(
                                    Button::new("home-continue-btn")
                                        .primary()
                                        .small()
                                        .icon(IconName::ArrowRight)
                                        .label("Resume Course")
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.open_course(&slug, window, cx);
                                        })),
                                ),
                        )
                    })
                    .when_some(self.catalog_error.clone(), |body, err| {
                        body.child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .child(Alert::error("home-catalog-err", err).small()),
                                )
                                .child(
                                    Button::new("home-retry-btn")
                                        .secondary()
                                        .small()
                                        .icon(IconName::RefreshCw)
                                        .label("Retry")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.refresh_catalog(cx);
                                        })),
                                ),
                        )
                    })
                    .when(!installed_cards.is_empty(), |body| {
                        body.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_2p5()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(palette::TEXT_MUTED))
                                        .child(format!(
                                            "DOWNLOADED COURSES ({})",
                                            self.installed_courses.len()
                                        )),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .flex_wrap()
                                        .gap(px(gap))
                                        .children(installed_cards),
                                ),
                        )
                    })
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2p5()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette::TEXT_MUTED))
                                    .child(format!(
                                        "COURSE CATALOG ({})",
                                        self.remote_catalog.len()
                                    )),
                            )
                            .when(self.catalog_loading && catalog_cards.is_empty(), |sec| {
                                sec.child(
                                    div()
                                        .p_5()
                                        .rounded_xl()
                                        .bg(rgb(palette::BG_CARD))
                                        .border_1()
                                        .border_color(rgb(palette::BORDER_SUBTLE))
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap_2()
                                        .text_xs()
                                        .text_color(rgb(palette::TEXT_MUTED))
                                        .child(Spinner::new().small())
                                        .child("Loading courses from Supabase..."),
                                )
                            })
                            .when(!self.catalog_loading && catalog_cards.is_empty(), |sec| {
                                sec.child(
                                    div()
                                        .p_5()
                                        .rounded_xl()
                                        .bg(rgb(palette::BG_CARD))
                                        .border_1()
                                        .border_color(rgb(palette::BORDER_SUBTLE))
                                        .text_xs()
                                        .text_color(rgb(palette::TEXT_DIM))
                                        .child(
                                            "No remote courses loaded yet. Check your connection and click Refresh Catalog.",
                                        ),
                                )
                            })
                            .when(!catalog_cards.is_empty(), |sec| {
                                sec.child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .flex_wrap()
                                        .gap(px(gap))
                                        .children(catalog_cards),
                                )
                            }),
                    ),
            )
    }

    fn render_installed_course_card(
        &self,
        course: &CourseBundle,
        card_w: f32,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let slug_open = course.slug.clone();
        let slug_update = course.slug.clone();
        let slug_remove = course.slug.clone();
        let course_title = course.title.clone();
        let (done_lessons, total_lessons) = self.course_lesson_progress(course);
        let pct = (done_lessons * 100).checked_div(total_lessons).unwrap_or(0);
        let remote_ver = self
            .remote_catalog
            .iter()
            .find(|s| s.slug == course.slug)
            .map(|s| s.version);
        let has_update = remote_ver.is_some_and(|v| v > course.version);
        let is_downloading = self.downloading_slugs.contains(&course.slug);

        let open_id: SharedString = format!("open-course-{}", course.slug).into();
        let update_id: SharedString = format!("update-course-{}", course.slug).into();
        let del_id: SharedString = format!("delete-course-{}", course.slug).into();
        let prog_id: SharedString = format!("prog-course-{}", course.slug).into();

        div()
            .w(px(card_w))
            .p_4()
            .rounded_xl()
            .bg(rgb(palette::BG_CARD))
            .border_1()
            .border_color(rgb(palette::BORDER_SUBTLE))
            .flex()
            .flex_col()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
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
                                    .gap_1p5()
                                    .child(Tag::info().outline().small().child(course.language.clone()))
                                    .child(Tag::secondary().small().child(course.difficulty.clone())),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(palette::TEXT_DIM))
                                    .child(format!("v{}", course.version)),
                            ),
                    )
                    .child(
                        div()
                            .text_base()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette::TEXT_TYPED))
                            .child(course.title.clone()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(palette::TEXT_MUTED))
                            .child(course.tagline.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .pt_1()
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .text_xs()
                                    .text_color(rgb(palette::TEXT_DIM))
                                    .child(format!("{done_lessons}/{total_lessons} lessons"))
                                    .child(format!("{pct}%")),
                            )
                            .child(
                                Progress::new(prog_id)
                                    .value(pct as f32)
                                    .color(rgb(course.accent_color))
                                    .small(),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .pt_1()
                    .child(
                        Button::new(open_id)
                            .success()
                            .small()
                            .icon(IconName::Play)
                            .label(if done_lessons > 0 {
                                "Continue"
                            } else {
                                "Start"
                            })
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.open_course(&slug_open, window, cx);
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_1p5()
                            .when(has_update, |row| {
                                row.child(
                                    Button::new(update_id)
                                        .primary()
                                        .small()
                                        .loading(is_downloading)
                                        .label(if is_downloading {
                                            "Updating..."
                                        } else {
                                            "Update"
                                        })
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.start_course_download(slug_update.clone(), cx);
                                        })),
                                )
                            })
                            .child(
                                Button::new(del_id)
                                    .ghost()
                                    .small()
                                    .label("Remove")
                                    .on_click(cx.listener(move |_, _, window, cx| {
                                        let entity = cx.entity().downgrade();
                                        let slug = slug_remove.clone();
                                        let title = course_title.clone();
                                        window.open_alert_dialog(cx, move |alert, _, _| {
                                            let entity = entity.clone();
                                            let slug = slug.clone();
                                            alert
                                                .confirm()
                                                .title(format!("Remove \"{title}\"?"))
                                                .description(
                                                    "Removes the local offline copy. Your saved progress is kept and you can re-download anytime.",
                                                )
                                                .on_ok(move |_, _, cx| {
                                                    let _ = entity.update(cx, |this, cx| {
                                                        this.remove_installed_course(&slug, cx);
                                                    });
                                                    true
                                                })
                                        });
                                    })),
                            ),
                    ),
            )
            .into_any_element()
    }

    fn render_catalog_course_card(
        &self,
        summary: &CourseSummary,
        card_w: f32,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let installed = self
            .installed_courses
            .iter()
            .find(|c| c.slug == summary.slug);
        let is_installed = installed.is_some();
        let needs_update = installed.is_some_and(|c| summary.version > c.version);
        let is_downloading = self.downloading_slugs.contains(&summary.slug);

        let slug_action = summary.slug.clone();
        let btn_id: SharedString = format!("catalog-btn-{}", summary.slug).into();
        let action_btn = Button::new(btn_id)
            .small()
            .loading(is_downloading)
            .label(if is_downloading {
                "Downloading..."
            } else if needs_update {
                "Download Update"
            } else if is_installed {
                "Open"
            } else {
                "Download"
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                if is_installed && !needs_update {
                    this.open_course(&slug_action, window, cx);
                } else {
                    this.start_course_download(slug_action.clone(), cx);
                }
            }));
        let action_btn = if is_installed && !needs_update {
            action_btn.success()
        } else {
            action_btn.primary()
        };

        div()
            .w(px(card_w))
            .p_4()
            .rounded_xl()
            .bg(rgb(palette::BG_CARD))
            .border_1()
            .border_color(rgb(if is_installed {
                palette::BORDER_BUTTON
            } else {
                palette::BORDER_SUBTLE
            }))
            .flex()
            .flex_col()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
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
                                    .gap_1p5()
                                    .child(
                                        Tag::info()
                                            .outline()
                                            .small()
                                            .child(summary.language.clone()),
                                    )
                                    .child(
                                        Tag::secondary().small().child(summary.difficulty.clone()),
                                    ),
                            )
                            .child(div().text_xs().text_color(rgb(palette::TEXT_DIM)).child(
                                format!(
                                    "{} chapters · {} lessons",
                                    summary.chapter_count, summary.lesson_count
                                ),
                            )),
                    )
                    .child(
                        div()
                            .text_base()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette::TEXT_TYPED))
                            .child(summary.title.clone()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(palette::TEXT_MUTED))
                            .child(summary.description.clone()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .pt_1()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(if is_installed {
                                palette::ACCENT_EMERALD
                            } else {
                                palette::TEXT_DIM
                            }))
                            .child(if needs_update {
                                format!("Update v{} ready", summary.version)
                            } else if is_installed {
                                "Downloaded".to_string()
                            } else {
                                format!("v{} · Supabase", summary.version)
                            }),
                    )
                    .child(action_btn),
            )
            .into_any_element()
    }
}
