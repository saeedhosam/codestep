use super::{PreviewView, section_header};
use gpui::{
    App, Bounds, Context, Element, ElementId, FontWeight, GlobalElementId, InspectorElementId,
    IntoElement, KeyDownEvent, LayoutId, MouseButton, MouseMoveEvent, PathBuilder, Pixels,
    ScrollEvent, ScrollStrategy, SharedString, Style, Window, canvas, deferred, div, fill, point,
    prelude::*, px, rgb, rgba, size, uniform_list,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::scroll::ScrollableElement as _;
use gpui_component::tag::Tag;
use gpui_component::{IconName, Sizable as _};
use std::ops::Range;
use std::time::Duration;

impl PreviewView {
    pub(super) fn render_patterns(
        &mut self,
        lesson_key: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        match lesson_key {
            "g5e01" => self.render_g5e01_focus_rings(window, cx).into_any_element(),
            "g5e02" => self.render_g5e02_actions_keybindings(cx).into_any_element(),
            "g5e03" => self.render_g5e03_command_palette(cx).into_any_element(),
            "g5e04" => self.render_g5e04_keyboard_tabs(cx).into_any_element(),
            "g6e01" => self.render_g6e01_vector_radar(cx).into_any_element(),
            "g6e02" => self.render_g6e02_sparkline_bars(cx).into_any_element(),
            "g6e03" => self.render_g6e03_hover_gauge(cx).into_any_element(),
            "g6e04" => self.render_g6e04_animation(window, cx).into_any_element(),
            "g7e01" => self.render_g7e01_uniform_list(cx).into_any_element(),
            "g7e02" => self.render_g7e02_sticky_scroll(cx).into_any_element(),
            "g7e03" => self.render_g7e03_async_spawn(cx).into_any_element(),
            "g7e04" => self.render_g7e04_debounced_search(cx).into_any_element(),
            "g8e01" => self.render_g8e01_custom_element(cx).into_any_element(),
            "g8e02" => self.render_g8e02_multi_window(cx).into_any_element(),
            "g8e03" => self.render_g8e03_testable_store(cx).into_any_element(),
            "g8e04" => self.render_g8e04_capstone(window, cx).into_any_element(),
            _ => self.render_g8e04_capstone(window, cx).into_any_element(),
        }
    }

    fn ensure_focus_handles(&mut self, cx: &mut Context<Self>) {
        if self.focus_handles.len() < 3 {
            self.focus_handles = (0..3).map(|_| cx.focus_handle()).collect();
        }
    }

    fn render_g5e01_focus_rings(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let colors = self.colors();
        self.ensure_focus_handles(cx);
        let accent = self.live_props.accent_color(colors.info);
        let cards = [
            ("Reactor Core", "3,400 kN"),
            ("Nav Thrusters", "Aligned"),
            ("Deep-Space Dish", "1420.4 MHz"),
        ];

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_header(
                colors,
                "FOCUS HANDLES & Focusable",
                &format!("Focused slot #{}", self.focused_card_idx + 1),
                accent,
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        Button::new("g5e01-cycle-focus")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label("window.focus(next)")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.ensure_focus_handles(cx);
                                this.focused_card_idx = (this.focused_card_idx + 1) % 3;
                                let handle = this.focus_handles[this.focused_card_idx].clone();
                                window.focus(&handle, cx);
                                this.push_event(
                                    "Focus",
                                    format!("Focused card #{}", this.focused_card_idx + 1),
                                    cx,
                                );
                            })),
                    )
                    .child(Tag::info().outline().small().child("Tab / Click to focus")),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .children(cards.into_iter().enumerate().map(|(idx, (name, val))| {
                        let handle = self.focus_handles[idx].clone();
                        let focused = handle.is_focused(window) || self.focused_card_idx == idx;
                        div()
                            .id(SharedString::from(format!("g5e01-card-{idx}")))
                            .track_focus(&handle)
                            .cursor_pointer()
                            .flex_1()
                            .min_w(px(110.0))
                            .p_2()
                            .rounded_sm()
                            .bg(rgb(colors.panel))
                            .border_2()
                            .border_color(if focused {
                                rgb(accent)
                            } else {
                                rgb(colors.line)
                            })
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _, window, cx| {
                                    this.focused_card_idx = idx;
                                    window.focus(&handle, cx);
                                    this.push_event(
                                        "Focus",
                                        format!("window.focus(card #{})", idx + 1),
                                        cx,
                                    );
                                }),
                            )
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(if focused {
                                        rgb(accent)
                                    } else {
                                        rgb(colors.text)
                                    })
                                    .child(name),
                            )
                            .child(div().text_xs().text_color(rgb(colors.muted)).child(val))
                    })),
            )
    }

    fn render_g5e02_actions_keybindings(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let accent = self.live_props.accent_color(colors.accent);
        let actions = [
            ("ToggleBeacon", "ctrl-b"),
            ("VentCoolant", "ctrl-k"),
            ("LockBulkhead", "ctrl-l"),
            ("ResetAlarms", "escape"),
        ];

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_header(
                colors,
                "ACTIONS & KEYBINDINGS · actions!",
                if self.key_context_active {
                    "Context: HelioBridge"
                } else {
                    "Context: Global"
                },
                accent,
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        Button::new("g5e02-toggle-ctx")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label(if self.key_context_active {
                                "key_context: HelioBridge"
                            } else {
                                "key_context: Global"
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.key_context_active = !this.key_context_active;
                                this.push_event(
                                    "Keymap",
                                    format!("key_context_active = {}", this.key_context_active),
                                    cx,
                                );
                            })),
                    )
                    .children(actions.into_iter().map(|(act, key)| {
                        Button::new(SharedString::from(format!("g5e02-act-{act}")))
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label(format!("{act} [{key}]"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let entry = format!("on_action({act}) <- {key}");
                                this.active_action_log.insert(0, entry.clone());
                                this.active_action_log.truncate(5);
                                this.push_event("Action", entry, cx);
                            }))
                    })),
            )
            .child(
                div()
                    .p_2()
                    .rounded_sm()
                    .bg(rgb(colors.panel))
                    .border_1()
                    .border_color(rgb(colors.line))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .when(self.active_action_log.is_empty(), |el| {
                        el.child(
                            div()
                                .text_xs()
                                .text_color(rgb(colors.muted))
                                .child("Click an action trigger to simulate key dispatch."),
                        )
                    })
                    .children(self.active_action_log.iter().map(|item| {
                        div()
                            .text_xs()
                            .text_color(rgb(colors.success))
                            .child(item.clone())
                    })),
            )
    }

    fn render_g5e03_command_palette(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let accent = self.live_props.accent_color(colors.accent);
        let commands = [
            "Open Airlock Diagnostic",
            "Calibrate Dorsal Dish",
            "Toggle Telemetry Stream",
            "Inspect Reactor Core",
            "Switch Alert Theme",
            "Dump Black-Box Log",
        ];
        let mut ranked: Vec<(&'static str, usize)> = commands
            .iter()
            .filter_map(|&cmd| fuzzy_score(&self.palette_query, cmd).map(|s| (cmd, s)))
            .collect();
        ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));

        let sel_idx = if ranked.is_empty() {
            0
        } else {
            self.palette_selected % ranked.len()
        };

        div()
            .id("g5e03-palette-root")
            .flex()
            .flex_col()
            .gap_3()
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                let key = event.keystroke.key.as_str();
                if key == "backspace" {
                    this.palette_query.pop();
                    this.palette_selected = 0;
                    cx.notify();
                } else if key == "escape" {
                    this.palette_query.clear();
                    this.palette_selected = 0;
                    cx.notify();
                } else if key == "down" {
                    this.palette_selected = this.palette_selected.saturating_add(1);
                    cx.notify();
                } else if key == "up" {
                    this.palette_selected = this.palette_selected.saturating_sub(1);
                    cx.notify();
                } else if let Some(ch) = &event.keystroke.key_char
                    && ch.len() == 1
                    && ch.chars().all(|c| c.is_ascii_alphanumeric() || c == ' ')
                {
                    this.palette_query.push_str(ch);
                    this.palette_selected = 0;
                    cx.notify();
                }
            }))
            .child(section_header(
                colors,
                "FUZZY COMMAND PALETTE",
                &format!("{} matches", ranked.len()),
                accent,
            ))
            .child(
                div().flex().flex_wrap().items_center().gap_1().children(
                    ["", "air", "dish", "core", "log"]
                        .into_iter()
                        .map(|preset| {
                            let active = self.palette_query == preset;
                            let label = if preset.is_empty() { "All" } else { preset };
                            Button::new(SharedString::from(format!("g5e03-q-{label}")))
                                .rounded(px(0.0))
                                .small()
                                .when(active, |b| b.primary())
                                .when(!active, |b| b.secondary())
                                .label(label)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.palette_query = preset.to_string();
                                    this.palette_selected = 0;
                                    this.push_event(
                                        "Palette",
                                        format!("Filter query -> \"{preset}\""),
                                        cx,
                                    );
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
                    .border_color(rgb(accent))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .px_2()
                            .py_1()
                            .rounded_sm()
                            .bg(rgb(colors.panel))
                            .border_1()
                            .border_color(rgb(colors.line))
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(div().text_xs().text_color(rgb(colors.text)).child(
                                if self.palette_query.is_empty() {
                                    "> Type or click filter...".to_string()
                                } else {
                                    format!("> {}", self.palette_query)
                                },
                            ))
                            .when_some(self.palette_last_exec.clone(), |el, last| {
                                el.child(Tag::success().outline().small().child(last))
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .when(ranked.is_empty(), |el| {
                                el.child(
                                    div()
                                        .p_2()
                                        .text_xs()
                                        .text_color(rgb(colors.muted))
                                        .child("No commands match query."),
                                )
                            })
                            .children(ranked.into_iter().enumerate().map(|(idx, (cmd, score))| {
                                let selected = idx == sel_idx;
                                div()
                                    .id(SharedString::from(format!("g5e03-cmd-{idx}")))
                                    .cursor_pointer()
                                    .px_2()
                                    .py_1()
                                    .rounded_sm()
                                    .bg(if selected {
                                        rgba((accent << 8) | 0x26)
                                    } else {
                                        rgba(0x00000000)
                                    })
                                    .hover(|s| s.bg(rgb(colors.hover)))
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _, _, cx| {
                                            this.palette_selected = idx;
                                            this.palette_last_exec = Some(format!("Ran: {cmd}"));
                                            this.push_event(
                                                "Palette",
                                                format!("Executed {cmd}"),
                                                cx,
                                            );
                                        }),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(if selected {
                                                rgb(accent)
                                            } else {
                                                rgb(colors.text)
                                            })
                                            .child(cmd),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(colors.muted))
                                            .child(format!("score {score}")),
                                    )
                            })),
                    ),
            )
    }

    fn render_g5e04_keyboard_tabs(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let accent = self.live_props.accent_color(colors.info);
        let tabs = [
            ("Telemetry", "O2: 101.3 kPa · Temp: 294 K · Pressure steady"),
            ("Diagnostics", "All 4 hull bulkheads verified green"),
            ("Comms", "1420.4 MHz beacon carrier locked"),
            ("Manifest", "Cargo bay 82% · Cryo cells nominal"),
        ];
        let active = self.active_tab_idx % tabs.len();

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_header(
                colors,
                "KEYBOARD TABS & SHORTCUT ROUTING",
                if self.capture_phase {
                    "Phase: Capture"
                } else {
                    "Phase: Bubble"
                },
                accent,
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        Button::new("g5e04-prev")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label("Prev Tab")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.active_tab_idx = (this.active_tab_idx + 3) % 4;
                                this.push_event(
                                    "Tabs",
                                    format!("Tab -> #{}", this.active_tab_idx + 1),
                                    cx,
                                );
                            })),
                    )
                    .child(
                        Button::new("g5e04-next")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label("Next Tab")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.active_tab_idx = (this.active_tab_idx + 1) % 4;
                                this.push_event(
                                    "Tabs",
                                    format!("Tab -> #{}", this.active_tab_idx + 1),
                                    cx,
                                );
                            })),
                    )
                    .child(
                        Button::new("g5e04-phase")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label(if self.capture_phase {
                                "capture_key_down"
                            } else {
                                "on_key_down (bubble)"
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.capture_phase = !this.capture_phase;
                                this.push_event(
                                    "KeyRoute",
                                    if this.capture_phase {
                                        "Switched to capture_key_down"
                                    } else {
                                        "Switched to bubble on_key_down"
                                    },
                                    cx,
                                );
                            })),
                    ),
            )
            .child(
                div()
                    .rounded_sm()
                    .bg(rgb(colors.panel))
                    .border_1()
                    .border_color(rgb(colors.line))
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .border_b_1()
                            .border_color(rgb(colors.line))
                            .children(tabs.into_iter().enumerate().map(|(idx, (name, _))| {
                                let is_sel = idx == active;
                                div()
                                    .id(SharedString::from(format!("g5e04-tab-{idx}")))
                                    .cursor_pointer()
                                    .px_3()
                                    .py_2()
                                    .bg(if is_sel {
                                        rgba((accent << 8) | 0x20)
                                    } else {
                                        rgb(colors.panel)
                                    })
                                    .border_b_2()
                                    .border_color(if is_sel {
                                        rgb(accent)
                                    } else {
                                        rgba(0x00000000)
                                    })
                                    .text_xs()
                                    .font_weight(if is_sel {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::NORMAL
                                    })
                                    .text_color(if is_sel {
                                        rgb(accent)
                                    } else {
                                        rgb(colors.muted)
                                    })
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _, _, cx| {
                                            this.active_tab_idx = idx;
                                            this.push_event("Tabs", format!("Tab -> {name}"), cx);
                                        }),
                                    )
                                    .child(format!("{} [{}]", name, idx + 1))
                            })),
                    )
                    .child(
                        div()
                            .p_3()
                            .text_xs()
                            .text_color(rgb(colors.text))
                            .child(tabs[active].1),
                    ),
            )
    }

    fn render_g6e01_vector_radar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let accent = self.live_props.accent_color(colors.info);
        let sweep_rad = self.radar_sweep_deg.to_radians();
        let selected = self.radar_selected_blip % 4;
        let blips = [
            (-0.45_f32, -0.30_f32, true),
            (0.42, -0.25, false),
            (-0.22, 0.48, true),
            (0.35, 0.36, true),
        ];

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_header(
                colors,
                "VECTOR RADAR · canvas() + PathBuilder",
                &format!("Sweep {:.0}°", self.radar_sweep_deg),
                accent,
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        Button::new("g6e01-sweep")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label("Rotate Sweep +30°")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.radar_sweep_deg = (this.radar_sweep_deg + 30.0) % 360.0;
                                this.push_event(
                                    "Canvas",
                                    format!("Radar sweep -> {:.0}°", this.radar_sweep_deg),
                                    cx,
                                );
                            })),
                    )
                    .child(
                        Button::new("g6e01-blip")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label("Next Blip")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.radar_selected_blip = (this.radar_selected_blip + 1) % 4;
                                this.push_event(
                                    "Canvas",
                                    format!("Highlighted blip #{}", this.radar_selected_blip + 1),
                                    cx,
                                );
                            })),
                    ),
            )
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds: Bounds<Pixels>, _, window: &mut Window, _| {
                        let cx_pt = bounds.origin.x + bounds.size.width * 0.5;
                        let cy_pt = bounds.origin.y + bounds.size.height * 0.5;
                        let radius = (f32::from(bounds.size.width)
                            .min(f32::from(bounds.size.height))
                            * 0.42)
                            .max(20.0);

                        for scale in [0.35_f32, 0.68, 1.0] {
                            let r = radius * scale;
                            let mut ring = PathBuilder::stroke(px(1.0));
                            let steps = 40;
                            for s in 0..=steps {
                                let a = (s as f32 / steps as f32) * std::f32::consts::TAU;
                                let pt = point(cx_pt + px(r * a.cos()), cy_pt + px(r * a.sin()));
                                if s == 0 {
                                    ring.move_to(pt);
                                } else {
                                    ring.line_to(pt);
                                }
                            }
                            if let Ok(path) = ring.build() {
                                window.paint_path(path, rgba((accent << 8) | 0x45));
                            }
                        }

                        // Filled sweep wedge
                        let mut wedge = PathBuilder::fill();
                        wedge.move_to(point(cx_pt, cy_pt));
                        wedge.line_to(point(
                            cx_pt + px(radius * sweep_rad.cos()),
                            cy_pt + px(radius * sweep_rad.sin()),
                        ));
                        let edge_a = sweep_rad + 0.45;
                        wedge.line_to(point(
                            cx_pt + px(radius * edge_a.cos()),
                            cy_pt + px(radius * edge_a.sin()),
                        ));
                        wedge.close();
                        if let Ok(path) = wedge.build() {
                            window.paint_path(path, rgba((accent << 8) | 0x26));
                        }

                        let mut line = PathBuilder::stroke(px(2.0));
                        line.move_to(point(cx_pt, cy_pt));
                        line.line_to(point(
                            cx_pt + px(radius * sweep_rad.cos()),
                            cy_pt + px(radius * sweep_rad.sin()),
                        ));
                        if let Ok(path) = line.build() {
                            window.paint_path(path, rgb(accent));
                        }

                        for (idx, (bx, by, ok)) in blips.into_iter().enumerate() {
                            let is_sel = idx == selected;
                            let dot_sz = if is_sel { 9.0 } else { 6.0 };
                            let col = if is_sel {
                                colors.warning
                            } else if ok {
                                colors.success
                            } else {
                                colors.error
                            };
                            window.paint_quad(fill(
                                Bounds::new(
                                    point(
                                        cx_pt + px(bx * radius - dot_sz * 0.5),
                                        cy_pt + px(by * radius - dot_sz * 0.5),
                                    ),
                                    size(px(dot_sz), px(dot_sz)),
                                ),
                                rgb(col),
                            ));
                        }
                    },
                )
                .w_full()
                .h(px(160.0))
                .rounded_md()
                .bg(rgb(0x09111A))
                .border_1()
                .border_color(rgba((accent << 8) | 0x44)),
            )
    }

    fn render_g6e02_sparkline_bars(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let accent = self.live_props.accent_color(colors.success);
        let series: Vec<f32> = if !self.live_props.numeric_series.is_empty() {
            self.live_props.numeric_series.clone()
        } else {
            self.sparkline_series.clone()
        };
        let min_v = series.iter().copied().fold(f32::INFINITY, f32::min);
        let max_v = series.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let avg_v = if series.is_empty() {
            0.0
        } else {
            series.iter().sum::<f32>() / series.len() as f32
        };

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_header(
                colors,
                "GPU SPARKLINE & BAR CHART",
                &format!("min {min_v:.0} · avg {avg_v:.0} · max {max_v:.0}"),
                accent,
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        Button::new("g6e02-tick")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label("Sample Tick")
                            .on_click(cx.listener(|this, _, _, cx| {
                                let last = *this.sparkline_series.last().unwrap_or(&50.0);
                                let next = ((last * 1.15 + 17.0) % 85.0) + 12.0;
                                this.sparkline_series.push(next);
                                if this.sparkline_series.len() > 16 {
                                    this.sparkline_series.remove(0);
                                }
                                this.push_event(
                                    "Telemetry",
                                    format!("Appended sample {next:.1}"),
                                    cx,
                                );
                            })),
                    )
                    .child(
                        Button::new("g6e02-spike")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label("Inject Spike")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.sparkline_series.push(96.0);
                                if this.sparkline_series.len() > 16 {
                                    this.sparkline_series.remove(0);
                                }
                                this.push_event("Telemetry", "Injected 96.0 spike", cx);
                            })),
                    ),
            )
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds: Bounds<Pixels>, _, window: &mut Window, _| {
                        let w = f32::from(bounds.size.width).max(40.0);
                        let h = f32::from(bounds.size.height).max(40.0);
                        let pad = 10.0_f32;
                        let plot_w = (w - pad * 2.0).max(20.0);
                        let plot_h = (h - pad * 2.0).max(20.0);
                        let span = (max_v - min_v).max(1.0);
                        let n = series.len().max(2);
                        let bar_w = (plot_w / n as f32) * 0.58;

                        // Threshold line at 75%
                        let thresh_y = bounds.origin.y + px(pad + plot_h * 0.25);
                        let mut thresh = PathBuilder::stroke(px(1.0));
                        thresh.move_to(point(bounds.origin.x + px(pad), thresh_y));
                        thresh.line_to(point(bounds.origin.x + px(pad + plot_w), thresh_y));
                        if let Ok(path) = thresh.build() {
                            window.paint_path(path, rgba((colors.warning << 8) | 0x66));
                        }

                        let mut spark = PathBuilder::stroke(px(2.0));
                        for (i, &val) in series.iter().enumerate() {
                            let norm = ((val - min_v) / span).clamp(0.05, 1.0);
                            let x_center =
                                pad + (i as f32 + 0.5) * (plot_w / series.len().max(1) as f32);
                            let y_top = pad + plot_h * (1.0 - norm);
                            let bar_col = if val >= 85.0 {
                                colors.error
                            } else if val >= 70.0 {
                                colors.warning
                            } else {
                                accent
                            };
                            window.paint_quad(fill(
                                Bounds::new(
                                    point(
                                        bounds.origin.x + px(x_center - bar_w * 0.5),
                                        bounds.origin.y + px(y_top),
                                    ),
                                    size(px(bar_w), px(plot_h * norm)),
                                ),
                                rgba((bar_col << 8) | 0x55),
                            ));
                            let pt =
                                point(bounds.origin.x + px(x_center), bounds.origin.y + px(y_top));
                            if i == 0 {
                                spark.move_to(pt);
                            } else {
                                spark.line_to(pt);
                            }
                        }
                        if let Ok(path) = spark.build() {
                            window.paint_path(path, rgb(accent));
                        }
                    },
                )
                .w_full()
                .h(px(150.0))
                .rounded_md()
                .bg(rgb(colors.panel))
                .border_1()
                .border_color(rgb(colors.line)),
            )
    }

    fn render_g6e03_hover_gauge(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let accent = self.live_props.accent_color(colors.info);
        let tracked = self.gauge_bounds.clone();
        let hover_pct = self.gauge_hover_pct;
        let readout = match hover_pct {
            Some(pct) => format!("{pct:.1}% · {:.1} kPa", 70.0 + pct * 0.45),
            None => "Move cursor across gauge bar".to_string(),
        };

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_header(
                colors,
                "INTERACTIVE HOVER GAUGE · Bounds<Pixels>",
                &readout,
                accent,
            ))
            .child(
                div()
                    .id("g6e03-gauge-hit")
                    .cursor_pointer()
                    .p_2()
                    .rounded_md()
                    .bg(rgb(colors.panel))
                    .border_1()
                    .border_color(rgb(colors.line))
                    .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| {
                        if let Some(bounds) = this.gauge_bounds.get() {
                            let w = f32::from(bounds.size.width).max(1.0);
                            let dx = f32::from(ev.position.x) - f32::from(bounds.origin.x);
                            let pct = ((dx / w) * 100.0).clamp(0.0, 100.0);
                            this.gauge_hover_pct = Some(pct);
                            cx.notify();
                        }
                    }))
                    .child(
                        canvas(
                            move |bounds, _, _| {
                                tracked.set(Some(bounds));
                                bounds
                            },
                            move |bounds: Bounds<Pixels>, _, window: &mut Window, _| {
                                let w = f32::from(bounds.size.width).max(10.0);
                                let h = f32::from(bounds.size.height).max(10.0);
                                let pct = hover_pct.unwrap_or(62.0) / 100.0;
                                let fill_w = w * pct;
                                let tone = if pct > 0.85 {
                                    colors.error
                                } else if pct > 0.65 {
                                    colors.warning
                                } else {
                                    accent
                                };
                                window.paint_quad(fill(
                                    Bounds::new(bounds.origin, size(px(fill_w), px(h))),
                                    rgba((tone << 8) | 0x88),
                                ));
                                // Crosshair vertical line
                                let x_line = bounds.origin.x + px(fill_w);
                                let mut cross = PathBuilder::stroke(px(2.0));
                                cross.move_to(point(x_line, bounds.origin.y));
                                cross.line_to(point(x_line, bounds.origin.y + px(h)));
                                if let Ok(path) = cross.build() {
                                    window.paint_path(path, rgb(colors.text));
                                }
                            },
                        )
                        .w_full()
                        .h(px(44.0))
                        .rounded_sm()
                        .bg(rgb(colors.canvas))
                        .border_1()
                        .border_color(rgb(colors.line)),
                    ),
            )
    }

    fn render_g6e04_animation(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let colors = self.colors();
        if self.anim_playing {
            cx.on_next_frame(window, |this, _window, cx| {
                this.anim_phase = (this.anim_phase + 0.06) % std::f32::consts::TAU;
                cx.notify();
            });
        }
        let accent = self.live_props.accent_color(colors.accent);
        let phase = self.anim_phase;

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_header(
                colors,
                "FRAME-SYNCED ANIMATION · on_next_frame",
                &format!("phase {:.2} rad", phase),
                accent,
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        Button::new("g6e04-anim-toggle")
                            .rounded(px(0.0))
                            .small()
                            .when(self.anim_playing, |b| b.primary())
                            .when(!self.anim_playing, |b| b.secondary())
                            .icon(if self.anim_playing {
                                IconName::Pause
                            } else {
                                IconName::Play
                            })
                            .label(if self.anim_playing {
                                "Pause Loop"
                            } else {
                                "Play 120fps Loop"
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.anim_playing = !this.anim_playing;
                                this.push_event(
                                    "Anim",
                                    if this.anim_playing {
                                        "Started on_next_frame loop"
                                    } else {
                                        "Paused animation loop"
                                    },
                                    cx,
                                );
                            })),
                    )
                    .child(
                        Tag::secondary()
                            .outline()
                            .small()
                            .child(if self.anim_playing {
                                "Running"
                            } else {
                                "Idle (0% CPU)"
                            }),
                    ),
            )
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds: Bounds<Pixels>, _, window: &mut Window, _| {
                        let w = f32::from(bounds.size.width).max(20.0);
                        let cy = bounds.origin.y + bounds.size.height * 0.5;
                        let amp = f32::from(bounds.size.height) * 0.34;
                        let mut wave = PathBuilder::stroke(px(2.5));
                        let steps = 56;
                        for i in 0..=steps {
                            let t = i as f32 / steps as f32;
                            let x = bounds.origin.x + px(t * w);
                            let y = cy + px((t * std::f32::consts::TAU * 2.0 + phase).sin() * amp);
                            if i == 0 {
                                wave.move_to(point(x, y));
                            } else {
                                wave.line_to(point(x, y));
                            }
                        }
                        if let Ok(path) = wave.build() {
                            window.paint_path(path, rgb(accent));
                        }
                    },
                )
                .w_full()
                .h(px(120.0))
                .rounded_md()
                .bg(rgb(colors.panel))
                .border_1()
                .border_color(rgb(colors.line)),
            )
    }

    fn render_g7e01_uniform_list(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let accent = self.live_props.accent_color(colors.success);
        let total_rows = self
            .live_props
            .row_count
            .unwrap_or(10_000)
            .clamp(100, 100_000);
        let selected_row = self.uniform_selected_row.min(total_rows.saturating_sub(1));

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_header(
                colors,
                "VIRTUALIZED LOG · uniform_list",
                &format!("{total_rows} rows · selected #{selected_row}"),
                accent,
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        Button::new("g7e01-top")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label("Row #0")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.uniform_selected_row = 0;
                                this.uniform_scroll.scroll_to_item(0, ScrollStrategy::Top);
                                this.push_event("uniform_list", "scroll_to_item(0)", cx);
                            })),
                    )
                    .child(
                        Button::new("g7e01-mid")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label("Row #5,000")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let target = (total_rows / 2).min(total_rows.saturating_sub(1));
                                this.uniform_selected_row = target;
                                this.uniform_scroll
                                    .scroll_to_item(target, ScrollStrategy::Center);
                                this.push_event(
                                    "uniform_list",
                                    format!("scroll_to_item({target})"),
                                    cx,
                                );
                            })),
                    )
                    .child(
                        Button::new("g7e01-bot")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label("Bottom")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let target = total_rows.saturating_sub(1);
                                this.uniform_selected_row = target;
                                this.uniform_scroll.scroll_to_bottom();
                                this.push_event("uniform_list", "scroll_to_bottom()", cx);
                            })),
                    ),
            )
            .child(
                div()
                    .h(px(190.0))
                    .rounded_sm()
                    .bg(rgb(colors.panel))
                    .border_1()
                    .border_color(rgb(colors.line))
                    .overflow_hidden()
                    .child(
                        uniform_list(
                            "g7e01-virtual-log",
                            total_rows,
                            cx.processor(move |this, range: Range<usize>, _window, _cx| {
                                let sel = this.uniform_selected_row;
                                range
                                    .map(|idx| {
                                        let is_sel = idx == sel;
                                        let sev = match idx % 7 {
                                            0 => ("WARN", colors.warning),
                                            5 => ("ERR ", colors.error),
                                            _ => ("INFO", colors.success),
                                        };
                                        div()
                                            .h(px(24.0))
                                            .px_2()
                                            .bg(if is_sel {
                                                rgba((accent << 8) | 0x22)
                                            } else if idx % 2 == 0 {
                                                rgb(colors.hover)
                                            } else {
                                                rgb(colors.panel)
                                            })
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .text_xs()
                                            .child(
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .gap_2()
                                                    .child(
                                                        div().text_color(rgb(sev.1)).child(sev.0),
                                                    )
                                                    .child(
                                                        div().text_color(rgb(colors.text)).child(
                                                            format!(
                                                                "Frame #{idx:05} · Bus sample OK"
                                                            ),
                                                        ),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .text_color(rgb(colors.muted))
                                                    .child(format!("{} ms", (idx * 17) % 999)),
                                            )
                                    })
                                    .collect()
                            }),
                        )
                        .track_scroll(&self.uniform_scroll)
                        .size_full(),
                    ),
            )
    }

    fn render_g7e02_sticky_scroll(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let accent = self.live_props.accent_color(colors.info);

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_header(
                colors,
                "SCROLL HANDLE & on_scroll (ScrollEvent)",
                &format!("offset y: {:.0}px", self.last_scroll_y),
                accent,
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        Button::new("g7e02-append")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label("Append Log Line")
                            .on_click(cx.listener(|this, _, _, cx| {
                                let n = this.sticky_logs.len() + 1;
                                this.sticky_logs
                                    .push(format!("[04:{n:02}] Telemetry packet #{n} verified"));
                                if this.sticky_follow {
                                    this.sticky_scroll.scroll_to_bottom();
                                }
                                this.push_event("Scroll", format!("Appended log #{n}"), cx);
                            })),
                    )
                    .child(
                        Button::new("g7e02-sticky-toggle")
                            .rounded(px(0.0))
                            .small()
                            .when(self.sticky_follow, |b| b.primary())
                            .when(!self.sticky_follow, |b| b.secondary())
                            .label(if self.sticky_follow {
                                "Sticky Follow: ON"
                            } else {
                                "Sticky Follow: OFF"
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.sticky_follow = !this.sticky_follow;
                                if this.sticky_follow {
                                    this.sticky_scroll.scroll_to_bottom();
                                }
                                this.push_event(
                                    "Scroll",
                                    format!("sticky_follow = {}", this.sticky_follow),
                                    cx,
                                );
                            })),
                    ),
            )
            .child(
                div()
                    .relative()
                    .h(px(160.0))
                    .rounded_sm()
                    .bg(rgb(colors.panel))
                    .border_1()
                    .border_color(rgb(colors.line))
                    .child(
                        div()
                            .id("g7e02-scroll-box")
                            .size_full()
                            .p_2()
                            .overflow_y_scroll()
                            .track_scroll(&self.sticky_scroll)
                            .vertical_scrollbar(&self.sticky_scroll)
                            .on_scroll(cx.listener(|this, _ev: &ScrollEvent, _, cx| {
                                this.last_scroll_y = f32::from(this.sticky_scroll.offset().y);
                                let at_bottom = this.sticky_scroll.max_offset().y
                                    + this.sticky_scroll.offset().y
                                    <= px(8.0);
                                this.sticky_follow = at_bottom;
                                cx.notify();
                            }))
                            .flex()
                            .flex_col()
                            .gap_1()
                            .children(self.sticky_logs.iter().map(|line| {
                                div()
                                    .text_xs()
                                    .text_color(rgb(colors.text))
                                    .child(line.clone())
                            })),
                    ),
            )
    }

    fn render_g7e03_async_spawn(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let accent = self.live_props.accent_color(colors.accent);

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_header(
                colors,
                "ASYNC SPAWN · WeakEntity & Task Drop",
                &format!("{}%", self.async_progress),
                accent,
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        Button::new("g7e03-start")
                            .rounded(px(0.0))
                            .primary()
                            .small()
                            .label("Start cx.spawn Scan")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.async_running = true;
                                this.async_progress = 0;
                                this.async_status = "Scanning hull sectors...".to_string();
                                this.push_event("Async", "Spawned background scan Task<()>", cx);
                                this.async_task = Some(cx.spawn(async move |weak, cx| {
                                    for step in 1..=10 {
                                        cx.background_executor()
                                            .timer(Duration::from_millis(140))
                                            .await;
                                        let ok = weak
                                            .update(cx, |view, cx| {
                                                view.async_progress = step * 10;
                                                if step == 10 {
                                                    view.async_running = false;
                                                    view.async_status =
                                                        "Scan complete (100%)".to_string();
                                                    view.push_event(
                                                        "Async",
                                                        "cx.spawn task completed",
                                                        cx,
                                                    );
                                                } else {
                                                    cx.notify();
                                                }
                                            })
                                            .is_ok();
                                        if !ok {
                                            break;
                                        }
                                    }
                                }));
                            })),
                    )
                    .child(
                        Button::new("g7e03-cancel")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label("Drop Task (Cancel)")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.async_task = None;
                                this.async_running = false;
                                this.async_status = "Task dropped -> cancelled cleanly".to_string();
                                this.push_event("Async", "Dropped Task<()> (cancelled)", cx);
                            })),
                    ),
            )
            .child(
                div()
                    .p_3()
                    .rounded_sm()
                    .bg(rgb(colors.panel))
                    .border_1()
                    .border_color(rgb(colors.line))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(colors.text))
                            .child(self.async_status.clone()),
                    )
                    .child(
                        div()
                            .h(px(10.0))
                            .w_full()
                            .rounded_sm()
                            .bg(rgb(colors.canvas))
                            .child(
                                div()
                                    .h_full()
                                    .w(gpui::relative(f32::from(self.async_progress) / 100.0))
                                    .bg(rgb(if self.async_running {
                                        accent
                                    } else {
                                        colors.success
                                    })),
                            ),
                    ),
            )
    }

    fn render_g7e04_debounced_search(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let accent = self.live_props.accent_color(colors.info);

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_header(
                colors,
                "DEBOUNCED ASYNC SEARCH",
                &format!("gen #{}", self.search_gen),
                accent,
            ))
            .child(
                div().flex().flex_wrap().gap_1().children(
                    ["o2", "airlock", "dish", "reactor", "clear"]
                        .into_iter()
                        .map(|q| {
                            let active = self.search_query == q;
                            Button::new(SharedString::from(format!("g7e04-q-{q}")))
                                .rounded(px(0.0))
                                .small()
                                .when(active, |b| b.primary())
                                .when(!active, |b| b.secondary())
                                .label(q)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let query = if q == "clear" { "" } else { q };
                                    this.search_gen += 1;
                                    let current_gen = this.search_gen;
                                    this.search_query = query.to_string();
                                    let had_pending = this.search_task.is_some();
                                    this.search_status = if had_pending {
                                        format!("Cancelled stale task; debouncing \"{query}\"...")
                                    } else {
                                        format!("Debouncing \"{query}\" (260ms)...")
                                    };
                                    this.push_event("Debounce", this.search_status.clone(), cx);
                                    let q_owned = query.to_string();
                                    this.search_task = Some(cx.spawn(async move |weak, cx| {
                                        cx.background_executor()
                                            .timer(Duration::from_millis(260))
                                            .await;
                                        let _ = weak.update(cx, |view, cx| {
                                            if view.search_gen != current_gen {
                                                return;
                                            }
                                            let catalog = [
                                                "O2-SCRUBBER-01 (Deck A)",
                                                "AIRLOCK-B-SEAL (Deck B)",
                                                "DORSAL-DISH-1420 (Roof)",
                                                "REACTOR-MK9 (Engineering)",
                                            ];
                                            view.search_results = catalog
                                                .iter()
                                                .filter(|item| {
                                                    q_owned.is_empty()
                                                        || item
                                                            .to_ascii_lowercase()
                                                            .contains(&q_owned.to_ascii_lowercase())
                                                })
                                                .map(|s| (*s).to_string())
                                                .collect();
                                            view.search_status = format!(
                                                "Settled gen #{current_gen} ({} results)",
                                                view.search_results.len()
                                            );
                                            view.search_task = None;
                                            view.push_event(
                                                "Debounce",
                                                view.search_status.clone(),
                                                cx,
                                            );
                                        });
                                    }));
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
                    .border_color(rgb(colors.line))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(accent))
                            .child(self.search_status.clone()),
                    )
                    .children(self.search_results.iter().map(|r| {
                        div()
                            .text_xs()
                            .text_color(rgb(colors.text))
                            .child(format!("• {r}"))
                    })),
            )
    }

    fn render_g8e01_custom_element(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let accent = self.live_props.accent_color(colors.accent);
        let bounds_readout = match self.custom_elem_bounds.get() {
            Some(b) => format!(
                "Bounds {{ x:{:.0}, y:{:.0}, w:{:.0}, h:{:.0} }}",
                f32::from(b.origin.x),
                f32::from(b.origin.y),
                f32::from(b.size.width),
                f32::from(b.size.height)
            ),
            None => "Measuring...".to_string(),
        };

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_header(
                colors,
                "CUSTOM Element · 3-Phase Pipeline",
                &bounds_readout,
                accent,
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        Button::new("g8e01-resize")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label(format!(
                                "Fill Width: {:.0}%",
                                self.custom_elem_width_pct * 100.0
                            ))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.custom_elem_width_pct = if this.custom_elem_width_pct >= 0.9 {
                                    0.4
                                } else {
                                    (this.custom_elem_width_pct + 0.25).min(1.0)
                                };
                                this.push_event(
                                    "Element",
                                    format!(
                                        "Custom Element ratio -> {:.0}%",
                                        this.custom_elem_width_pct * 100.0
                                    ),
                                    cx,
                                );
                            })),
                    )
                    .child(
                        Tag::info()
                            .outline()
                            .small()
                            .child("request_layout -> prepaint -> paint"),
                    ),
            )
            .child(PhaseBarElement {
                panel_color: colors.panel,
                fill_ratio: self.custom_elem_width_pct,
                accent,
                bounds_out: self.custom_elem_bounds.clone(),
            })
    }

    fn render_g8e02_multi_window(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let tone = if self.multi_win_alert {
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
                "MULTI-WINDOW COORDINATION",
                &format!("Power {}%", self.multi_win_power),
                tone,
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        Button::new("g8e02-alert")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label(if self.multi_win_alert {
                                "Clear Shared Alert"
                            } else {
                                "Trigger Shared Alert"
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.multi_win_alert = !this.multi_win_alert;
                                this.push_event(
                                    "MultiWindow",
                                    format!("Shared Entity alert = {}", this.multi_win_alert),
                                    cx,
                                );
                            })),
                    )
                    .child(
                        Button::new("g8e02-power")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label("Cycle Power +10%")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.multi_win_power = if this.multi_win_power >= 100 {
                                    60
                                } else {
                                    (this.multi_win_power + 10).min(100)
                                };
                                this.push_event(
                                    "MultiWindow",
                                    format!("Shared Entity power = {}%", this.multi_win_power),
                                    cx,
                                );
                            })),
                    ),
            )
            .child(
                div().flex().flex_wrap().gap_2().children(
                    ["Window #1 · Bridge", "Window #2 · Cryo Bay"]
                        .into_iter()
                        .map(|win_title| {
                            div()
                                .flex_1()
                                .min_w(px(150.0))
                                .p_2()
                                .rounded_sm()
                                .bg(rgb(colors.panel))
                                .border_1()
                                .border_color(rgb(tone))
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(colors.text))
                                        .child(win_title),
                                )
                                .child(div().text_xs().text_color(rgb(tone)).child(
                                    if self.multi_win_alert {
                                        "RED ALERT · Synced"
                                    } else {
                                        "Nominal · Synced"
                                    },
                                ))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(colors.muted))
                                        .child(format!("Core Power: {}%", self.multi_win_power)),
                                )
                        }),
                ),
            )
    }

    fn render_g8e03_testable_store(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let accent = self.live_props.accent_color(colors.success);
        let invariants = [
            (
                "ticks >= alerts",
                self.test_store_ticks >= self.test_store_alerts,
            ),
            (
                "status valid",
                matches!(self.test_store_status, "Idle" | "Nominal" | "Alert"),
            ),
            ("deterministic reducer", true),
        ];

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_header(
                colors,
                "TESTABLE STORE · #[cfg(test)]",
                self.test_store_status,
                accent,
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        Button::new("g8e03-tick")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label("Dispatch(Tick)")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.test_store_ticks += 1;
                                this.test_store_status = "Nominal";
                                this.push_event(
                                    "StoreTest",
                                    format!("ticks -> {}", this.test_store_ticks),
                                    cx,
                                );
                            })),
                    )
                    .child(
                        Button::new("g8e03-alert")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label("Dispatch(Alert)")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.test_store_ticks += 1;
                                this.test_store_alerts += 1;
                                this.test_store_status = "Alert";
                                this.push_event(
                                    "StoreTest",
                                    format!("alerts -> {}", this.test_store_alerts),
                                    cx,
                                );
                            })),
                    )
                    .child(
                        Button::new("g8e03-reset")
                            .rounded(px(0.0))
                            .ghost()
                            .small()
                            .label("Reset Store")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.test_store_ticks = 0;
                                this.test_store_alerts = 0;
                                this.test_store_status = "Idle";
                                this.push_event("StoreTest", "Store reset to Idle", cx);
                            })),
                    ),
            )
            .child(
                div()
                    .p_2()
                    .rounded_sm()
                    .bg(rgb(colors.panel))
                    .border_1()
                    .border_color(rgb(colors.line))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .children(invariants.into_iter().map(|(name, ok)| {
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_xs()
                            .child(
                                div()
                                    .text_color(rgb(colors.text))
                                    .child(format!("assert!({name})")),
                            )
                            .child(Tag::success().outline().small().child(if ok {
                                "PASS"
                            } else {
                                "FAIL"
                            }))
                    })),
            )
    }

    fn render_g8e04_capstone(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let accent = self.live_props.accent_color(colors.info);
        let eff_w = self.effective_viewport_width(window);
        let compact = eff_w < 440.0;
        let sectors = ["All Sectors", "Life Support", "Airlock-B", "Dorsal Dish"];
        let active_sector = sectors[self.capstone_filter % sectors.len()];
        let series: Vec<f32> = if !self.live_props.numeric_series.is_empty() {
            self.live_props.numeric_series.clone()
        } else {
            self.sparkline_series.clone()
        };

        div()
            .id("g8e04-capstone-root")
            .relative()
            .flex()
            .flex_col()
            .gap_3()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.capstone_filter_open {
                        this.capstone_filter_open = false;
                        cx.notify();
                    }
                }),
            )
            .child(section_header(
                colors,
                "CAPSTONE · HELIO-OS MISSION CONSOLE",
                &format!("{active_sector} · {eff_w:.0}px"),
                accent,
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .relative()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                cx.stop_propagation();
                            })
                            .child(
                                Button::new("g8e04-filter-btn")
                                    .rounded(px(0.0))
                                    .secondary()
                                    .small()
                                    .icon(IconName::ChevronDown)
                                    .label(format!("Sector: {active_sector}"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.capstone_filter_open = !this.capstone_filter_open;
                                        cx.notify();
                                    })),
                            )
                            .when(self.capstone_filter_open, |el| {
                                el.child(
                                    div()
                                        .absolute()
                                        .top_full()
                                        .left_0()
                                        .mt_1()
                                        .w(px(170.0))
                                        .child(
                                            deferred(
                                                div()
                                                    .id("g8e04-filter-menu")
                                                    .occlude()
                                                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                                        cx.stop_propagation();
                                                    })
                                                    .p_1()
                                                    .rounded_sm()
                                                    .bg(rgb(colors.panel))
                                                    .border_1()
                                                    .border_color(rgb(accent))
                                                    .shadow_lg()
                                                    .flex()
                                                    .flex_col()
                                                    .children(sectors.into_iter().enumerate().map(
                                                        |(i, s)| {
                                                            div()
                                                        .id(SharedString::from(format!(
                                                            "g8e04-sec-{i}"
                                                        )))
                                                        .cursor_pointer()
                                                        .px_2()
                                                        .py_1()
                                                        .rounded_sm()
                                                        .hover(|st| st.bg(rgb(colors.hover)))
                                                        .text_xs()
                                                        .text_color(rgb(colors.text))
                                                        .on_mouse_down(
                                                            MouseButton::Left,
                                                            cx.listener(move |this, _, _, cx| {
                                                                cx.stop_propagation();
                                                                this.capstone_filter = i;
                                                                this.capstone_filter_open = false;
                                                                this.push_event(
                                                                    "Capstone",
                                                                    format!("Sector -> {s}"),
                                                                    cx,
                                                                );
                                                            }),
                                                        )
                                                        .child(s)
                                                        },
                                                    )),
                                            )
                                            .with_priority(15),
                                        ),
                                )
                            }),
                    )
                    .child(
                        Tag::success()
                            .outline()
                            .small()
                            .child(format!("{} live tokens", self.live_props.colors.len())),
                    ),
            )
            .child(
                div()
                    .flex()
                    .when(compact, |el| el.flex_col())
                    .when(!compact, |el| el.flex_row())
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .p_2()
                            .rounded_sm()
                            .bg(rgb(colors.panel))
                            .border_1()
                            .border_color(rgb(colors.line))
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(accent))
                                    .child("Telemetry Stream"),
                            )
                            .child(
                                canvas(
                                    |_, _, _| {},
                                    move |bounds: Bounds<Pixels>, _, window: &mut Window, _| {
                                        let w = f32::from(bounds.size.width).max(20.0);
                                        let h = f32::from(bounds.size.height).max(20.0);
                                        let mut path = PathBuilder::stroke(px(2.0));
                                        let n = series.len().max(2);
                                        for (i, &val) in series.iter().enumerate() {
                                            let x = bounds.origin.x
                                                + px((i as f32 / (n - 1) as f32) * w);
                                            let norm = (val / 100.0).clamp(0.05, 0.95);
                                            let y = bounds.origin.y + px(h * (1.0 - norm));
                                            if i == 0 {
                                                path.move_to(point(x, y));
                                            } else {
                                                path.line_to(point(x, y));
                                            }
                                        }
                                        if let Ok(built) = path.build() {
                                            window.paint_path(built, rgb(accent));
                                        }
                                    },
                                )
                                .w_full()
                                .h(px(72.0))
                                .rounded_sm()
                                .bg(rgb(colors.canvas)),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h(px(110.0))
                            .rounded_sm()
                            .bg(rgb(colors.panel))
                            .border_1()
                            .border_color(rgb(colors.line))
                            .overflow_hidden()
                            .child(
                                uniform_list(
                                    "g8e04-mini-log",
                                    1_000,
                                    cx.processor(move |_, range: Range<usize>, _, _| {
                                        range
                                            .map(|i| {
                                                div()
                                                    .h(px(22.0))
                                                    .px_2()
                                                    .flex()
                                                    .items_center()
                                                    .justify_between()
                                                    .text_xs()
                                                    .text_color(rgb(colors.text))
                                                    .child(format!(
                                                        "[{active_sector}] Packet #{i:04}"
                                                    ))
                                                    .child(
                                                        div()
                                                            .text_color(rgb(colors.success))
                                                            .child("OK"),
                                                    )
                                            })
                                            .collect()
                                    }),
                                )
                                .size_full(),
                            ),
                    ),
            )
    }
}

