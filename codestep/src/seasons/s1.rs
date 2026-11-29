use crate::curriculum::{EpisodeSpec, SeasonSpec};

const S1_E01_SOURCE: &str = r#"/// @static use gpui::{
/// @static     App, Context, IntoElement, Render, Window, WindowOptions, div, prelude::*,
/// @static     rgb,
/// @static };
/// @static
struct Subsystem {
    name: &'static str,
    sector: &'static str,
}

struct HelioOs {
    system: Subsystem,
}

impl Render for HelioOs {
    fn render(&mut self, _w: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .size_full()
            .p_6()
            .bg(rgb(0x0b0e14))
            .child("HELIO-OS // BRIDGE CONSOLE")
            .child(
                div()
                    .p_4()
                    .rounded_md()
                    .border_1()
                    .bg(rgb(0x11151e))
                    .border_color(rgb(0x1e2430))
                    .child(self.system.name)
                    .child(self.system.sector),
            )
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        cx.open_window(WindowOptions::default(), |_w, cx| {
            cx.new(|_| HelioOs {
                system: Subsystem {
                    name: "Life Support",
                    sector: "Deck A",
                },
            })
        })
        .unwrap();
    });
}"#;

const S1_E02_SOURCE: &str = r#"/// @static use gpui::{Context, Entity, IntoElement, MouseButton, div, prelude::*, rgb};
/// @static
struct Subsystem {
    name: &'static str,
    sector: &'static str,
    online: bool,
}

struct HelioOs {
    system: Entity<Subsystem>,
}

impl HelioOs {
    fn render_system(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let entry = self.system.read(cx);
        let accent = if entry.online { 0x34d399 } else { 0x1e2430 };
        let status = if entry.online { "Online" } else { "Offline" };
        div()
            .p_4()
            .rounded_md()
            .border_1()
            .cursor_pointer()
            .border_color(rgb(accent))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _ev, _w, cx| {
                    this.system.update(cx, |item, cx| {
                        item.online = !item.online;
                        cx.notify();
                    });
                    cx.notify();
                }),
            )
            .child(entry.name)
            .child(status)
    }
}"#;

const S1_E03_SOURCE: &str = r#"/// @static use gpui::{App, Global, IntoElement, RenderOnce, Window, div, prelude::*, rgb};
/// @static
struct AlertTheme {
    badge_bg: u32,
    accent: u32,
}

impl Global for AlertTheme {}

#[derive(IntoElement)]
struct DeckBadge {
    label: &'static str,
}

impl RenderOnce for DeckBadge {
    fn render(self, _w: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<AlertTheme>();
        div()
            .group("deck-badge")
            .p_4()
            .rounded_md()
            .border_1()
            .bg(rgb(theme.badge_bg))
            .border_color(rgb(theme.accent))
            .hover(|s| s.bg(rgb(0x171d2a)))
            .child(
                div()
                    .group_hover("deck-badge", |s| s.text_color(rgb(theme.accent)))
                    .child(self.label),
            )
    }
}"#;

const S1_E04_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Context, FocusHandle, IntoElement, Render, Window, actions, div, prelude::*,
/// @static };
/// @static
actions!(helio_os, [PrevSystem, NextSystem]);

struct HelioOs {
    focus: FocusHandle,
    selected: usize,
}

impl Render for HelioOs {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &PrevSystem, _w, cx| {
                this.selected = this.selected.saturating_sub(1);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &NextSystem, _w, cx| {
                this.selected = (this.selected + 1) % 4;
                cx.notify();
            }))
            .child("Use J / K or Arrow Keys to cycle ship systems")
    }
}"#;

const S1_E05_SOURCE: &str = r#"/// @static use gpui::{Context, Timer, WeakEntity};
/// @static use std::time::Duration;
/// @static
struct HelioOs {
    pulse: bool,
}

impl HelioOs {
    fn start_telemetry(&mut self, cx: &mut Context<Self>) {
        cx.spawn(|weak: WeakEntity<Self>, mut cx| async move {
            loop {
                Timer::after(Duration::from_millis(600)).await;
                let ok = weak
                    .update(&mut cx, |this, cx| {
                        this.pulse = !this.pulse;
                        cx.notify();
                    })
                    .is_ok();
                if !ok {
                    break;
                }
            }
        })
        .detach();
    }
}"#;

const S1_E06_SOURCE: &str = r#"/// @static use gpui::{Context, Entity, EventEmitter, Subscription};
/// @static
struct SystemSelected(usize);

struct SystemList;

impl EventEmitter<SystemSelected> for SystemList {}

struct HelioOs {
    active_id: usize,
    _subs: Vec<Subscription>,
}

impl HelioOs {
    fn wire_bus(&mut self, list: &Entity<SystemList>, cx: &mut Context<Self>) {
        let sub = cx.subscribe(list, |this, _list, ev, cx| {
            this.active_id = ev.0;
            cx.notify();
        });
        self._subs.push(sub);
        list.update(cx, |_, cx| {
            cx.emit(SystemSelected(0));
        });
    }
}"#;

const S1_E07_SOURCE: &str = r#"/// @static use gpui::{IntoElement, PathBuilder, canvas, point, px, rgb};
/// @static
struct RadarState {
    phase: f32,
}

