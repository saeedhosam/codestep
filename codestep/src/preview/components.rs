use super::{PreviewView, ToastSeverity, bounds_badge, section_header};
use gpui::{
    Context, FontWeight, IntoElement, MouseButton, SharedString, Window, deferred, div, prelude::*,
    px, rgb, rgba,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::tag::Tag;
use gpui_component::{IconName, Sizable as _};

impl PreviewView {
    pub(super) fn render_components(
        &mut self,
        lesson_key: &str,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        match lesson_key {
            "g3e01" => self.render_g3e01_badge_component(cx).into_any_element(),
            "g3e02" => self.render_g3e02_panel_card_slots(cx).into_any_element(),
            "g3e03" => self.render_g3e03_toggle_segmented(cx).into_any_element(),
            "g3e04" => self
                .render_g3e04_responsive_split(window, cx)
                .into_any_element(),
            "g4e01" => self.render_g4e01_dropdown_select(cx).into_any_element(),
            "g4e02" => self.render_g4e02_anchored_popover(cx).into_any_element(),
            "g4e03" => self.render_g4e03_modal_dialog(cx).into_any_element(),
            "g4e04" => self.render_g4e04_toast_stack(cx).into_any_element(),
            _ => self.render_g3e01_badge_component(cx).into_any_element(),
        }
    }

    fn render_g3e01_badge_component(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let live_accent = self.live_props.accent_color(colors.info);
        let pad = self.live_props.live_padding(8.0).clamp(4.0, 20.0);
        let radius = self.live_props.live_radius(4.0).clamp(0.0, 16.0);
        let live_label = self
            .live_props
            .string_literals
            .first()
            .cloned()
            .unwrap_or_else(|| "API GATEWAY".to_string());

        let variants = [
            ("Nominal", colors.success),
            ("Caution", colors.warning),
            ("Critical", colors.error),
            ("Live Token", live_accent),
        ];
        let (active_name, active_col) = variants[self.badge_variant_idx % variants.len()];

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_header(
                colors,
                "STATELESS COMPONENT · RenderOnce Badge",
                active_name,
                active_col,
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        Button::new("g3e01-cycle-variant")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label("Cycle Variant")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.badge_variant_idx = (this.badge_variant_idx + 1) % 4;
                                this.push_event(
                                    "Component",
                                    format!("Badge variant -> #{}", this.badge_variant_idx),
                                    cx,
                                );
                            })),
                    )
                    .child(
                        Button::new("g3e01-toggle-outline")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label(if self.badge_outline {
                                "Style: Outline"
                            } else {
                                "Style: Filled"
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.badge_outline = !this.badge_outline;
                                this.push_event(
                                    "Component",
                                    format!("Badge outline = {}", this.badge_outline),
                                    cx,
                                );
                            })),
                    ),
            )
            .child(
                div()
                    .p(px(pad))
                    .rounded(px(radius))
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
                    .gap_2()
                    .when(self.show_bounds, |el| {
                        el.child(bounds_badge(
                            colors,
                            format!("p:{pad:.0}px · r:{radius:.0}px"),
                        ))
                    })
                    .child(div().flex().flex_wrap().items_center().gap_2().children(
                        variants.iter().enumerate().map(|(idx, (name, col))| {
                            let selected = idx == self.badge_variant_idx % variants.len();
                            let label = if idx == 3 { live_label.as_str() } else { *name };
                            div()
                                .px(px((pad * 0.8).clamp(6.0, 16.0)))
                                .py(px((pad * 0.4).clamp(2.0, 10.0)))
                                .rounded(px(radius))
                                .bg(if self.badge_outline {
                                    rgba((*col << 8) | 0x18)
                                } else {
                                    rgb(*col)
                                })
                                .border_1()
                                .border_color(if selected {
                                    rgb(colors.text)
                                } else {
                                    rgb(*col)
                                })
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(if self.badge_outline {
                                    rgb(*col)
                                } else {
                                    rgb(colors.canvas)
                                })
                                .child(label.to_string())
                        }),
                    )),
            )
    }

    fn render_g3e02_panel_card_slots(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let accent = self.live_props.accent_color(colors.accent);
        let heading = self.live_props.live_heading("Request Queue");
        let pad = self.live_props.live_padding(12.0).clamp(6.0, 24.0);
        let gap = self.live_props.live_gap(8.0).clamp(4.0, 20.0);

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_header(
                colors,
                "SLOT COMPOSITION · ParentElement PanelCard",
                &format!("{} child slots", self.card_items),
                accent,
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        Button::new("g3e02-toggle-footer")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label(if self.card_show_footer {
                                "Footer Slot: ON"
                            } else {
                                "Footer Slot: OFF"
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.card_show_footer = !this.card_show_footer;
                                this.push_event(
                                    "Slots",
                                    format!("PanelCard footer = {}", this.card_show_footer),
                                    cx,
                                );
                            })),
                    )
                    .child(
                        Button::new("g3e02-add-child")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label("Add Child")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.card_items = (this.card_items % 4) + 1;
                                this.push_event(
                                    "Slots",
                                    format!("PanelCard children = {}", this.card_items),
                                    cx,
                                );
                            })),
                    ),
            )
            .child(
                div()
                    .p(px(pad))
                    .rounded_md()
                    .bg(rgb(colors.panel))
                    .border_1()
                    .border_color(if self.show_bounds {
                        rgb(colors.info)
                    } else {
                        rgba((accent << 8) | 0x55)
                    })
                    .when(self.show_bounds, |el| el.border_dashed())
                    .flex()
                    .flex_col()
                    .gap(px(gap))
                    .when(self.show_bounds, |el| {
                        el.child(bounds_badge(
                            colors,
                            format!("PanelCard · p:{pad:.0} · gap:{gap:.0}"),
                        ))
                    })
                    // Header slot
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .pb_2()
                            .border_b_1()
                            .border_color(rgb(colors.line))
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(colors.text))
                                    .child(heading),
                            )
                            .child(Tag::info().outline().small().child("header slot")),
                    )
                    // Body .children(...) slot
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .children((0..self.card_items).map(|i| {
                                div()
                                    .p_2()
                                    .rounded_sm()
                                    .bg(rgb(colors.hover))
                                    .border_1()
                                    .border_color(if self.show_bounds {
                                        rgb(colors.warning)
                                    } else {
                                        rgba(0xFFFFFF10)
                                    })
                                    .when(self.show_bounds, |el| el.border_dashed())
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .text_xs()
                                    .text_color(rgb(colors.text))
                                    .child(format!("Child Slot #{}: Metric", i + 1))
                                    .child(div().text_color(rgb(colors.success)).child("100%"))
                            })),
                    )
                    // Optional footer slot
                    .when(self.card_show_footer, |el| {
                        el.child(
                            div()
                                .pt_2()
                                .border_t_1()
                                .border_color(rgb(colors.line))
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(colors.muted))
                                        .child("footer slot"),
                                )
                                .child(Tag::success().outline().small().child("Mounted")),
                        )
                    }),
            )
    }

    fn render_g3e03_toggle_segmented(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let accent = self.live_props.accent_color(colors.accent);
        let segments: Vec<String> = if self.live_props.dropdown_options.len() >= 2 {
            self.live_props
                .dropdown_options
                .iter()
                .take(4)
                .cloned()
                .collect()
        } else {
            vec![
                "Overview".to_string(),
                "Latency".to_string(),
                "Network".to_string(),
            ]
        };
        let active_seg = self.segmented_idx % segments.len();

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_header(
                colors,
                "INTERACTIVE CONTROLS · Toggle & Segmented",
                &segments[active_seg],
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
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .child(
                                Button::new("g3e03-toggle-a")
                                    .rounded(px(0.0))
                                    .small()
                                    .when(self.toggle_a, |b| b.primary())
                                    .when(!self.toggle_a, |b| b.secondary())
                                    .label(if self.toggle_a {
                                        "Auto Refresh: ON"
                                    } else {
                                        "Auto Refresh: OFF"
                                    })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.toggle_a = !this.toggle_a;
                                        this.push_event(
                                            "Control",
                                            format!("Auto Refresh -> {}", this.toggle_a),
                                            cx,
                                        );
                                    })),
                            )
                            .child(
                                Button::new("g3e03-toggle-b")
                                    .rounded(px(0.0))
                                    .small()
                                    .when(self.toggle_b, |b| b.primary())
                                    .when(!self.toggle_b, |b| b.secondary())
                                    .label(if self.toggle_b {
                                        "Background Polling: ON"
                                    } else {
                                        "Background Polling: OFF"
                                    })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.toggle_b = !this.toggle_b;
                                        this.push_event(
                                            "Control",
                                            format!("Background Polling -> {}", this.toggle_b),
                                            cx,
                                        );
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .p_1()
                            .rounded_sm()
                            .bg(rgb(colors.canvas))
                            .border_1()
                            .border_color(rgb(colors.line))
                            .gap_1()
                            .children(segments.iter().enumerate().map(|(idx, label)| {
                                let selected = idx == active_seg;
                                Button::new(SharedString::from(format!("g3e03-seg-{idx}")))
                                    .rounded(px(0.0))
                                    .small()
                                    .when(selected, |b| b.primary())
                                    .when(!selected, |b| b.ghost())
                                    .label(label.clone())
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.segmented_idx = idx;
                                        this.push_event(
                                            "Segmented",
                                            format!("Selected segment #{idx}"),
                                            cx,
                                        );
                                    }))
                            })),
                    ),
            )
    }

    fn render_g3e04_responsive_split(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let colors = self.colors();
        let accent = self.live_props.accent_color(colors.info);
        let eff_w = self.effective_viewport_width(window);
        let is_compact = eff_w < 440.0;
        let is_wide = eff_w >= 640.0;
        let mode_label = if is_compact {
            "Stacked (<440px)"
        } else if is_wide {
            "3-Column Wide (>=640px)"
        } else {
            "2-Pane Split (440–639px)"
        };

        let items = [
            ("API Gateway", "101 ms", "API"),
            ("Background Queue", "Sealed", "Worker"),
            ("Storage", "99.9% uptime", "Storage"),
        ];
        let selected = self.split_selected % items.len();
        let (sel_name, sel_val, sel_loc) = items[selected];

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_header(
                colors,
                "RESPONSIVE SPLIT PANE",
                &format!("{eff_w:.0}px · {mode_label}"),
                accent,
            ))
            .child(
                div()
                    .p_2()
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
                    .when(is_compact, |el| el.flex_col())
                    .when(!is_compact, |el| el.flex_row())
                    .gap_2()
                    .child(
                        div()
                            .when(!is_compact, |el| el.w(px(150.0)).flex_shrink_0())
                            .flex()
                            .flex_col()
                            .gap_1()
                            .children(items.iter().enumerate().map(|(idx, (name, _, _))| {
                                let active = idx == selected;
                                div()
                                    .id(SharedString::from(format!("g3e04-nav-{idx}")))
                                    .cursor_pointer()
                                    .px_2()
                                    .py_1()
                                    .rounded_sm()
                                    .bg(if active {
                                        rgba((accent << 8) | 0x26)
                                    } else {
                                        rgb(colors.hover)
                                    })
                                    .border_1()
                                    .border_color(if active {
                                        rgb(accent)
                                    } else {
                                        rgb(colors.line)
                                    })
                                    .text_xs()
                                    .font_weight(if active {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::NORMAL
                                    })
                                    .text_color(rgb(colors.text))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _, _, cx| {
                                            this.split_selected = idx;
                                            this.push_event(
                                                "SplitPane",
                                                format!("Selected pane item #{idx}"),
                                                cx,
                                            );
                                        }),
                                    )
                                    .child(*name)
                            })),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .p_2()
                            .rounded_sm()
                            .bg(rgb(colors.canvas))
                            .border_1()
                            .border_color(rgb(colors.line))
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(accent))
                                    .child(sel_name),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(colors.text))
                                    .child(format!("Reading: {sel_val} · Group: {sel_loc}")),
                            ),
                    )
                    .when(is_wide, |el| {
                        el.child(
                            div()
                                .w(px(140.0))
                                .flex_shrink_0()
                                .p_2()
                                .rounded_sm()
                                .bg(rgb(colors.hover))
                                .border_1()
                                .border_color(rgb(colors.line))
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(colors.success))
                                        .child("Inspector Rail"),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(colors.muted))
                                        .child("Visible when width >= 640px"),
                                ),
                        )
                    }),
            )
    }

    fn render_g4e01_dropdown_select(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let accent = self.live_props.accent_color(colors.accent);
        let options: Vec<String> = if !self.live_props.dropdown_options.is_empty() {
            self.live_props.dropdown_options.clone()
        } else {
            vec![
                "API · Gateway".to_string(),
                "Queue · Worker".to_string(),
                "Storage · Database".to_string(),
                "UI · Renderer".to_string(),
            ]
        };
        let selected_idx = self.dropdown_selected % options.len();
        let selected_label = options[selected_idx].clone();

        div()
            .id("g4e01-outside-dismiss")
            .min_h(px(210.0))
            .flex()
            .flex_col()
            .gap_3()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.dropdown_open {
                        this.dropdown_open = false;
                        this.push_event("Dropdown", "Dismissed via click-outside", cx);
                    }
                }),
            )
            .child(section_header(
                colors,
                "DROPDOWN SELECT · deferred + occlude",
                &format!("{} options", options.len()),
                accent,
            ))
            .child(
                div()
                    .relative()
                    .w(px(260.0))
                    .max_w_full()
                    .child(
                        div()
                            .id("g4e01-dropdown-trigger")
                            .cursor_pointer()
                            .px_3()
                            .py_2()
                            .rounded_sm()
                            .bg(rgb(colors.panel))
                            .border_1()
                            .border_color(if self.dropdown_open {
                                rgb(accent)
                            } else {
                                rgb(colors.line)
                            })
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.dropdown_open = !this.dropdown_open;
                                    this.push_event(
                                        "Dropdown",
                                        if this.dropdown_open {
                                            "Opened dropdown menu"
                                        } else {
                                            "Closed dropdown menu"
                                        },
                                        cx,
                                    );
                                }),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(colors.text))
                                    .truncate()
                                    .child(selected_label),
                            )
                            .child(
                                gpui_component::Icon::new(if self.dropdown_open {
                                    IconName::ChevronDown
                                } else {
                                    IconName::ChevronRight
                                })
                                .text_color(rgb(colors.muted)),
                            ),
                    )
                    .when(self.dropdown_open, |el| {
                        el.child(
                            div().absolute().top_full().left_0().mt_1().w_full().child(
                                deferred(
                                    div()
                                        .id("g4e01-dropdown-menu")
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
                                        .gap(px(2.0))
                                        .children(options.iter().enumerate().map(|(idx, opt)| {
                                            let is_sel = idx == selected_idx;
                                            div()
                                                .id(SharedString::from(format!("g4e01-opt-{idx}")))
                                                .cursor_pointer()
                                                .px_2()
                                                .py_1()
                                                .rounded_sm()
                                                .bg(if is_sel {
                                                    rgba((accent << 8) | 0x26)
                                                } else {
                                                    rgba(0x00000000)
                                                })
                                                .hover(|s| s.bg(rgb(colors.hover)))
                                                .text_xs()
                                                .text_color(if is_sel {
                                                    rgb(accent)
                                                } else {
                                                    rgb(colors.text)
                                                })
                                                .on_mouse_down(
                                                    MouseButton::Left,
                                                    cx.listener(move |this, _, _, cx| {
                                                        cx.stop_propagation();
                                                        this.dropdown_selected = idx;
                                                        this.dropdown_open = false;
                                                        this.push_event(
                                                            "Dropdown",
                                                            format!("Selected option #{idx}"),
                                                            cx,
                                                        );
                                                    }),
                                                )
                                                .child(opt.clone())
                                        })),
                                )
                                .with_priority(15),
                            ),
                        )
                    }),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(colors.muted))
                    .child("Tip: click outside the menu to test backdrop dismissal."),
            )
    }

    fn render_g4e02_anchored_popover(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let accent = self.live_props.accent_color(colors.info);
        let targets = [
            ("Render Worker", "Frame time: 16 ms · Queue idle"),
            ("API Gateway", "Request rate: 18.4/s · Cache hit 94%"),
        ];
        let (t_name, t_desc) = targets[self.popover_anchor_idx % targets.len()];

        div()
            .id("g4e02-popover-canvas")
            .min_h(px(190.0))
            .flex()
            .flex_col()
            .gap_3()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.popover_open {
                        this.popover_open = false;
                        this.push_event("Popover", "Closed popover", cx);
                    }
                }),
            )
            .child(section_header(
                colors,
                "ANCHORED POPOVER & TOOLTIP",
                if self.popover_open {
                    "Open (0px shift)"
                } else {
                    "Closed"
                },
                accent,
            ))
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .children(targets.into_iter().enumerate().map(|(idx, (label, _))| {
                        let active = self.popover_open && self.popover_anchor_idx == idx;
                        div()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                cx.stop_propagation();
                            })
                            .child(
                                Button::new(SharedString::from(format!("g4e02-anchor-{idx}")))
                                    .rounded(px(0.0))
                                    .small()
                                    .when(active, |b| b.primary())
                                    .when(!active, |b| b.secondary())
                                    .label(format!("Inspect {label}"))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if this.popover_open && this.popover_anchor_idx == idx {
                                            this.popover_open = false;
                                        } else {
                                            this.popover_anchor_idx = idx;
                                            this.popover_open = true;
                                        }
                                        this.push_event(
                                            "Popover",
                                            format!("Popover -> {label} ({})", this.popover_open),
                                            cx,
                                        );
                                    })),
                            )
                    }))
                    .when(self.popover_open, |el| {
                        el.child(
                            div()
                                .absolute()
                                .top(px(36.0))
                                .left(px(if self.popover_anchor_idx == 0 {
                                    0.0
                                } else {
                                    136.0
                                }))
                                .child(
                                    deferred(
                                        div()
                                            .id("g4e02-popover-card")
                                            .occlude()
                                            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                                cx.stop_propagation();
                                            })
                                            .w(px(240.0))
                                            .p_3()
                                            .rounded_sm()
                                            .bg(rgb(colors.panel))
                                            .border_1()
                                            .border_color(rgb(accent))
                                            .shadow_lg()
                                            .flex()
                                            .flex_col()
                                            .gap_1()
                                            .child(
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .justify_between()
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .text_color(rgb(accent))
                                                            .child(t_name),
                                                    )
                                                    .child(
                                                        Button::new("g4e02-close")
                                                            .rounded(px(0.0))
                                                            .ghost()
                                                            .xsmall()
                                                            .icon(IconName::Close)
                                                            .on_click(cx.listener(
                                                                |this, _, _, cx| {
                                                                    this.popover_open = false;
                                                                    this.push_event(
                                                                        "Popover",
                                                                        "Closed via button",
                                                                        cx,
                                                                    );
                                                                },
                                                            )),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(rgb(colors.text))
                                                    .child(t_desc),
                                            ),
                                    )
                                    .with_priority(16),
                                ),
                        )
                    }),
            )
    }

    fn render_g4e03_modal_dialog(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let accent = self.live_props.accent_color(colors.error);

        div()
            .relative()
            .min_h(px(210.0))
            .flex()
            .flex_col()
            .gap_3()
            .child(section_header(
                colors,
                "MODAL DIALOG & FOCUS RESTORE",
                if self.modal_open {
                    "Modal Active"
                } else {
                    "Idle"
                },
                accent,
            ))
            .child(
                div()
                    .p_3()
                    .rounded_md()
                    .bg(rgb(colors.panel))
                    .border_1()
                    .border_color(rgb(colors.line))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        Button::new("g4e03-open-modal")
                            .rounded(px(0.0))
                            .danger()
                            .small()
                            .label("Open Reset Dialog")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.modal_open = true;
                                this.modal_focus_restored = false;
                                this.push_event("Modal", "Opened ResetDialog (priority 20)", cx);
                            })),
                    )
                    .child(if self.modal_confirmed {
                        Tag::success().outline().small().child("Reset Confirmed")
                    } else if self.modal_focus_restored {
                        Tag::info().outline().small().child("Focus Restored")
                    } else {
                        Tag::secondary().outline().small().child("Ready")
                    }),
            )
            .when(self.modal_open, |el| {
                el.child(
                    div().absolute().inset_0().child(
                        deferred(
                            div()
                                .id("g4e03-backdrop")
                                .occlude()
                                .size_full()
                                .bg(rgba(0x05070BCC))
                                .flex()
                                .items_center()
                                .justify_center()
                                .p_3()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| {
                                        cx.stop_propagation();
                                        this.modal_open = false;
                                        this.modal_focus_restored = true;
                                        this.push_event(
                                            "Modal",
                                            "Dismissed via backdrop; focus restored",
                                            cx,
                                        );
                                    }),
                                )
                                .child(
                                    div()
                                        .id("g4e03-dialog-card")
                                        .occlude()
                                        .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                            cx.stop_propagation();
                                        })
                                        .w(px(280.0))
                                        .max_w_full()
                                        .p_3()
                                        .rounded_sm()
                                        .bg(rgb(colors.panel))
                                        .border_1()
                                        .border_color(rgb(accent))
                                        .shadow_lg()
                                        .flex()
                                        .flex_col()
                                        .gap_2()
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(rgb(accent))
                                                .child("Reset Dashboard Settings"),
                                        )
                                        .child(
                                            div().text_xs().text_color(rgb(colors.text)).child(
                                                "This resets the sample dashboard settings.",
                                            ),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .justify_end()
                                                .gap_2()
                                                .pt_1()
                                                .child(
                                                    Button::new("g4e03-cancel")
                                                        .rounded(px(0.0))
                                                        .secondary()
                                                        .small()
                                                        .label("Cancel")
                                                        .on_click(cx.listener(|this, _, _, cx| {
                                                            this.modal_open = false;
                                                            this.modal_focus_restored = true;
                                                            this.push_event(
                                                                "Modal",
                                                                "Cancelled; focus restored",
                                                                cx,
                                                            );
                                                        })),
                                                )
                                                .child(
                                                    Button::new("g4e03-confirm")
                                                        .rounded(px(0.0))
                                                        .danger()
                                                        .small()
                                                        .label("Confirm")
                                                        .on_click(cx.listener(|this, _, _, cx| {
                                                            this.modal_open = false;
                                                            this.modal_confirmed = true;
                                                            this.modal_focus_restored = true;
                                                            this.push_event(
                                                                "Modal",
                                                                "Confirmed reset",
                                                                cx,
                                                            );
                                                        })),
                                                ),
                                        ),
                                ),
                        )
                        .with_priority(20),
                    ),
                )
            })
    }

    fn render_g4e04_toast_stack(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let accent = self.live_props.accent_color(colors.success);
        let visible_toasts: Vec<_> = self.toasts.iter().rev().take(3).cloned().collect();

        div()
            .relative()
            .min_h(px(210.0))
            .flex()
            .flex_col()
            .gap_3()
            .child(section_header(
                colors,
                "TOAST STACK · Bounded Queue (max 3)",
                &format!("{} queued", self.toasts.len()),
                accent,
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        Button::new("g4e04-push-ok")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label("+ Success")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.push_toast(ToastSeverity::Success, "API gateway online", cx);
                            })),
                    )
                    .child(
                        Button::new("g4e04-push-warn")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label("+ Warning")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.push_toast(
                                    ToastSeverity::Warning,
                                    "Latency increased by 12 ms",
                                    cx,
                                );
                            })),
                    )
                    .child(
                        Button::new("g4e04-push-err")
                            .rounded(px(0.0))
                            .secondary()
                            .small()
                            .label("+ Error")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.push_toast(
                                    ToastSeverity::Error,
                                    "Background queue unavailable",
                                    cx,
                                );
                            })),
                    )
                    .child(
                        Button::new("g4e04-clear-toasts")
                            .rounded(px(0.0))
                            .ghost()
                            .small()
                            .label("Clear")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.toasts.clear();
                                this.push_event("Toast", "Cleared notification queue", cx);
                            })),
                    ),
            )
            .when(!visible_toasts.is_empty(), |el| {
                el.child(
                    div().absolute().bottom(px(8.0)).right(px(8.0)).child(
                        deferred(
                            div()
                                .id("g4e04-toast-stack")
                                .occlude()
                                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                    cx.stop_propagation();
                                })
                                .w(px(230.0))
                                .flex()
                                .flex_col()
                                .gap_1()
                                .children(visible_toasts.into_iter().map(|toast| {
                                    let col = toast.severity.color(colors);
                                    let id = toast.id;
                                    div()
                                        .p_2()
                                        .rounded_sm()
                                        .bg(rgb(colors.panel))
                                        .border_1()
                                        .border_color(rgb(col))
                                        .shadow_md()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .gap_2()
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(rgb(col))
                                                .truncate()
                                                .child(format!("#{} {}", toast.id, toast.message)),
                                        )
                                        .child(
                                            Button::new(SharedString::from(format!(
                                                "g4e04-dismiss-{id}"
                                            )))
                                            .rounded(px(0.0))
                                            .ghost()
                                            .xsmall()
                                            .icon(IconName::Close)
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.toasts.retain(|t| t.id != id);
                                                this.push_event(
                                                    "Toast",
                                                    format!("Dismissed toast #{id}"),
                                                    cx,
                                                );
                                            })),
                                        )
                                })),
                        )
                        .with_priority(25),
                    ),
                )
            })
    }
}
