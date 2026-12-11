use super::{PreviewView, bounds_badge, section_header};
use crate::preview::live_props::LayoutDirection;
use gpui::{
    Context, FontWeight, IntoElement, MouseButton, SharedString, div, prelude::*, px, rgb, rgba,
};
use gpui_component::Sizable as _;
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::tag::Tag;

impl PreviewView {
    pub(super) fn render_foundations(
        &mut self,
        lesson_key: &str,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        match lesson_key {
            "g1e01" => self.render_g1e01_boot_shell(cx).into_any_element(),
            "g1e02" => self.render_g1e02_flexbox(cx).into_any_element(),
            "g1e03" => self.render_g1e03_tokens(cx).into_any_element(),
            "g1e04" => self.render_g1e04_conditional_lists(cx).into_any_element(),
            "g2e01" => self.render_g2e01_clicks_notify(cx).into_any_element(),
            "g2e02" => self.render_g2e02_entity_store(cx).into_any_element(),
            "g2e03" => self.render_g2e03_event_emitter(cx).into_any_element(),
            "g2e04" => self.render_g2e04_global_state(cx).into_any_element(),
            _ => self.render_g1e01_boot_shell(cx).into_any_element(),
        }
    }

    fn render_g1e01_boot_shell(&self, _cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let accent = self.live_props.accent_color(colors.info);
        let bg = self.live_props.color_at(1, 0x0B111A);
        let pad = self.live_props.live_padding(16.0).clamp(8.0, 28.0);
        let title = self.live_props.live_heading("Operations Dashboard");
        let body = if self.live_props.has_live_code {
            self.live_props
                .string_literals
                .get(1)
                .cloned()
                .unwrap_or_else(|| "Root View mounted via cx.open_window".to_string())
        } else {
            "Waiting for fn render(...) in editor".to_string()
        };

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_header(
                colors,
                "WINDOW SHELL · impl Render",
                "cx.open_window + root view",
                accent,
            ))
            .child(
                div()
                    .p(px(pad))
                    .rounded_md()
                    .bg(rgb(bg))
                    .border_1()
                    .border_color(if self.show_bounds {
                        rgb(colors.info)
                    } else {
                        rgba((accent << 8) | 0x44)
                    })
                    .when(self.show_bounds, |el| el.border_dashed())
                    .flex()
                    .flex_col()
                    .gap_2()
                    .when(self.show_bounds, |el| {
                        el.child(bounds_badge(
                            colors,
                            format!("Window -> Root View · p:{pad:.0}px"),
                        ))
                    })
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .pb_2()
                            .border_b_1()
                            .border_color(rgba(0xFFFFFF16))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.0))
                                    .child(
                                        div()
                                            .w(px(8.0))
                                            .h(px(8.0))
                                            .rounded_full()
                                            .bg(rgb(0xFF5F56)),
                                    )
                                    .child(
                                        div()
                                            .w(px(8.0))
                                            .h(px(8.0))
                                            .rounded_full()
                                            .bg(rgb(0xFFBD2E)),
                                    )
                                    .child(
                                        div()
                                            .w(px(8.0))
                                            .h(px(8.0))
                                            .rounded_full()
                                            .bg(rgb(0x27C93F)),
                                    ),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(colors.muted))
                                    .child("800 × 600"),
                            ),
                    )
                    .child(
                        div()
                            .text_base()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(colors.text))
                            .child(title),
                    )
                    .child(div().text_xs().text_color(rgb(colors.muted)).child(body)),
            )
    }

    fn render_g1e02_flexbox(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let accent = self.live_props.accent_color(colors.info);
        let is_row = self.flex_row_override.unwrap_or(matches!(
            self.live_props.spacing.layout_direction,
            Some(LayoutDirection::Row)
        ));
        let gap_px = self.live_props.live_gap(8.0).clamp(4.0, 24.0);
        let pad_px = self.live_props.live_padding(12.0).clamp(6.0, 28.0);
        let justify_label = match self.flex_justify_idx % 3 {
            0 => "justify_between",
            1 => "justify_center",
            _ => "justify_start",
        };

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_header(
                colors,
                "FLEXBOX PLAYGROUND",
                if is_row { "flex_row" } else { "flex_col" },
                accent,
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        Button::new("preview-flex-dir")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label(if is_row { "Axis: Row" } else { "Axis: Column" })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.flex_row_override = Some(!is_row);
                                this.push_event(
                                    "Layout",
                                    format!(
                                        "Flex axis -> {}",
                                        if !is_row { "flex_row" } else { "flex_col" }
                                    ),
                                    cx,
                                );
                            })),
                    )
                    .child(
                        Button::new("preview-flex-justify")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label(justify_label)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.flex_justify_idx = (this.flex_justify_idx + 1) % 3;
                                this.push_event("Layout", "Cycled justify alignment", cx);
                            })),
                    )
                    .child(
                        Tag::secondary()
                            .outline()
                            .small()
                            .child(format!("p:{pad_px:.0} · gap:{gap_px:.0}")),
                    ),
            )
            .child(
                div()
                    .p(px(pad_px))
                    .rounded_md()
                    .bg(rgb(0x0D1520))
                    .border_1()
                    .border_color(if self.show_bounds {
                        rgb(colors.info)
                    } else {
                        rgba(0xFFFFFF18)
                    })
                    .when(self.show_bounds, |el| el.border_dashed())
                    .flex()
                    .when(is_row, |el| el.flex_row())
                    .when(!is_row, |el| el.flex_col())
                    .when(self.flex_justify_idx.is_multiple_of(3), |el| {
                        el.justify_between()
                    })
                    .when(self.flex_justify_idx % 3 == 1, |el| el.justify_center())
                    .when(self.flex_justify_idx % 3 == 2, |el| el.justify_start())
                    .gap(px(gap_px))
                    .children(
                        [
                            ("API Gateway", "101 ms", 0x20E3B2),
                            ("Network", "99.9% uptime", 0x8BE9FD),
                            ("Requests", "340 req/s", 0xBD93F9),
                        ]
                        .into_iter()
                        .map(|(name, metric, tone)| {
                            div()
                                .when(is_row, |el| el.flex_1().min_w_0())
                                .p_2()
                                .rounded_sm()
                                .bg(rgba((tone << 8) | 0x1A))
                                .border_1()
                                .border_color(if self.show_bounds {
                                    rgb(colors.warning)
                                } else {
                                    rgba((tone << 8) | 0x55)
                                })
                                .when(self.show_bounds, |el| el.border_dashed())
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(colors.text))
                                        .child(name),
                                )
                                .child(div().text_xs().text_color(rgb(tone)).child(metric))
                        }),
                    ),
            )
    }

    fn render_g1e03_tokens(&self, _cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let mut swatches: Vec<(String, u32)> = self
            .live_props
            .colors
            .iter()
            .take(6)
            .map(|c| (c.label.clone(), c.hex))
            .collect();
        if swatches.is_empty() {
            swatches = vec![
                ("CANVAS".to_string(), 0x191A21),
                ("SURFACE".to_string(), 0x191A2E),
                ("ACCENT".to_string(), 0xBD93F9),
                ("SUCCESS".to_string(), 0x20E3B2),
            ];
        }
        let accent = swatches
            .iter()
            .find(|(k, _)| k.to_ascii_lowercase().contains("accent"))
            .or_else(|| swatches.last())
            .map(|(_, c)| *c)
            .unwrap_or(colors.accent);

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_header(
                colors,
                "DESIGN TOKENS · src/theme.rs",
                if self.live_props.colors.is_empty() {
                    "Default palette"
                } else {
                    "Live buffer tokens"
                },
                accent,
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .children(swatches.into_iter().map(|(label, hex)| {
                        div()
                            .w(px(128.0))
                            .p_2()
                            .rounded_sm()
                            .bg(rgb(colors.panel))
                            .border_1()
                            .border_color(if self.show_bounds {
                                rgb(colors.info)
                            } else {
                                rgb(colors.line)
                            })
                            .when(self.show_bounds, |el| el.border_dashed())
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .h(px(24.0))
                                    .w_full()
                                    .rounded_sm()
                                    .bg(rgb(hex))
                                    .border_1()
                                    .border_color(rgba(0xFFFFFF22)),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(colors.text))
                                    .truncate()
                                    .child(label),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(colors.muted))
                                    .child(format!("0x{hex:06X}")),
                            )
                    })),
            )
    }

    fn render_g1e04_conditional_lists(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let accent = self.live_props.accent_color(colors.success);
        let items = [
            ("API Gateway", true, "Nominal · 101 ms"),
            ("Cache Cluster", false, "Paused · Maintenance"),
            ("Storage", true, "Online · 99.9% uptime"),
            ("Render Worker", false, "Standby · No jobs"),
        ];
        let filtered: Vec<_> = items
            .iter()
            .enumerate()
            .filter(|(_, (_, online, _))| self.show_offline_items || *online)
            .collect();

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_header(
                colors,
                "CONDITIONAL & LISTS · .when / .children",
                &format!("{} visible", filtered.len()),
                accent,
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        Button::new("g1e04-toggle-offline")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label(if self.show_offline_items {
                                ".when(show_offline): ON"
                            } else {
                                ".when(show_offline): OFF"
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.show_offline_items = !this.show_offline_items;
                                this.push_event(
                                    "Render",
                                    format!("show_offline_items = {}", this.show_offline_items),
                                    cx,
                                );
                            })),
                    )
                    .child(
                        Button::new("g1e04-clear-sel")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label("Clear Option")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.selected_alert_idx = None;
                                this.push_event("Render", "selected_alert = None", cx);
                            })),
                    ),
            )
            .when_some(self.selected_alert_idx, |el, idx| {
                let (name, _, detail) = items[idx % items.len()];
                el.child(
                    div()
                        .p_2()
                        .rounded_sm()
                        .bg(rgba((accent << 8) | 0x20))
                        .border_1()
                        .border_color(rgb(accent))
                        .text_xs()
                        .text_color(rgb(colors.text))
                        .child(format!(".when_some -> {name}: {detail}")),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .children(filtered.into_iter().map(|(idx, (name, online, detail))| {
                        let tone = if *online {
                            colors.success
                        } else {
                            colors.warning
                        };
                        div()
                            .id(SharedString::from(format!("g1e04-row-{idx}")))
                            .cursor_pointer()
                            .p_2()
                            .rounded_sm()
                            .bg(rgb(colors.panel))
                            .border_1()
                            .border_color(if self.show_bounds {
                                rgb(colors.info)
                            } else {
                                rgb(colors.line)
                            })
                            .when(self.show_bounds, |el| el.border_dashed())
                            .flex()
                            .items_center()
                            .justify_between()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _, _, cx| {
                                    this.selected_alert_idx = Some(idx);
                                    this.push_event(
                                        "Select",
                                        format!("when_some(Some({idx}))"),
                                        cx,
                                    );
                                }),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(colors.text))
                                            .child(*name),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(colors.muted))
                                            .child(*detail),
                                    ),
                            )
                            .child(
                                Tag::secondary()
                                    .outline()
                                    .small()
                                    .child(if *online { "Online" } else { "Offline" })
                                    .text_color(rgb(tone)),
                            )
                    })),
            )
    }

    fn render_g2e01_clicks_notify(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let accent = self.live_props.accent_color(colors.accent);
        let btn_label = self.live_props.live_button_label(0, "Refresh Count");

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_header(
                colors,
                "INTERACTIVE CLICKS · cx.notify()",
                &format!("cycles: {}", self.click_count),
                accent,
            ))
            .child(
                div()
                    .p_3()
                    .rounded_md()
                    .bg(rgb(colors.panel))
                    .border_1()
                    .border_color(if self.show_bounds {
                        rgb(colors.info)
                    } else {
                        rgb(colors.line)
                    })
                    .when(self.show_bounds, |el| el.border_dashed())
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(colors.text))
                                    .child(format!("Refreshes: {}", self.click_count)),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(colors.muted))
                                    .child("Each click mutates self and calls cx.notify()"),
                            ),
                    )
                    .child(
                        Button::new("g2e01-pulse-btn")
                            .rounded(px(0.0))
                            .primary()
                            .small()
                            .label(btn_label)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.click_count += 1;
                                this.push_event(
                                    "cx.notify()",
                                    format!("click_count -> {}", this.click_count),
                                    cx,
                                );
                            })),
                    ),
            )
    }

    fn render_g2e02_entity_store(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let accent = self.live_props.accent_color(colors.info);
        let status_col = if self.store_alert {
            colors.error
        } else {
            colors.success
        };

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_header(
                colors,
                "SHARED ENTITY STORE · cx.observe",
                "1 Model -> 2 Views",
                accent,
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        Button::new("g2e02-latency-down")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label("-2 ms")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.store_latency_ms =
                                    this.store_latency_ms.saturating_sub(2).max(70);
                                this.push_event(
                                    "cx.observe",
                                    format!("ServiceStore.latency_ms = {}", this.store_latency_ms),
                                    cx,
                                );
                            })),
                    )
                    .child(
                        Button::new("g2e02-latency-up")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label("+2 ms")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.store_latency_ms = (this.store_latency_ms + 2).min(115);
                                this.push_event(
                                    "cx.observe",
                                    format!("ServiceStore.latency_ms = {}", this.store_latency_ms),
                                    cx,
                                );
                            })),
                    )
                    .child(
                        Button::new("g2e02-alert-toggle")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label(if self.store_alert {
                                "Clear Alert"
                            } else {
                                "Raise Alert"
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.store_alert = !this.store_alert;
                                this.push_event(
                                    "cx.observe",
                                    format!("ServiceStore.alert = {}", this.store_alert),
                                    cx,
                                );
                            })),
                    ),
            )
            .child(
                div().flex().flex_wrap().gap_2().children(
                    ["Overview Observer", "Details Observer"]
                        .into_iter()
                        .map(|title| {
                            div()
                                .flex_1()
                                .min_w(px(150.0))
                                .p_3()
                                .rounded_sm()
                                .bg(rgb(colors.panel))
                                .border_1()
                                .border_color(if self.show_bounds {
                                    rgb(colors.info)
                                } else {
                                    rgb(status_col)
                                })
                                .when(self.show_bounds, |el| el.border_dashed())
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(colors.text))
                                        .child(title),
                                )
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(accent))
                                        .child(format!("{} ms", self.store_latency_ms)),
                                )
                                .child(div().text_xs().text_color(rgb(status_col)).child(
                                    if self.store_alert {
                                        "ALERT ACTIVE"
                                    } else {
                                        "Nominal"
                                    },
                                ))
                        }),
                ),
            )
    }

    fn render_g2e03_event_emitter(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let accent = self.live_props.accent_color(colors.accent);

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_header(
                colors,
                "EVENT EMITTER · cx.emit / cx.subscribe",
                &format!("{} emitted", self.emitter_seq),
                accent,
            ))
            .child(
                div().flex().flex_wrap().gap_2().children(
                    [
                        ("g2e03-tick", "SampleReceived"),
                        ("g2e03-alert", "AlertRaised"),
                        ("g2e03-cal", "RefreshFinished"),
                    ]
                    .into_iter()
                    .map(|(id, ev_name)| {
                        Button::new(id)
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label(format!("cx.emit({ev_name})"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.emitter_seq += 1;
                                let msg =
                                    format!("#{} DashboardEvent::{ev_name}", this.emitter_seq);
                                this.emitter_events.insert(0, msg.clone());
                                this.emitter_events.truncate(5);
                                this.push_event("EventEmitter", msg, cx);
                            }))
                    }),
                ),
            )
            .child(
                div()
                    .p_2()
                    .rounded_sm()
                    .bg(rgb(colors.panel))
                    .border_1()
                    .border_color(if self.show_bounds {
                        rgb(colors.info)
                    } else {
                        rgb(colors.line)
                    })
                    .when(self.show_bounds, |el| el.border_dashed())
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(colors.muted))
                            .child("Subscriber Log"),
                    )
                    .when(self.emitter_events.is_empty(), |el| {
                        el.child(
                            div()
                                .text_xs()
                                .text_color(rgb(colors.muted))
                                .child("No events emitted yet — click an action above."),
                        )
                    })
                    .children(self.emitter_events.iter().map(|entry| {
                        div()
                            .text_xs()
                            .text_color(rgb(colors.success))
                            .child(entry.clone())
                    })),
            )
    }

    fn render_g2e04_global_state(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let modes = [
            ("Nominal", colors.success),
            ("Caution", colors.warning),
            ("High Contrast", colors.error),
        ];
        let (mode_name, mode_col) = modes[self.global_alert_idx % modes.len()];

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_header(
                colors,
                "GLOBAL STATE · impl Global",
                mode_name,
                mode_col,
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .children(modes.into_iter().enumerate().map(|(idx, (name, col))| {
                        let active = idx == self.global_alert_idx % modes.len();
                        Button::new(SharedString::from(format!("g2e04-mode-{idx}")))
                            .rounded(px(0.0))
                            .small()
                            .label(name)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.global_alert_idx = idx;
                                this.push_event("Global", format!("cx.global_mut -> {name}"), cx);
                            }))
                            .when(active, |b| b.primary())
                            .when(!active, |b| b.secondary())
                            .text_color(rgb(col))
                    }))
                    .child(
                        Button::new("g2e04-sync-toggle")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label(if self.global_sync_on {
                                "ObserveGlobal: ON"
                            } else {
                                "ObserveGlobal: OFF"
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.global_sync_on = !this.global_sync_on;
                                this.push_event(
                                    "Global",
                                    format!("observe_global = {}", this.global_sync_on),
                                    cx,
                                );
                            })),
                    ),
            )
            .child(
                div().flex().flex_wrap().gap_2().children(
                    ["Overview Header", "Services Panel", "Status Badge"]
                        .into_iter()
                        .map(|pane| {
                            let col = if self.global_sync_on {
                                mode_col
                            } else {
                                colors.muted
                            };
                            div()
                                .flex_1()
                                .min_w(px(110.0))
                                .p_2()
                                .rounded_sm()
                                .bg(rgba((col << 8) | 0x18))
                                .border_1()
                                .border_color(if self.show_bounds {
                                    rgb(colors.info)
                                } else {
                                    rgb(col)
                                })
                                .when(self.show_bounds, |el| el.border_dashed())
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(colors.text))
                                        .child(pane),
                                )
                                .child(div().text_xs().text_color(rgb(col)).child(
                                    if self.global_sync_on {
                                        mode_name
                                    } else {
                                        "Detached"
                                    },
                                ))
                        }),
                ),
            )
    }
}