fn render_radar(state: &RadarState) -> impl IntoElement {
    let phase = state.phase;
    canvas(
        move |_, _, _| phase,
        move |bounds, phase, window, _| {
            let mut builder = PathBuilder::stroke(px(2.0));
            let mid = bounds.center().y;
            builder.move_to(point(bounds.left(), mid));
            builder.line_to(point(bounds.right(), mid + phase.sin() * 14.));
            if let Ok(path) = builder.build() {
                window.paint_path(path, rgb(0x22d3ee));
            }
            window.request_animation_frame();
        },
    )
}"#;

pub const SEASON: SeasonSpec = SeasonSpec {
    number: "01",
    title: "Cold Boot · Core GPUI",
    episodes: &[
        EpisodeSpec {
            id: "s1e01",
            number: "01",
            title: "Cold Boot Shell",
            subtitle: "fn main(), open_window, Render, & Subsystem Card",
            active_file: "src/main.rs",
            project_files: &["Cargo.toml", "src/main.rs"],
            lore: "[Cryo-Pod 04 hisses open. The bridge is pitch black.]\n\nVEX: \"Good morning, Engineer. Good news: you survived cryosleep. Bad news: we're 4.2 light-years off course and the cockpit OS wiped itself.\"\n\nVEX: \"I'm stuck in Safe Mode. Boot gpui_platform::application(), open a window, and draw our first Life Support card before the coffee gets cold.\"",
            source: S1_E01_SOURCE,
        },
        EpisodeSpec {
            id: "s1e02",
            number: "02",
            title: "Power Toggle",
            subtitle: "Entity<T>, cx.listener(), & cx.notify()",
            active_file: "src/main.rs",
            project_files: &["Cargo.toml", "src/main.rs"],
            lore: "[A muffled bang echoes from behind Airlock-B.]\n\nSERA (over static): \"Anyone on the bridge?! Life Support is still dark over here!\"\n\nVEX: \"Right—your card is pretty, but clicking it does nothing. Wrap Subsystem in an Entity<T>, wire a cx.listener(), and call cx.notify() so we can actually flip power Online.\"",
            source: S1_E02_SOURCE,
        },
        EpisodeSpec {
            id: "s1e03",
            number: "03",
            title: "Alert Themes & Deck Badges",
            subtitle: "#[derive(IntoElement)], RenderOnce, Global, & .group_hover()",
            active_file: "src/components.rs",
            project_files: &["Cargo.toml", "src/main.rs", "src/theme.rs", "src/components.rs"],
            lore: "SERA: \"Okay, I've got air, thank you. Why is the hallway flashing bright red while your bridge screen looks calm?\"\n\nVEX: \"Because every deck needs a shared AlertTheme in Global state. Build a reusable DeckBadge with RenderOnce and .group_hover() so the whole cockpit shifts color when alert level changes.\"",
            source: S1_E03_SOURCE,
        },
        EpisodeSpec {
            id: "s1e04",
            number: "04",
            title: "Cockpit Keybinds",
            subtitle: "FocusHandle, track_focus, actions!, & on_action",
            active_file: "src/actions.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/theme.rs",
                "src/components.rs",
                "src/actions.rs",
            ],
            lore: "[The hull groans as a micrometeoroid grazes Deck C. Your trackball floats off the desk.]\n\nVEX: \"Zero-G tip: never rely on a mouse when the gravity plating flickers. Give HelioOs a FocusHandle and bind PrevSystem and NextSystem with actions! so you can fly the console from the keyboard.\"",
            source: S1_E04_SOURCE,
        },
        EpisodeSpec {
            id: "s1e05",
            number: "05",
            title: "Hull Telemetry Pulse",
            subtitle: "cx.spawn, WeakEntity, & Timer::after",
            active_file: "src/telemetry.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/theme.rs",
                "src/components.rs",
                "src/actions.rs",
                "src/telemetry.rs",
            ],
            lore: "SERA: \"VEX, is the hull sensor still alive or did it freeze ten minutes ago?\"\n\nVEX: \"Hard to tell without a live heartbeat. Spin up an async loop with cx.spawn, Timer::after, and a WeakEntity handle—if the panel closes, the loop stops cleanly instead of leaking.\"",
            source: S1_E05_SOURCE,
        },
        EpisodeSpec {
            id: "s1e06",
            number: "06",
            title: "Bridge Event Bus",
            subtitle: "EventEmitter, cx.emit, cx.subscribe, & Subscription",
            active_file: "src/bus.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/theme.rs",
                "src/components.rs",
                "src/actions.rs",
                "src/telemetry.rs",
                "src/bus.rs",
            ],
            lore: "VEX: \"Good news: we now have both a SystemList and a Diagnostics Bay. Bad news: they refuse to talk to each other, like two engineers after a merge conflict.\"\n\nVEX: \"Implement EventEmitter<SystemSelected>, fire cx.emit, and store the Subscription so selecting a system updates the diagnostics screen instantly.\"",
            source: S1_E06_SOURCE,
        },
        EpisodeSpec {
            id: "s1e07",
            number: "07",
            title: "Deep-Space Radar",
            subtitle: "canvas(), PathBuilder, & request_animation_frame",
            active_file: "src/radar.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/theme.rs",
                "src/components.rs",
                "src/actions.rs",
                "src/telemetry.rs",
                "src/bus.rs",
                "src/radar.rs",
            ],
            lore: "[A faint rhythmic ping cracks through the bridge speakers.]\n\nSERA: \"Wait—did you hear that? We're in uncharted space. Nothing should be out here.\"\n\nVEX: \"Boxes won't draw a sonar sweep. Paint a live GPU radar with canvas(), PathBuilder, and request_animation_frame—there's a beacon 12 km off our port bow.\"",
            source: S1_E07_SOURCE,
        },
    ],
};
