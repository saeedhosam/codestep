use gpui::{
    Bounds, Context, FontWeight, MouseButton, PathBuilder, Pixels, Render, SharedString, Window,
    canvas, deferred, div, fill, point, prelude::*, px, rgb, rgba, size,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum AlertTheme {
    Nominal,
    Caution,
    RedAlert,
}

impl AlertTheme {
    fn label(self) -> &'static str {
        match self {
            Self::Nominal => "Nominal",
            Self::Caution => "Caution",
            Self::RedAlert => "Red Alert",
        }
    }

    fn accent(self) -> u32 {
        match self {
            Self::Nominal => 0x22D3EE,
            Self::Caution => 0xFBBF24,
            Self::RedAlert => 0xF43F5E,
        }
    }

    fn surface_tint(self) -> u32 {
        match self {
            Self::Nominal => 0x09131C,
            Self::Caution => 0x16120B,
            Self::RedAlert => 0x1A0C12,
        }
    }

    fn card_tint(self) -> u32 {
        match self {
            Self::Nominal => 0x0F1E2B,
            Self::Caution => 0x211B11,
            Self::RedAlert => 0x26131B,
        }
    }
}

#[derive(Clone)]
struct Subsystem {
    name: &'static str,
    code: &'static str,
    sector: &'static str,
    status: &'static str,
    load: &'static str,
    notes: &'static str,
    online: bool,
    radar_pos: (f32, f32),
}

fn default_subsystems() -> Vec<Subsystem> {
    vec![
        Subsystem {
            name: "Life Support",
            code: "O2-SCRUBBER-01",
            sector: "Deck A",
            status: "Stable",
            load: "101.3 kPa",
            notes: "Oxygen scrubbers and thermal loops online across Bridge and Cryo-Bay.",
            online: true,
            radar_pos: (-0.42, -0.35),
        },
        Subsystem {
            name: "Airlock-B Seal",
            code: "BULKHEAD-L3",
            sector: "Deck B",
            status: "Locked",
            load: "14 min O2",
            notes: "Manual Level-3 override engaged from Deck A terminal at 03:14 ship-time.",
            online: false,
            radar_pos: (0.48, -0.22),
        },
        Subsystem {
            name: "Deep-Space Dish",
            code: "COMMS-1420",
            sector: "Dorsal Array",
            status: "Tracking",
            load: "1420.4 MHz",
            notes: "Locked onto repeating encrypted distress beacon 12 km off port bow.",
            online: true,
            radar_pos: (-0.28, 0.44),
        },
        Subsystem {
            name: "Warp Core",
            code: "REACTOR-MK9",
            sector: "Engineering",
            status: "Standby",
            load: "3,400 kN",
            notes: "Three starboard thruster valves queued for triage before slingshot burn.",
            online: false,
            radar_pos: (0.36, 0.38),
        },
    ]
}

impl Default for PreviewView {
    fn default() -> Self {
        Self::new()
    }
}

pub struct PreviewView {
    season_idx: usize,
    ep_idx: usize,
    ep_id: String,
    ep_title: String,
    ep_subtitle: String,
    systems: Vec<Subsystem>,
    selected_idx: usize,
    theme: AlertTheme,
    sync_active: bool,
    pulse_phase: f32,
    last_event: SharedString,
    quick_note_open: bool,
    quick_note_draft: usize,
    // Interactive Season 2–7 module state
    s2_modal_open: bool,
    s2_toast_count: usize,
    s2_accordion_open: bool,
    s3_ledger_row: usize,
    s3_grid_view: bool,
    s4_burn_kn: u32,
    s4_tags: Vec<&'static str>,
    s5_zoom_pct: u32,
    s5_triage_col: usize,
    s6_history_step: usize,
    s6_reactor_pct: u32,
    s7_a11y_rings: bool,
    s7_renders: usize,
}

impl PreviewView {
    pub fn new() -> Self {
        Self {
            season_idx: 0,
            ep_idx: 0,
            ep_id: "s1e01".to_string(),
            ep_title: "Cold Boot Shell".to_string(),
            ep_subtitle: "fn main(), open_window, Render, & Subsystem Card".to_string(),
            systems: default_subsystems(),
            selected_idx: 0,
            theme: AlertTheme::Nominal,
            sync_active: true,
            pulse_phase: 0.0,
            last_event: SharedString::from("HELIO-OS bridge bus initialized"),
            quick_note_open: false,
            quick_note_draft: 0,
            s2_modal_open: false,
            s2_toast_count: 0,
            s2_accordion_open: true,
            s3_ledger_row: 1,
            s3_grid_view: false,
            s4_burn_kn: 3400,
            s4_tags: vec!["Helios-Cipher", "Priority-1", "Future-Stamp"],
            s5_zoom_pct: 150,
            s5_triage_col: 1,
            s6_history_step: 2,
            s6_reactor_pct: 84,
            s7_a11y_rings: true,
            s7_renders: 1,
        }
    }

