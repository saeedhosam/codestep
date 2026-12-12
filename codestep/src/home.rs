use crate::CodeStepApp;
use crate::chrome;
use crate::courses::{CourseSummary, bundled_course_version};
use crate::curriculum::CourseBundle;
use crate::layout::LayoutMetrics;
use gpui::{Context, FontWeight, IntoElement, SharedString, div, prelude::*, px, rgb, rgba, svg};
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
        let app_colors = self.app_palette();
        let content_w = (metrics.vp_w - metrics.root_pad * 2.0).max(320.0);
        let available_at_default_scale = content_w / self.app_scale();
        let cols: usize = if available_at_default_scale >= 1480.0 {
            4
        } else if available_at_default_scale >= 760.0 {
            2
        } else {
            1
        };
        let gap = 14.0 * self.app_scale();
        let card_w = ((content_w - gap * (cols as f32 - 1.0)) / cols as f32).floor();

        let status_tag = if self.catalog_loading {
            Some(Tag::warning().outline().small().child("Syncing..."))
        } else if self.catalog_error.is_some() {
            Some(Tag::danger().outline().small().child("Offline"))
        } else {
            None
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
            .filter(|summary| {
                !self
                    .installed_courses
                    .iter()
                    .any(|c| c.slug == summary.slug)
            })
            .map(|summary| self.render_catalog_course_card(summary, card_w, cx))
            .collect();
        let show_catalog_section =
            !catalog_cards.is_empty() || self.catalog_loading || self.catalog_error.is_some();

        div()
            .id("home-root")
            .flex()
            .flex_col()
            .size_full()
            .p(px(metrics.root_pad))
            .gap(px(metrics.root_gap))
            .bg(rgb(app_colors.canvas))
            .text_color(rgb(app_colors.text))
            .font_family(".SystemUIFont")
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
                    .border_color(rgb(app_colors.line))
                    .flex_shrink_0()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_0p5()
                            .child(
                                div()
                                    .flex()
                                    .items_baseline()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_base()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(app_colors.accent))
                                            .font_family(self.code_font_family)
                                            .text_xl()
                                            .child(chrome::PROMPT_TITLE),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .whitespace_nowrap()
                                            .text_color(rgb(app_colors.muted))
                                            .child(concat!("v", env!("CARGO_PKG_VERSION"))),
                                    ),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(app_colors.muted))
                                    .child(
                                        "Write Rust, run it locally, and test your understanding.",
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .when_some(status_tag, |row, tag| row.child(tag))
                            .child(self.render_settings_button(cx))
                            .child(
                                Button::new("home-refresh-btn")
                                    .ghost()
                                    .small()
                                    .icon(IconName::RefreshCw)
                                    .loading(self.catalog_loading)
                                    .tooltip("Refresh Catalog")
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
                    .child(self.render_rust_setup(cx))
                    .when_some(continue_course, |body, course| {
                        let slug = course.slug.clone();
                        let (done_lessons, total_lessons) = self.course_lesson_progress(course);
                        body.child(
                            div()
                                .p_4()
                                .bg(rgb(app_colors.panel))
                                .border_1()
                                .border_color(rgb(app_colors.accent))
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
                                                .text_color(rgb(app_colors.accent))
                                                .child("CONTINUE LEARNING"),
                                        )
                                        .child(
                                            div()
                                                .text_base()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(rgb(app_colors.text))
                                                .child(course.title.clone()),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(rgb(app_colors.muted))
                                                .child(format!(
                                                    "{done_lessons} / {total_lessons} activities completed · {}",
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
                    .children(self.render_progress_warning("home-progress-warning"))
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
                                        .text_color(rgb(app_colors.muted))
                                        .child("RECOMMENDED ORDER   /   Start anywhere"),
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
                    .children(self.workshop_banner(cx))
                    .when(show_catalog_section, |body| {
                        let catalog_count = catalog_cards.len();
                        body.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_2p5()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(app_colors.muted))
                                        .child(format!("COURSE CATALOG ({catalog_count})")),
                                )
                                .when(self.catalog_loading && catalog_cards.is_empty(), |sec| {
                                    sec.child(
                                        div()
                                            .p_5()
                                            .bg(rgb(app_colors.panel))
                                            .border_1()
                                            .border_color(rgb(app_colors.line))
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap_2()
                                            .text_xs()
                                            .text_color(rgb(app_colors.muted))
                                            .child(Spinner::new().small())
                                            .child("Loading courses from Supabase..."),
                                    )
                                })
                                .when(!self.catalog_loading && catalog_cards.is_empty(), |sec| {
                                    sec.child(
                                        div()
                                            .p_5()
                                            .bg(rgb(app_colors.panel))
                                            .border_1()
                                            .border_color(rgb(app_colors.line))
                                            .text_xs()
                                            .text_color(rgb(app_colors.muted))
                                            .child(
                                                "No remote courses loaded yet. Check your connection and click Refresh.",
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
                        )
                    }),
            )
    }

    fn render_installed_course_card(
        &self,
        course: &CourseBundle,
        card_w: f32,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let app_colors = self.app_palette();
        let discoveries = crate::tutor::recall::discoveries(course, &self.all_progress);
        let count = if discoveries == 1 {
            "1 discovery".to_owned()
        } else {
            format!("{discoveries} discoveries")
        };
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
        let bundled_version = bundled_course_version(&course.slug);
        let can_remove = bundled_version.is_none_or(|v| course.version > v);
        let is_downloading = self.downloading_slugs.contains(&course.slug);

        let art: Option<(&str, u32, &[u8])> = match course.slug.as_str() {
            "rust-the-book" => Some((
                "THE WORKSHOP",
                app_colors.warning,
                include_bytes!("lesson_illustration/workshop.svg"),
            )),
            "gpui-fundamentals" => Some((
                "THE DASHBOARD",
                app_colors.info,
                include_bytes!("home/dashboard.svg"),
            )),
            "wgpu-graphics" => Some((
                "THE OBSERVATORY",
                app_colors.accent,
                include_bytes!("home/observatory.svg"),
            )),
            "line-ledger" => Some((
                "THE EXPEDITION",
                app_colors.success,
                include_bytes!("home/expedition.svg"),
            )),
            _ => None,
        };
        let accent = art.map_or(app_colors.accent, |(_, color, _)| color);
        let open_id: SharedString = format!("open-course-{}", course.slug).into();
        let update_id: SharedString = format!("update-course-{}", course.slug).into();
        let del_id: SharedString = format!("delete-course-{}", course.slug).into();
        let prog_id: SharedString = format!("prog-course-{}", course.slug).into();

        let header = art.map(|(name, color, data)| {
            let step = crate::courses::path_step(&course.slug).unwrap_or_default();
            let chapters = course.chapters.len();
            let length = if chapters == 1 {
                "1 chapter".to_owned()
            } else {
                format!("{chapters} chapters")
            };
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .rounded_md()
                .px_3()
                .py_1()
                .bg(rgba((color << 8) | 0x10))
                .child(
                    div()
                        .flex_1()
                        .text_xs()
                        .text_color(rgb(color))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(format!("{step:02}   /   {name}"))
                        .child(div().mt_1().text_color(rgb(app_colors.muted)).child(length)),
                )
                .child(
                    svg()
                        .data(data)
                        .text_color(rgb(color))
                        .w(px(144. * self.app_scale()))
                        .h(px(72. * self.app_scale())),
                )
        });
        let controls = div()
            .flex()
            .flex_row()
            .flex_wrap()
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
                    .when(can_remove, |row| row.child(
                        Button::new(del_id)
                            .ghost()
                            .small()
                            .label(if bundled_version.is_some() {
                                "Use bundled version"
                            } else {
                                "Remove"
                            })
                            .on_click(cx.listener(move |_, _, window, cx| {
                                let entity = cx.entity().downgrade();
                                let slug = slug_remove.clone();
                                let title = course_title.clone();
                                window.open_alert_dialog(cx, move |alert, _, _| {
                                    let entity = entity.clone();
                                    let slug = slug.clone();
                                    alert
                                        .confirm()
                                        .title(if bundled_version.is_some() {
                                            format!("Use the bundled version of \"{title}\"?")
                                        } else {
                                            format!("Remove \"{title}\"?")
                                        })
                                        .description(if bundled_version.is_some() {
                                            "Removes the downloaded copy. The bundled lessons remain available and your saved progress is kept."
                                        } else {
                                            "Removes the local offline copy. Your saved progress is kept and you can re-download anytime."
                                        })
                                        .on_ok(move |_, _, cx| {
                                            let _ = entity.update(cx, |this, cx| {
                                                this.remove_installed_course(&slug, cx);
                                            });
                                            true
                                        })
                                });
                            })),
                    )),
            );
        let progress = div()
            .flex()
            .flex_col()
            .gap_1()
            .pt_1()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_xs()
                    .text_color(rgb(app_colors.muted))
                    .child(format!("{done_lessons}/{total_lessons} activities"))
                    .child(format!("{pct}%")),
            )
            .child(
                Progress::new(prog_id)
                    .value(pct as f32)
                    .color(rgb(accent))
                    .small(),
            );
        div()
            .id(SharedString::from(format!(
                "installed-card-{}",
                course.slug
            )))
            .w(px(card_w))
            .p_4()
            .rounded_lg()
            .bg(rgb(app_colors.panel))
            .border_1()
            .border_color(rgb(app_colors.line))
            .hover(|style| style.border_color(rgb(accent)))
            .flex()
            .flex_col()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .children(header)
                    .child(
                        div()
                            .text_base()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(app_colors.text))
                            .child(course.title.clone()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(app_colors.muted))
                            .child(format!(
                                "{}  ·  {} lessons  ·  {count}",
                                course.difficulty,
                                course.total_lessons()
                            )),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(app_colors.muted))
                            .child(course.tagline.clone()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(progress)
                    .child(controls),
            )
            .into_any_element()
    }

    fn render_catalog_course_card(
        &self,
        summary: &CourseSummary,
        card_w: f32,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let app_colors = self.app_palette();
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
            .id(SharedString::from(format!("catalog-card-{}", summary.slug)))
            .hover(|style| style.border_color(rgb(app_colors.accent)))
            .w(px(card_w))
            .p_4()
            .bg(rgb(app_colors.panel))
            .border_1()
            .border_color(rgb(if is_installed {
                app_colors.accent
            } else {
                app_colors.line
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
                            .text_xs()
                            .text_color(rgb(app_colors.muted))
                            .child(format!(
                                "{} · {} · {} ch · {} lessons",
                                summary.language,
                                summary.difficulty,
                                summary.chapter_count,
                                summary.lesson_count
                            )),
                    )
                    .child(
                        div()
                            .text_base()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(app_colors.text))
                            .child(summary.title.clone()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(app_colors.muted))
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
                                app_colors.success
                            } else {
                                app_colors.muted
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