struct PhaseBarElement {
    panel_color: u32,
    fill_ratio: f32,
    accent: u32,
    bounds_out: std::rc::Rc<std::cell::Cell<Option<Bounds<Pixels>>>>,
}

impl Element for PhaseBarElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.size.width = gpui::relative(1.0).into();
        style.size.height = px(36.0).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Self::PrepaintState {
        self.bounds_out.set(Some(bounds));
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        _cx: &mut App,
    ) {
        window.paint_quad(fill(bounds, rgb(self.panel_color)));
        let inner_w = f32::from(bounds.size.width) * self.fill_ratio.clamp(0.05, 1.0);
        let fill_bounds = Bounds::new(bounds.origin, size(px(inner_w), bounds.size.height));
        window.paint_quad(fill(fill_bounds, rgba((self.accent << 8) | 0x99)));
    }
}

fn fuzzy_score(query: &str, candidate: &str) -> Option<usize> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return Some(100);
    }
    let c = candidate.to_ascii_lowercase();
    let mut qi = q.chars().peekable();
    let mut score = 0usize;
    let mut streak = 0usize;
    for ch in c.chars() {
        if qi.peek() == Some(&ch) {
            qi.next();
            streak += 1;
            score += 10 + streak * 5;
        } else {
            streak = 0;
        }
    }
    if qi.peek().is_none() {
        Some(score)
    } else {
        None
    }
}
