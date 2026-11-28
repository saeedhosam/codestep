use gpui::{
    Bounds, Context, FontWeight, MouseButton, PathBuilder, Pixels, Render, SharedString, Window,
    canvas, deferred, div, fill, point, prelude::*, px, rgb, rgba, size,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum BiomeTheme {
    CloudForest,
    AbyssalReef,
    Alpine,
}

impl BiomeTheme {
    fn label(self) -> &'static str {
        match self {
            Self::CloudForest => "Cloud Forest",
            Self::AbyssalReef => "Abyssal Reef",
            Self::Alpine => "Alpine",
        }
    }

    fn accent(self) -> u32 {
        match self {
            Self::CloudForest => 0x34D399,
            Self::AbyssalReef => 0x38BDF8,
            Self::Alpine => 0xA78BFA,
        }
    }

    fn surface_tint(self) -> u32 {
        match self {
            Self::CloudForest => 0x0B1512,
            Self::AbyssalReef => 0x09131C,
            Self::Alpine => 0x11101C,
        }
    }

    fn card_tint(self) -> u32 {
        match self {
            Self::CloudForest => 0x11211B,
            Self::AbyssalReef => 0x0F1E2B,
            Self::Alpine => 0x1A182B,
        }
    }
}

#[derive(Clone)]
struct Specimen {
    name: &'static str,
    scientific: &'static str,
    biome: &'static str,
    status: &'static str,
    elevation_or_depth: &'static str,
    notes: &'static str,
    observed: bool,
    radar_pos: (f32, f32),
}

