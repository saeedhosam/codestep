use crate::GhostProtoApp;
use crate::curriculum::SEASONS;
use crate::glossary::palette;
use crate::shortcuts::render_shortcut;
use gpui::{
    Context, FontWeight, IntoElement, MouseButton, SharedString, deferred, div, prelude::*, px,
    rgb, rgba,
};

impl GhostProtoApp {
    pub(crate) fn render_topbar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let season = self.current_season();
        let ep = self.current_episode();
        let (typed_len, total, _errors, accuracy, done) = self.stats();
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .pb_3()
            .border_b_1()
            .border_color(rgb(palette::BORDER_SUBTLE))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .id("sidebar-toggle-btn")
                            .px_2p5()
                            .py_1()
                            .rounded_md()
                            .bg(rgb(palette::BG_BUTTON))
                            .border_1()
                            .border_color(rgb(if self.sidebar_open {
                                palette::ACCENT_CYAN
                            } else {
                                palette::BORDER_BUTTON
                            }))
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(if self.sidebar_open {
                                palette::ACCENT_CYAN
                            } else {
                                palette::TEXT_MUTED
                            }))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.sidebar_open = !this.sidebar_open;
                                window.focus(&this.focus_handle, cx);
                                cx.notify();
                            }))
                            .child("Files"),
                    )
                    .child(
                        div()
                            .relative()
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
                                    .cursor_pointer()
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
                                        "S{} · E{} — {} ▾",
                                        season.number, ep.number, ep.title
                                    )),
                            )
                            .when(self.selector_open, |el| {
                                el.child(self.render_selector_dropdown(cx))
                            }),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(palette::TEXT_MUTED))
                            .child(ep.subtitle),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(palette::TEXT_DIM))
                            .child(format!("{typed_len}/{total} chars · {accuracy}% acc")),
                    )
                    .when(done, |el| {
                        el.child(
                            div()
                                .px_2()
                                .py_0p5()
                                .rounded_sm()
                                .bg(rgba(palette::ACCENT_EMERALD_SOFT))
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(palette::ACCENT_EMERALD))
                                .child("COMPLETE"),
                        )
                    }),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .id("lore-toggle-btn")
                            .px_2p5()
                            .py_1()
                            .rounded_md()
                            .bg(rgb(palette::BG_BUTTON))
                            .border_1()
                            .border_color(rgb(if self.lore_open {
                                palette::ACCENT_PURPLE
                            } else {
                                palette::BORDER_BUTTON
                            }))
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(if self.lore_open {
                                palette::ACCENT_PURPLE
                            } else {
                                palette::TEXT_MUTED
                            }))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.lore_open = !this.lore_open;
                                window.focus(&this.focus_handle, cx);
                                cx.notify();
                            }))
                            .child("Lore"),
                    )
                    .when(done, |el| {
                        el.when_some(self.next_episode_target(), |el, (ns, ne, label)| {
                            el.child(
                                div()
                                    .id("next-ep-btn")
                                    .px_2p5()
                                    .py_1()
                                    .rounded_md()
                                    .bg(rgba(palette::ACCENT_CYAN_SOFT))
                                    .border_1()
                                    .border_color(rgb(palette::ACCENT_CYAN))
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette::ACCENT_CYAN))
                                    .cursor_pointer()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap_1p5()
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.select_episode(ns, ne, window, cx);
                                    }))
                                    .child(label)
                                    .child(render_shortcut(&["⌃", "."], palette::ACCENT_CYAN)),
                            )
                        })
                    })
                    .child(
                        div()
                            .id("run-btn")
                            .px_2p5()
                            .py_1()
                            .rounded_md()
                            .bg(rgba(palette::ACCENT_EMERALD_SOFT))
                            .border_1()
                            .border_color(rgb(palette::ACCENT_EMERALD))
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette::ACCENT_EMERALD))
                            .cursor_pointer()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_1p5()
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.trigger_run(window, cx);
                            }))
                            .child("Run")
                            .child(render_shortcut(&["⌃", "↵"], palette::ACCENT_EMERALD)),
                    ),
            )
    }

    pub(crate) fn render_selector_dropdown(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut season_blocks = Vec::new();

        for (season_idx, season) in SEASONS.iter().enumerate() {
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

                    let pct_color = if pct == 100 {
                        palette::ACCENT_EMERALD
                    } else if is_selected || pct > 0 {
                        palette::ACCENT_CYAN
                    } else {
                        palette::TEXT_DIM
                    };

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
                                            .child(ep.number),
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
                                            .child(ep.title),
                                    ),
                            )
                            .child(
                                div()
                                    .px_1p5()
                                    .py_0p5()
                                    .rounded_sm()
                                    .bg(rgba(if pct == 100 {
                                        palette::ACCENT_EMERALD_SOFT
                                    } else {
                                        palette::ACCENT_CYAN_HOVER
                                    }))
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(pct_color))
                                    .child(format!("{pct}%")),
                            ),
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
                                div()
                                    .text_xs()
                                    .text_color(rgb(palette::TEXT_DIM))
                                    .child(if is_expanded { "▾" } else { "▸" }),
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
                        .w(px(380.0))
                        .max_h(px(460.0))
                        .p_3()
                        .rounded_xl()
                        .bg(rgba(palette::BG_POPUP))
                        .border_1()
                        .border_color(rgb(palette::ACCENT_CYAN))
                        .shadow_lg()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .overflow_y_scroll()
                        .children(season_blocks),
                )
                .with_priority(8),
            )
    }
}
