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
        let season = self.current_season();
        let ep = self.current_episode();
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
                                    .id("episode-selector-pill")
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
                                            this.expanded_season = Some(this.selected_season);
                                        }
                                        window.focus(&this.focus_handle, cx);
                                        cx.notify();
                                    }))
                                    .child(format!(
                                        "S{} · E{} — {}",
                                        season.number, ep.number, ep.title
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
                                .child(ep.subtitle.clone()),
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
                        el.when_some(self.next_episode_target(), |el, (ns, ne, label)| {
                            el.child(
                                Button::new("next-ep-btn")
                                    .primary()
                                    .small()
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.select_episode(ns, ne, window, cx);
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
        let mut season_blocks = Vec::new();
        let seasons = &self.active_course().seasons;

        for (season_idx, season) in seasons.iter().enumerate() {
            let is_expanded = self.expanded_season == Some(season_idx);
            let is_current_season = self.selected_season == season_idx;
            let season_id: SharedString = format!("season-hdr-{}", season.number).into();

            let mut ep_rows = Vec::new();
            if is_expanded {
                for (ep_idx, ep) in season.episodes.iter().enumerate() {
                    let is_selected =
                        season_idx == self.selected_season && ep_idx == self.selected_episode;
                    let pct = self.ep_completion_pct(ep);
                    let row_id: SharedString = format!("dd-{}", ep.id).into();

                    ep_rows.push(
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
                                this.select_episode(season_idx, ep_idx, window, cx);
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
                                            .child(ep.number.clone()),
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
                                            .child(ep.title.clone()),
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

            season_blocks.push(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .id(season_id)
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
                                if this.expanded_season == Some(season_idx) {
                                    this.expanded_season = None;
                                } else {
                                    this.expanded_season = Some(season_idx);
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
                                    .text_color(rgb(if is_current_season {
                                        palette::ACCENT_CYAN
                                    } else {
                                        palette::TEXT_MUTED
                                    }))
                                    .child(format!(
                                        "SEASON {} · {}",
                                        season.number,
                                        season.title.to_uppercase()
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
                    .children(ep_rows),
            );
        }

        div()
            .absolute()
            .top_full()
            .left_0()
            .mt_2()
            .child(
                deferred(
                    div()
                        .id("episode-selector-dropdown")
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
                        .children(season_blocks),
                )
                .with_priority(8),
            )
    }
}