    pub fn set_episode(
        &mut self,
        season_idx: usize,
        ep_idx: usize,
        ep_id: String,
        ep_title: String,
        ep_subtitle: String,
        cx: &mut Context<Self>,
    ) {
        self.season_idx = season_idx;
        self.ep_idx = ep_idx;
        self.ep_id = ep_id;
        self.ep_title = ep_title;
        self.ep_subtitle = ep_subtitle;
        let stage = self.stage();
        if stage < 2 {
            self.theme = AlertTheme::Nominal;
        }
        if stage < 7 {
            self.quick_note_open = false;
        }
        self.last_event = SharedString::from(format!(
            "Loaded S{:02}E{:02} · {}",
            self.season_idx + 1,
            self.ep_idx + 1,
            self.ep_title
        ));
        cx.notify();
    }

    fn stage(&self) -> usize {
        if self.season_idx == 0 {
            self.ep_idx.min(6)
        } else {
            7
        }
    }

    fn episode_badge(&self) -> String {
        format!(
            "S{:02} E{:02} · {}",
            self.season_idx + 1,
            self.ep_idx + 1,
            self.ep_title
        )
    }

    fn observed_count(&self) -> usize {
        self.systems.iter().filter(|s| s.online).count()
    }

    fn toggle_observed(&mut self, idx: usize, cx: &mut Context<Self>) {
        if let Some(spec) = self.systems.get_mut(idx) {
            spec.online = !spec.online;
            let state = if spec.online { "Online" } else { "Offline" };
            self.last_event = SharedString::from(format!("Marked {} -> {}", spec.name, state));
            cx.notify();
        }
    }

    fn select_specimen(&mut self, idx: usize, cx: &mut Context<Self>) {
        if idx < self.systems.len() {
            self.selected_idx = idx;
            let name = self.systems[idx].name;
            self.last_event = SharedString::from(format!("Selected {}", name));
            cx.notify();
        }
    }