fn default_specimens() -> Vec<Specimen> {
    vec![
        Specimen {
            name: "Snow Leopard",
            scientific: "Panthera uncia",
            biome: "Alpine",
            status: "Vulnerable",
            elevation_or_depth: "4,200 m",
            notes: "Fresh pugmarks traced along windswept granite moraine ridges at dawn.",
            observed: true,
            radar_pos: (-0.42, -0.35),
        },
        Specimen {
            name: "Moon Jellyfish",
            scientific: "Aurelia aurita",
            biome: "Abyssal Reef",
            status: "Abundant",
            elevation_or_depth: "-180 m",
            notes: "Translucent bell pulses rhythmically through bioluminescent twilight currents.",
            observed: false,
            radar_pos: (0.48, -0.22),
        },
        Specimen {
            name: "Ghost Orchid",
            scientific: "Dendrophylax lindenii",
            biome: "Cloud Forest",
            status: "Rare",
            elevation_or_depth: "1,150 m",
            notes: "Leafless epiphytic bloom suspended in warm cypress mist after rainfall.",
            observed: true,
            radar_pos: (-0.28, 0.44),
        },
        Specimen {
            name: "Axolotl",
            scientific: "Ambystoma mexicanum",
            biome: "Cloud Forest",
            status: "Critical",
            elevation_or_depth: "2,240 m",
            notes: "Feathery crimson gills shimmer gently in cool spring-fed volcanic canals.",
            observed: false,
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
    ep_id: &'static str,
    ep_title: &'static str,
    ep_subtitle: &'static str,
    specimens: Vec<Specimen>,
    selected_idx: usize,
    theme: BiomeTheme,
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
    s4_altitude_m: u32,
    s4_tags: Vec<&'static str>,
    s5_zoom_pct: u32,
    s5_triage_col: usize,
    s6_history_step: usize,
    s6_confidence_pct: u32,
    s7_a11y_rings: bool,
    s7_renders: usize,
}

impl PreviewView {
    pub fn new() -> Self {
        Self {
            season_idx: 0,
            ep_idx: 0,
            ep_id: "s1e01",
            ep_title: "Field Journal Shell",
            ep_subtitle: "fn main(), open_window, Render, & Specimen Card",
            specimens: default_specimens(),
            selected_idx: 0,
            theme: BiomeTheme::CloudForest,
            sync_active: true,
            pulse_phase: 0.0,
            last_event: SharedString::from("Initialized WildAtlas field bus"),
            quick_note_open: false,
            quick_note_draft: 0,
            s2_modal_open: false,
            s2_toast_count: 0,
            s2_accordion_open: true,
            s3_ledger_row: 1,
            s3_grid_view: false,
            s4_altitude_m: 3400,
            s4_tags: vec!["Alpine", "Nocturnal", "Rare"],
            s5_zoom_pct: 150,
            s5_triage_col: 1,
            s6_history_step: 2,
            s6_confidence_pct: 84,
            s7_a11y_rings: true,
            s7_renders: 1,
        }
    }

    pub fn set_episode(
        &mut self,
        season_idx: usize,
        ep_idx: usize,
        ep_id: &'static str,
        ep_title: &'static str,
        ep_subtitle: &'static str,
        cx: &mut Context<Self>,
    ) {
        self.season_idx = season_idx;
        self.ep_idx = ep_idx;
        self.ep_id = ep_id;
        self.ep_title = ep_title;
        self.ep_subtitle = ep_subtitle;
        let stage = self.stage();
        if stage < 2 {
            self.theme = BiomeTheme::CloudForest;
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
        self.specimens.iter().filter(|s| s.observed).count()
    }

    fn toggle_observed(&mut self, idx: usize, cx: &mut Context<Self>) {
        if let Some(spec) = self.specimens.get_mut(idx) {
            spec.observed = !spec.observed;
            let state = if spec.observed { "Observed" } else { "Unseen" };
            self.last_event = SharedString::from(format!("Marked {} -> {}", spec.name, state));
            cx.notify();
        }
    }

    fn select_specimen(&mut self, idx: usize, cx: &mut Context<Self>) {
        if idx < self.specimens.len() {
            self.selected_idx = idx;
            let name = self.specimens[idx].name;
            self.last_event = SharedString::from(format!("Selected {}", name));
            cx.notify();
        }
    }

    fn step_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        let len = self.specimens.len() as isize;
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
            .gap_2()
            .pb_3()
            .border_b_1()
            .border_color(rgba(0xFFFFFF18))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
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
                                    .child("WILDATLAS"),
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
                                            "{} / {} Observed",
                                            self.observed_count(),
                                            self.specimens.len()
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
                                        .child("Quick Note"),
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
                                                        "Habitat sync resumed"
                                                    } else {
                                                        "Habitat sync paused"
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
                                                    "Sync: Live"
                                                } else {
                                                    "Sync: Paused"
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
                                            .child("Biome:"),
                                    )
                                    .children([
                                        BiomeTheme::CloudForest,
                                        BiomeTheme::AbyssalReef,
                                        BiomeTheme::Alpine,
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
                                                        "Switched biome -> {}",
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
        spec: &Specimen,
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
            rgb(if spec.observed { 0x34D399 } else { 0x1E2430 })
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
                                        .child(spec.scientific),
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
                                    .child(spec.biome),
                            )
                            .when(can_toggle, |row| {
                                let badge_col = if spec.observed { 0x34D399 } else { 0x64748B };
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
                                        .child(if spec.observed { "Observed" } else { "Unseen" }),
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
                        .child(spec.elevation_or_depth),
                )
            })
    }

    fn render_radar_canvas(&self) -> impl IntoElement {
        let accent = self.theme.accent();
        let phase = self.pulse_phase;
        let selected = self.selected_idx;
        let blips: Vec<(f32, f32, bool, bool)> = self
            .specimens
            .iter()
            .enumerate()
            .map(|(i, s)| (s.radar_pos.0, s.radar_pos.1, s.observed, i == selected))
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

    fn render_split_inspector(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let accent = self.theme.accent();
        let card_bg = self.theme.card_tint();
        let spec = &self.specimens[self.selected_idx];

        div()
            .flex()
            .gap_3()
            .flex_1()
            .child(
                div()
                    .w(px(190.0))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .children(self.specimens.iter().enumerate().map(|(idx, s)| {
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
                                            .bg(rgb(if s.observed { 0x34D399 } else { 0x475569 })),
                                    ),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(0x94A3B8))
                                    .child(s.biome),
                            )
                    })),
            )
            .child(
                div()
                    .flex_1()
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
                                            .child(spec.scientific),
                                    ),
                            )
                            .child(
                                div()
                                    .id("inspector-observe-btn")
                                    .cursor_pointer()
                                    .px_2()
                                    .py_1()
                                    .rounded_sm()
                                    .bg(if spec.observed {
                                        rgba(0x34D39926)
                                    } else {
                                        rgba(0xFFFFFF10)
                                    })
                                    .border_1()
                                    .border_color(if spec.observed {
                                        rgb(0x34D399)
                                    } else {
                                        rgba(0xFFFFFF22)
                                    })
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(if spec.observed {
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
                                    .child(if spec.observed {
                                        "Observed"
                                    } else {
                                        "Mark Observed"
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_3()
                            .text_xs()
                            .text_color(rgb(0x94A3B8))
                            .child(format!("Biome: {}", spec.biome))
                            .child(format!("Status: {}", spec.status))
                            .child(format!("Range: {}", spec.elevation_or_depth)),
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
                                    "Opened DeleteModal (deferred + occlude)"
                                } else {
                                    "Dismissed DeleteModal"
                                });
                                cx.notify();
                            }),
                        )
                        .child(if self.s2_modal_open {
                            "Modal: Open (Click to Close)"
                        } else {
                            "Test Delete Modal"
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
                                    "Toast #{}: Sighting synced",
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
                .items_center()
                .gap_2()
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(0xCBD5E1))
                        .child(format!("Virtual Ledger: row {} / 10,000", self.s3_ledger_row)),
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
                .items_center()
                .gap_2()
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(0xCBD5E1))
                        .child(format!("Altitude: {} m", self.s4_altitude_m)),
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
                                this.s4_altitude_m = this.s4_altitude_m.saturating_sub(250);
                                cx.notify();
                            }),
                        )
                        .child("-250m"),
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
                                this.s4_altitude_m = (this.s4_altitude_m + 250).min(8800);
                                cx.notify();
                            }),
                        )
                        .child("+250m"),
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
                                    this.s4_tags = vec!["Alpine", "Nocturnal", "Rare"];
                                }
                                cx.notify();
                            }),
                        )
                        .child(format!("{tag} ×"))
                }))
                .into_any_element(),
            4 => {
                let stages = ["Incoming", "Reviewing", "Verified"];
                div()
                    .flex()
                    .flex_row()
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
                                        SharedString::from(format!("Triage -> {label}"));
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
                                this.s6_confidence_pct =
                                    this.s6_confidence_pct.saturating_sub(8).max(20);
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
                                this.s6_confidence_pct = (this.s6_confidence_pct + 8).min(100);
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
                            "History #{} · Confidence {}%",
                            self.s6_history_step, self.s6_confidence_pct
                        )),
                )
                .into_any_element(),
            _ => div()
                .flex()
                .flex_row()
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
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(accent))
                            .child(format!("ACTIVE MODULE · {} ({})", self.ep_title, self.ep_id)),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(0xCBD5E1))
                            .child(self.ep_subtitle),
                    ),
            )
            .child(controls)
    }

    fn render_quick_note_overlay(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let accent = self.theme.accent();
        let presets = [
            "Acoustic lure deployed near ridge.",
            "Humidity 92% — orchid bloom active.",
            "Water sample pH 7.4 logged.",
        ];
        let note_text = presets[self.quick_note_draft % presets.len()];
        let spec_name = self.specimens[self.selected_idx].name;

        deferred(
            div()
                .absolute()
                .bottom(px(16.0))
                .right(px(16.0))
                .w(px(260.0))
                .p_3()
                .rounded_md()
                .bg(rgb(0x16221E))
                .border_1()
                .border_color(rgb(accent))
                .shadow_lg()
                .occlude()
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
                                .child(format!("QUICK NOTE · {}", spec_name)),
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
                                            "Saved field note for {}",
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
        let visible_count = if stage < 3 { 1 } else { self.specimens.len() };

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
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(0xF1F5F9))
                        .child("WILDATLAS // FIELD JOURNAL"),
                )
            })
            .when(stage >= 2, |el| el.child(self.render_header(cx)))
            .when(stage >= 7, |el| el.child(self.render_season_module(cx)))
            .when(!split_mode, |el| {
                let mut cards = Vec::with_capacity(visible_count);
                for idx in 0..visible_count {
                    cards.push(self.render_specimen_card(idx, &self.specimens[idx], cx));
                }
                el.child(div().flex().flex_col().gap_2().children(cards))
            })
            .when(split_mode, |el| el.child(self.render_split_inspector(cx)))
            .when(stage >= 7 && self.quick_note_open, |el| {
                el.child(self.render_quick_note_overlay(cx))
            })
    }
}