    fn step_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        let len = self.systems.len() as isize;
        if len == 0 {
            return;
        }
        let next = (self.selected_idx as isize + delta).rem_euclid(len) as usize;
        self.select_specimen(next, cx);
    }

    fn render_header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let stage = self.stage();
        let accent = self.theme.accent();
        let can_theme = stage >= 2;
        let can_nav = stage >= 3;
        let has_sync = stage >= 4;
        let is_v1 = stage >= 7;

        let pulse_alpha = if self.sync_active {
            let s = (self.pulse_phase.sin() * 0.5 + 0.5).clamp(0.25, 1.0);
            ((s * 255.0) as u32) | (accent << 8)
        } else {
            0x64748BFF
        };

        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap_2()
            .pb_3()
            .border_b_1()
            .border_color(rgba(0xFFFFFF18))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .w(px(10.0))
                                    .h(px(10.0))
                                    .rounded_full()
                                    .bg(rgb(accent)),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(0xF1F5F9))
                                    .child("HELIO-OS"),
                            )
                            .child(
                                div()
                                    .px_2()
                                    .py(px(2.0))
                                    .rounded_sm()
                                    .bg(rgba(0xFFFFFF10))
                                    .text_xs()
                                    .text_color(rgb(accent))
                                    .child(self.episode_badge()),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .when(is_v1, |el| {
                                el.child(
                                    div()
                                        .px_2()
                                        .py(px(3.0))
                                        .rounded_sm()
                                        .bg(rgba(0x34D39922))
                                        .border_1()
                                        .border_color(rgba(0x34D39955))
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(0x34D399))
                                        .child(format!(
                                            "{} / {} Online",
                                            self.observed_count(),
                                            self.systems.len()
                                        )),
                                )
                                .child(
                                    div()
                                        .id("preview-quick-note-btn")
                                        .cursor_pointer()
                                        .px_2()
                                        .py(px(3.0))
                                        .rounded_sm()
                                        .bg(rgb(accent))
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(0x06100C))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, _, _, cx| {
                                                this.quick_note_open = !this.quick_note_open;
                                                cx.notify();
                                            }),
                                        )
                                        .child("Bridge Log"),
                                )
                            })
                            .when(has_sync, |el| {
                                el.child(
                                    div()
                                        .id("preview-sync-toggle")
                                        .cursor_pointer()
                                        .flex()
                                        .items_center()
                                        .gap(px(6.0))
                                        .px_2()
                                        .py(px(3.0))
                                        .rounded_sm()
                                        .bg(rgba(0xFFFFFF10))
                                        .border_1()
                                        .border_color(rgba(0xFFFFFF20))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, _, _, cx| {
                                                this.sync_active = !this.sync_active;
                                                this.last_event = SharedString::from(
                                                    if this.sync_active {
                                                        "Hull telemetry resumed"
                                                    } else {
                                                        "Hull telemetry paused"
                                                    },
                                                );
                                                cx.notify();
                                            }),
                                        )
                                        .child(
                                            div()
                                                .w(px(8.0))
                                                .h(px(8.0))
                                                .rounded_full()
                                                .bg(rgba(pulse_alpha)),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(rgb(0xCBD5E1))
                                                .child(if self.sync_active {
                                                    "Telemetry: Live"
                                                } else {
                                                    "Telemetry: Paused"
                                                }),
                                        ),
                                )
                            }),
                    ),
            )
            .when(can_theme || can_nav, |el| {
                el.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .when(can_theme, |row| {
                            row.child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(0x94A3B8))
                                            .mr_1()
                                            .child("Alert:"),
                                    )
                                    .children([
                                        AlertTheme::Nominal,
                                        AlertTheme::Caution,
                                        AlertTheme::RedAlert,
                                    ].into_iter().map(|theme| {
                                        let active = self.theme == theme;
                                        let t_accent = theme.accent();
                                        div()
                                            .id(SharedString::from(format!(
                                                "biome-{}",
                                                theme.label()
                                            )))
                                            .cursor_pointer()
                                            .px_2()
                                            .py(px(2.0))
                                            .rounded_sm()
                                            .text_xs()
                                            .font_weight(if active {
                                                FontWeight::SEMIBOLD
                                            } else {
                                                FontWeight::NORMAL
                                            })
                                            .bg(if active {
                                                rgba((t_accent << 8) | 0x2E)
                                            } else {
                                                rgba(0xFFFFFF08)
                                            })
                                            .border_1()
                                            .border_color(if active {
                                                rgb(t_accent)
                                            } else {
                                                rgba(0xFFFFFF18)
                                            })
                                            .text_color(if active {
                                                rgb(t_accent)
                                            } else {
                                                rgb(0x94A3B8)
                                            })
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(move |this, _, _, cx| {
                                                    this.theme = theme;
                                                    this.last_event = SharedString::from(format!(
                                                        "Alert mode -> {}",
                                                        theme.label()
                                                    ));
                                                    cx.notify();
                                                }),
                                            )
                                            .child(theme.label())
                                    })),
                            )
                        })
                        .when(can_nav, |row| {
                            row.child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .child(
                                        div()
                                            .id("preview-prev-btn")
                                            .cursor_pointer()
                                            .px_2()
                                            .py(px(2.0))
                                            .rounded_sm()
                                            .bg(rgba(0xFFFFFF10))
                                            .border_1()
                                            .border_color(rgba(0xFFFFFF20))
                                            .text_xs()
                                            .text_color(rgb(0xE2E8F0))
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(|this, _, _, cx| {
                                                    this.step_selection(-1, cx);
                                                }),
                                            )
                                            .child("Prev"),
                                    )
                                    .child(
                                        div()
                                            .id("preview-next-btn")
                                            .cursor_pointer()
                                            .px_2()
                                            .py(px(2.0))
                                            .rounded_sm()
                                            .bg(rgba(0xFFFFFF10))
                                            .border_1()
                                            .border_color(rgba(0xFFFFFF20))
                                            .text_xs()
                                            .text_color(rgb(0xE2E8F0))
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(|this, _, _, cx| {
                                                    this.step_selection(1, cx);
                                                }),
                                            )
                                            .child("Next"),
                                    ),
                            )
                        }),
                )
            })
    }

    fn render_specimen_card(
        &self,
        idx: usize,
        spec: &Subsystem,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let stage = self.stage();
        let accent = self.theme.accent();
        let card_bg = if stage < 2 {
            0x11151E
        } else {
            self.theme.card_tint()
        };
        let can_toggle = stage >= 1;
        let can_theme = stage >= 2;
        let can_select = stage >= 3;
        let is_selected = can_select && self.selected_idx == idx;

        let border_col = if is_selected {
            rgb(accent)
        } else if stage == 1 {
            rgb(if spec.online { 0x34D399 } else { 0x1E2430 })
        } else if stage == 0 {
            rgb(0x1E2430)
        } else {
            rgba(0xFFFFFF1A)
        };

        div()
            .id(SharedString::from(format!("specimen-card-{}", idx)))
            .when(can_toggle || can_select, |el| el.cursor_pointer())
            .p_4()
            .rounded_md()
            .bg(rgb(card_bg))
            .border_1()
            .border_color(border_col)
            .flex()
            .flex_col()
            .gap_1()
            .when(can_toggle || can_select, |el| {
                el.on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, cx| {
                        let s = this.stage();
                        if s >= 3 {
                            this.select_specimen(idx, cx);
                        }
                        if s >= 1 {
                            this.toggle_observed(idx, cx);
                        }
                    }),
                )
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .gap_2()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(0xF8FAFC))
                                    .child(spec.name),
                            )
                            .when(stage >= 3, |row| {
                                row.child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(0x94A3B8))
                                        .child(spec.code),
                                )
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(
                                div()
                                    .px(px(6.0))
                                    .py(px(1.0))
                                    .rounded_sm()
                                    .bg(if can_theme {
                                        rgba((accent << 8) | 0x22)
                                    } else {
                                        rgba(0xFFFFFF10)
                                    })
                                    .when(can_theme, |el| {
                                        el.border_1().border_color(rgb(accent))
                                    })
                                    .text_xs()
                                    .text_color(if can_theme {
                                        rgb(accent)
                                    } else {
                                        rgb(0xCBD5E1)
                                    })
                                    .child(spec.sector),
                            )
                            .when(can_toggle, |row| {
                                let badge_col = if spec.online { 0x34D399 } else { 0x64748B };
                                row.child(
                                    div()
                                        .px(px(6.0))
                                        .py(px(1.0))
                                        .rounded_sm()
                                        .bg(rgba((badge_col << 8) | 0x26))
                                        .border_1()
                                        .border_color(rgba((badge_col << 8) | 0x66))
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(badge_col))
                                        .child(if spec.online { "Online" } else { "Offline" }),
                                )
                            }),
                    ),
            )
            .when(stage >= 3, |card| {
                card.child(
                    div()
                        .text_xs()
                        .text_color(rgb(0xCBD5E1))
                        .child(spec.notes),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .pt_1()
                        .text_xs()
                        .text_color(rgb(0x64748B))
                        .child(format!("Status: {}", spec.status))
                        .child(spec.load),
                )
            })
    }

    fn render_radar_canvas(&self) -> impl IntoElement {
        let accent = self.theme.accent();
        let phase = self.pulse_phase;
        let selected = self.selected_idx;
        let blips: Vec<(f32, f32, bool, bool)> = self
            .systems
            .iter()
            .enumerate()
            .map(|(i, s)| (s.radar_pos.0, s.radar_pos.1, s.online, i == selected))
            .collect();

        canvas(
            |_bounds, _window, _cx| {},
            move |bounds: Bounds<Pixels>, _, window: &mut Window, _cx| {
                let cx_pt = bounds.origin.x + bounds.size.width * 0.5;
                let cy_pt = bounds.origin.y + bounds.size.height * 0.5;
                let radius = (f32::from(bounds.size.width).min(f32::from(bounds.size.height)) * 0.42).max(16.0);

                // Concentric radar rings
                for ring_scale in [0.35_f32, 0.68, 1.0] {
                    let r = radius * ring_scale;
                    let mut ring = PathBuilder::stroke(px(1.0));
                    let steps = 36;
                    for step in 0..=steps {
                        let angle = (step as f32 / steps as f32) * std::f32::consts::TAU;
                        let pt = point(cx_pt + px(r * angle.cos()), cy_pt + px(r * angle.sin()));
                        if step == 0 {
                            ring.move_to(pt);
                        } else {
                            ring.line_to(pt);
                        }
                    }
                    if let Ok(path) = ring.build() {
                        window.paint_path(path, rgba((accent << 8) | 0x38));
                    }
                }

                // Habitat telemetry sine wave across the radar
                let mut wave = PathBuilder::stroke(px(2.0));
                let wave_steps = 48;
                for i in 0..=wave_steps {
                    let t = i as f32 / wave_steps as f32;
                    let x = bounds.origin.x + bounds.size.width * t;
                    let amp = radius * 0.28;
                    let y = cy_pt + px((t * std::f32::consts::TAU * 2.0 + phase).sin() * amp);
                    if i == 0 {
                        wave.move_to(point(x, y));
                    } else {
                        wave.line_to(point(x, y));
                    }
                }
                if let Ok(path) = wave.build() {
                    window.paint_path(path, rgb(accent));
                }

                // Specimen blips
                for (bx, by, observed, is_sel) in blips {
                    let px_x = cx_pt + px(bx * radius);
                    let px_y = cy_pt + px(by * radius);
                    let dot_sz = if is_sel { 8.0 } else { 5.0 };
                    let color = if is_sel {
                        rgb(0xFBBF24)
                    } else if observed {
                        rgb(0x34D399)
                    } else {
                        rgb(0x64748B)
                    };
                    window.paint_quad(fill(
                        Bounds::new(
                            point(px_x - px(dot_sz * 0.5), px_y - px(dot_sz * 0.5)),
                            size(px(dot_sz), px(dot_sz)),
                        ),
                        color,
                    ));
                }
            },
        )
        .w_full()
        .h(px(120.0))
        .rounded_md()
        .bg(rgba(0x00000033))
        .border_1()
        .border_color(rgba((accent << 8) | 0x33))
    }

    fn render_split_inspector(&self, list_w: f32, cx: &mut Context<Self>) -> impl IntoElement {
        let accent = self.theme.accent();
        let card_bg = self.theme.card_tint();
        let spec = &self.systems[self.selected_idx];

        div()
            .flex()
            .gap_3()
            .flex_1()
            .min_w_0()
            .child(
                div()
                    .w(px(list_w))
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .children(self.systems.iter().enumerate().map(|(idx, s)| {
                        let selected = idx == self.selected_idx;
                        div()
                            .id(SharedString::from(format!("split-item-{}", idx)))
                            .cursor_pointer()
                            .p_2()
                            .rounded_md()
                            .bg(if selected { rgb(card_bg) } else { rgba(0xFFFFFF06) })
                            .border_1()
                            .border_color(if selected {
                                rgb(accent)
                            } else {
                                rgba(0xFFFFFF12)
                            })
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _, _, cx| {
                                    this.select_specimen(idx, cx);
                                }),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(0xF1F5F9))
                                            .child(s.name),
                                    )
                                    .child(
                                        div()
                                            .w(px(7.0))
                                            .h(px(7.0))
                                            .rounded_full()
                                            .bg(rgb(if s.online { 0x34D399 } else { 0x475569 })),
                                    ),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(0x94A3B8))
                                    .child(s.sector),
                            )
                    })),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .p_3()
                    .rounded_md()
                    .bg(rgb(card_bg))
                    .border_1()
                    .border_color(rgba(0xFFFFFF18))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .text_base()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(0xF8FAFC))
                                            .child(spec.name),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(accent))
                                            .child(spec.code),
                                    ),
                            )
                            .child(
                                div()
                                    .id("inspector-observe-btn")
                                    .cursor_pointer()
                                    .px_2()
                                    .py_1()
                                    .rounded_sm()
                                    .bg(if spec.online {
                                        rgba(0x34D39926)
                                    } else {
                                        rgba(0xFFFFFF10)
                                    })
                                    .border_1()
                                    .border_color(if spec.online {
                                        rgb(0x34D399)
                                    } else {
                                        rgba(0xFFFFFF22)
                                    })
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(if spec.online {
                                        rgb(0x34D399)
                                    } else {
                                        rgb(0xCBD5E1)
                                    })
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _, _, cx| {
                                            this.toggle_observed(this.selected_idx, cx);
                                        }),
                                    )
                                    .child(if spec.online {
                                        "Online"
                                    } else {
                                        "Bring Online"
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_3()
                            .text_xs()
                            .text_color(rgb(0x94A3B8))
                            .child(format!("Sector: {}", spec.sector))
                            .child(format!("Status: {}", spec.status))
                            .child(format!("Load: {}", spec.load)),
                    )
                    .child(
                        div()
                            .p_2()
                            .rounded_sm()
                            .bg(rgba(0x00000028))
                            .text_xs()
                            .text_color(rgb(0xE2E8F0))
                            .child(spec.notes),
                    )
                    .when(self.stage() >= 6, |el| el.child(self.render_radar_canvas()))
                    .child(
                        div()
                            .mt_auto()
                            .pt_1()
                            .text_xs()
                            .text_color(rgb(0x64748B))
                            .child(format!("Bus: {}", self.last_event)),
                    ),
            )
    }

    fn render_season_module(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let accent = self.theme.accent();
        let controls: gpui::AnyElement = match self.season_idx {
            1 => div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .id("s2-modal-btn")
                        .cursor_pointer()
                        .px_2()
                        .py_1()
                        .rounded_sm()
                        .bg(rgba(0xF43F5E24))
                        .border_1()
                        .border_color(rgb(0xF43F5E))
                        .text_xs()
                        .text_color(rgb(0xF43F5E))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                this.s2_modal_open = !this.s2_modal_open;
                                this.last_event = SharedString::from(if this.s2_modal_open {
                                    "Opened OverrideModal (deferred + occlude)"
                                } else {
                                    "Dismissed OverrideModal"
                                });
                                cx.notify();
                            }),
                        )
                        .child(if self.s2_modal_open {
                            "Modal: Open (Click to Close)"
                        } else {
                            "Test Override Modal"
                        }),
                )
                .child(
                    div()
                        .id("s2-toast-btn")
                        .cursor_pointer()
                        .px_2()
                        .py_1()
                        .rounded_sm()
                        .bg(rgba(0xFFFFFF10))
                        .border_1()
                        .border_color(rgba(0xFFFFFF20))
                        .text_xs()
                        .text_color(rgb(0xE2E8F0))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                this.s2_toast_count += 1;
                                this.last_event = SharedString::from(format!(
                                    "Toast #{}: Alert logged",
                                    this.s2_toast_count
                                ));
                                cx.notify();
                            }),
                        )
                        .child(format!("Push Toast ({})", self.s2_toast_count)),
                )
                .child(
                    div()
                        .id("s2-acc-btn")
                        .cursor_pointer()
                        .px_2()
                        .py_1()
                        .rounded_sm()
                        .bg(rgba(0xFFFFFF10))
                        .text_xs()
                        .text_color(rgb(accent))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                this.s2_accordion_open = !this.s2_accordion_open;
                                cx.notify();
                            }),
                        )
                        .child(if self.s2_accordion_open {
                            "Facets ▾"
                        } else {
                            "Facets ▸"
                        }),
                )
                .into_any_element(),
            2 => div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(0xCBD5E1))
                        .child(format!("Black Box: row {} / 10,000", self.s3_ledger_row)),
                )
                .child(
                    div()
                        .id("s3-jump-btn")
                        .cursor_pointer()
                        .px_2()
                        .py_1()
                        .rounded_sm()
                        .bg(rgba(0xFFFFFF12))
                        .text_xs()
                        .text_color(rgb(accent))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                this.s3_ledger_row = (this.s3_ledger_row + 250) % 10_000;
                                this.last_event = SharedString::from(format!(
                                    "scroll_to_item({})",
                                    this.s3_ledger_row
                                ));
                                cx.notify();
                            }),
                        )
                        .child("Jump +250"),
                )
                .child(
                    div()
                        .id("s3-layout-btn")
                        .cursor_pointer()
                        .px_2()
                        .py_1()
                        .rounded_sm()
                        .bg(rgba(0xFFFFFF12))
                        .text_xs()
                        .text_color(rgb(0xE2E8F0))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                this.s3_grid_view = !this.s3_grid_view;
                                cx.notify();
                            }),
                        )
                        .child(if self.s3_grid_view {
                            "View: Responsive Grid"
                        } else {
                            "View: Data Table"
                        }),
                )
                .into_any_element(),
            3 => div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(0xCBD5E1))
                        .child(format!("Burn: {} kN", self.s4_burn_kn)),
                )
                .child(
                    div()
                        .id("s4-alt-down")
                        .cursor_pointer()
                        .px_2()
                        .py_0p5()
                        .rounded_sm()
                        .bg(rgba(0xFFFFFF12))
                        .text_xs()
                        .text_color(rgb(0xE2E8F0))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                this.s4_burn_kn = this.s4_burn_kn.saturating_sub(250);
                                cx.notify();
                            }),
                        )
                        .child("-250 kN"),
                )
                .child(
                    div()
                        .id("s4-alt-up")
                        .cursor_pointer()
                        .px_2()
                        .py_0p5()
                        .rounded_sm()
                        .bg(rgba(0xFFFFFF12))
                        .text_xs()
                        .text_color(rgb(0xE2E8F0))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                this.s4_burn_kn = (this.s4_burn_kn + 250).min(8800);
                                cx.notify();
                            }),
                        )
                        .child("+250 kN"),
                )
                .children(self.s4_tags.iter().enumerate().map(|(i, &tag)| {
                    div()
                        .id(SharedString::from(format!("s4-tag-{i}")))
                        .cursor_pointer()
                        .px_1p5()
                        .py_0p5()
                        .rounded_sm()
                        .bg(rgba((accent << 8) | 0x26))
                        .text_xs()
                        .text_color(rgb(accent))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, cx| {
                                if i < this.s4_tags.len() {
                                    this.s4_tags.remove(i);
                                }
                                if this.s4_tags.is_empty() {
                                    this.s4_tags = vec!["Helios-Cipher", "Priority-1", "Future-Stamp"];
                                }
                                cx.notify();
                            }),
                        )
                        .child(format!("{tag} ×"))
                }))
                .into_any_element(),
            4 => {
                let stages = ["Broken", "Fixing", "Verified"];
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .id("s5-zoom-btn")
                            .cursor_pointer()
                            .px_2()
                            .py_1()
                            .rounded_sm()
                            .bg(rgba(0xFFFFFF12))
                            .text_xs()
                            .text_color(rgb(accent))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    this.s5_zoom_pct = if this.s5_zoom_pct >= 300 {
                                        100
                                    } else {
                                        this.s5_zoom_pct + 50
                                    };
                                    cx.notify();
                                }),
                            )
                            .child(format!("Loupe: {}%", self.s5_zoom_pct)),
                    )
                    .children(stages.into_iter().enumerate().map(|(i, label)| {
                        let active = i == self.s5_triage_col;
                        div()
                            .id(SharedString::from(format!("s5-triage-{i}")))
                            .cursor_pointer()
                            .px_2()
                            .py_1()
                            .rounded_sm()
                            .bg(if active {
                                rgba((accent << 8) | 0x30)
                            } else {
                                rgba(0xFFFFFF0A)
                            })
                            .text_xs()
                            .text_color(rgb(if active { accent } else { 0x94A3B8 }))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _, _, cx| {
                                    this.s5_triage_col = i;
                                    this.last_event =
                                        SharedString::from(format!("Repair -> {label}"));
                                    cx.notify();
                                }),
                            )
                            .child(label)
                    }))
                    .into_any_element()
            }
            5 => div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .id("s6-undo-btn")
                        .cursor_pointer()
                        .px_2()
                        .py_1()
                        .rounded_sm()
                        .bg(rgba(0xFFFFFF12))
                        .text_xs()
                        .text_color(rgb(0xE2E8F0))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                this.s6_history_step = this.s6_history_step.saturating_sub(1);
                                this.s6_reactor_pct =
                                    this.s6_reactor_pct.saturating_sub(8).max(20);
                                cx.notify();
                            }),
                        )
                        .child("Undo"),
                )
                .child(
                    div()
                        .id("s6-redo-btn")
                        .cursor_pointer()
                        .px_2()
                        .py_1()
                        .rounded_sm()
                        .bg(rgba(0xFFFFFF12))
                        .text_xs()
                        .text_color(rgb(0xE2E8F0))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                this.s6_history_step = (this.s6_history_step + 1).min(8);
                                this.s6_reactor_pct = (this.s6_reactor_pct + 8).min(100);
                                cx.notify();
                            }),
                        )
                        .child("Redo"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(accent))
                        .child(format!(
                            "History #{} · Reactor {}%",
                            self.s6_history_step, self.s6_reactor_pct
                        )),
                )
                .into_any_element(),
            _ => div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .id("s7-a11y-btn")
                        .cursor_pointer()
                        .px_2()
                        .py_1()
                        .rounded_sm()
                        .bg(rgba((accent << 8) | 0x24))
                        .text_xs()
                        .text_color(rgb(accent))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                this.s7_a11y_rings = !this.s7_a11y_rings;
                                cx.notify();
                            }),
                        )
                        .child(if self.s7_a11y_rings {
                            "A11y Rings: ON"
                        } else {
                            "A11y Rings: OFF"
                        }),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(0x34D399))
                        .child(format!(
                            "#[gpui::test] 4 passed · renders: {}",
                            self.s7_renders
                        )),
                )
                .into_any_element(),
        };

        div()
            .px_3()
            .py_2()
            .rounded_md()
            .bg(rgba((accent << 8) | 0x16))
            .border_1()
            .border_color(rgba((accent << 8) | 0x44))
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap_2()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(accent))
                            .child(format!("ACTIVE MODULE · {} ({})", self.ep_title, self.ep_id)),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(0xCBD5E1))
                            .child(self.ep_subtitle.clone()),
                    ),
            )
            .child(controls)
    }

    fn render_quick_note_overlay(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let accent = self.theme.accent();
        let presets = [
            "Thruster valve #3 recalibrated.",
            "Beacon carrier locked at 1420.4 MHz.",
            "Airlock-B pressure equalized to 101.3 kPa.",
        ];
        let note_text = presets[self.quick_note_draft % presets.len()];
        let spec_name = self.systems[self.selected_idx].name;

        div().absolute().bottom(px(16.0)).right(px(16.0)).child(
            deferred(
                div()
                    .id("quick-note-overlay")
                    .occlude()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .w(px(260.0))
                    .p_3()
                    .rounded_md()
                    .bg(rgb(0x16221E))
                    .border_1()
                    .border_color(rgb(accent))
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .gap_2()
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
                                .child(format!("BRIDGE LOG · {}", spec_name)),
                        )
                        .child(
                            div()
                                .id("close-quick-note")
                                .cursor_pointer()
                                .text_xs()
                                .text_color(rgb(0x94A3B8))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| {
                                        this.quick_note_open = false;
                                        cx.notify();
                                    }),
                                )
                                .child("✕"),
                        ),
                )
                .child(
                    div()
                        .p_2()
                        .rounded_sm()
                        .bg(rgba(0x00000033))
                        .text_xs()
                        .text_color(rgb(0xE2E8F0))
                        .child(note_text),
                )
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .child(
                            div()
                                .id("cycle-note-preset")
                                .cursor_pointer()
                                .px_2()
                                .py(px(2.0))
                                .rounded_sm()
                                .bg(rgba(0xFFFFFF12))
                                .text_xs()
                                .text_color(rgb(0xCBD5E1))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| {
                                        this.quick_note_draft += 1;
                                        cx.notify();
                                    }),
                                )
                                .child("Next Template"),
                        )
                        .child(
                            div()
                                .id("save-quick-note")
                                .cursor_pointer()
                                .px_2()
                                .py(px(2.0))
                                .rounded_sm()
                                .bg(rgb(accent))
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(0x06100C))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, _, cx| {
                                        this.last_event = SharedString::from(format!(
                                            "Logged bridge note for {}",
                                            spec_name
                                        ));
                                        this.quick_note_open = false;
                                        cx.notify();
                                    }),
                                )
                                .child("Log Note"),
                        ),
                ),
            )
            .with_priority(11),
        )
    }
}

impl Render for PreviewView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.s7_renders = self.s7_renders.saturating_add(1);
        let stage = self.stage();
        if stage >= 4 && self.sync_active {
            cx.on_next_frame(window, |this, _window, cx| {
                this.pulse_phase = (this.pulse_phase + 0.06) % std::f32::consts::TAU;
                cx.notify();
            });
        }

        let bg = if stage < 2 {
            0x0B0E14
        } else {
            self.theme.surface_tint()
        };
        let split_mode = stage >= 5;
        let visible_count = if stage < 3 { 1 } else { self.systems.len() };
        let vp_w = f32::from(window.viewport_size().width);
        let split_list_w = (vp_w * 0.16).clamp(150.0, 220.0);

        div()
            .relative()
            .size_full()
            .p_4()
            .rounded_lg()
            .bg(rgb(bg))
            .border_1()
            .border_color(rgba(0xFFFFFF1A))
            .flex()
            .flex_col()
            .gap_3()
            .when(stage == 0 || stage == 1, |el| {
                el.child(
                    div()
                        .flex_shrink_0()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(0xF1F5F9))
                        .child("HELIO-OS // BRIDGE CONSOLE"),
                )
            })
            .when(stage >= 2, |el| el.child(self.render_header(cx)))
            .when(stage >= 7, |el| el.child(self.render_season_module(cx)))
            .child(
                div()
                    .id("preview-body-scroll")
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .when(!split_mode, |el| {
                        let mut cards = Vec::with_capacity(visible_count);
                        for idx in 0..visible_count {
                            cards.push(self.render_specimen_card(idx, &self.systems[idx], cx));
                        }
                        el.child(div().flex().flex_col().gap_2().children(cards))
                    })
                    .when(split_mode, |el| {
                        el.child(self.render_split_inspector(split_list_w, cx))
                    }),
            )
            .when(stage >= 7 && self.quick_note_open, |el| {
                el.child(self.render_quick_note_overlay(cx))
            })
    }
}
