use crate::curriculum::{EpisodeSpec, SeasonSpec};

const S1_E01_SOURCE: &str = r#"/// @static use gpui::{
/// @static     App, Context, IntoElement, Render, Window, WindowOptions, div, prelude::*,
/// @static     rgb,
/// @static };
/// @static
struct Specimen {
    name: &'static str,
    biome: &'static str,
}

struct WildAtlas {
    specimen: Specimen,
}

impl Render for WildAtlas {
    fn render(&mut self, _w: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .size_full()
            .p_6()
            .bg(rgb(0x0b0e14))
            .child("WILDATLAS // FIELD JOURNAL")
            .child(
                div()
                    .p_4()
                    .rounded_md()
                    .border_1()
                    .bg(rgb(0x11151e))
                    .border_color(rgb(0x1e2430))
                    .child(self.specimen.name)
                    .child(self.specimen.biome),
            )
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        cx.open_window(WindowOptions::default(), |_w, cx| {
            cx.new(|_| WildAtlas {
                specimen: Specimen {
                    name: "Snow Leopard",
                    biome: "Alpine",
                },
            })
        })
        .unwrap();
    });
}"#;

const S1_E02_SOURCE: &str = r#"/// @static use gpui::{Context, Entity, IntoElement, MouseButton, div, prelude::*, rgb};
/// @static
struct Specimen {
    name: &'static str,
    biome: &'static str,
    observed: bool,
}

struct WildAtlas {
    specimen: Entity<Specimen>,
}

impl WildAtlas {
    fn render_specimen(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let entry = self.specimen.read(cx);
        let accent = if entry.observed { 0x34d399 } else { 0x1e2430 };
        let status = if entry.observed { "Observed" } else { "Unseen" };
        div()
            .p_4()
            .rounded_md()
            .border_1()
            .cursor_pointer()
            .border_color(rgb(accent))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _ev, _w, cx| {
                    this.specimen.update(cx, |item, cx| {
                        item.observed = !item.observed;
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
struct BiomeTheme {
    badge_bg: u32,
    accent: u32,
}

impl Global for BiomeTheme {}

#[derive(IntoElement)]
struct BiomeBadge {
    label: &'static str,
}

impl RenderOnce for BiomeBadge {
    fn render(self, _w: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<BiomeTheme>();
        div()
            .group("biome-badge")
            .p_4()
            .rounded_md()
            .border_1()
            .bg(rgb(theme.badge_bg))
            .border_color(rgb(theme.accent))
            .hover(|s| s.bg(rgb(0x171d2a)))
            .child(
                div()
                    .group_hover("biome-badge", |s| s.text_color(rgb(theme.accent)))
                    .child(self.label),
            )
    }
}"#;

const S1_E04_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Context, FocusHandle, IntoElement, Render, Window, actions, div, prelude::*,
/// @static };
/// @static
actions!(wild_atlas, [PrevSpecimen, NextSpecimen]);

struct WildAtlas {
    focus: FocusHandle,
    selected: usize,
}

impl Render for WildAtlas {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &PrevSpecimen, _w, cx| {
                this.selected = this.selected.saturating_sub(1);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &NextSpecimen, _w, cx| {
                this.selected = (this.selected + 1) % 4;
                cx.notify();
            }))
            .child("Use J / K or Arrow Keys to browse specimens")
    }
}"#;

const S1_E05_SOURCE: &str = r#"/// @static use gpui::{Context, Timer, WeakEntity};
/// @static use std::time::Duration;
/// @static
struct WildAtlas {
    pulse: bool,
}

impl WildAtlas {
    fn start_sync(&mut self, cx: &mut Context<Self>) {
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
struct SightingEvent(usize);

struct SpecimenList;

impl EventEmitter<SightingEvent> for SpecimenList {}

struct WildAtlas {
    active_id: usize,
    _subs: Vec<Subscription>,
}

impl WildAtlas {
    fn wire_events(&mut self, list: &Entity<SpecimenList>, cx: &mut Context<Self>) {
        let sub = cx.subscribe(list, |this, _list, ev, cx| {
            this.active_id = ev.0;
            cx.notify();
        });
        self._subs.push(sub);
        list.update(cx, |_, cx| {
            cx.emit(SightingEvent(0));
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
    title: "Core GPUI · WildAtlas Foundations",
    episodes: &[
        EpisodeSpec {
            id: "s1e01",
            number: "01",
            title: "Field Journal Shell",
            subtitle: "fn main(), open_window, Render, & Specimen Card",
            active_file: "src/main.rs",
            project_files: &["Cargo.toml", "src/main.rs"],
            lore: "Beyond the pale frost of the upper passes, Snow Leopards vanish into mist faster than ink dries on parchment. Our weathered ledger lies open, yet empty—before any beast of peak or reef can be recorded, we must ignite gpui_platform::application(), open the dark-glass window of WildAtlas, and bind our first Snow Leopard card to the page.",
            source: S1_E01_SOURCE,
        },
        EpisodeSpec {
            id: "s1e02",
            number: "02",
            title: "Mark Observed",
            subtitle: "Entity<T>, cx.listener(), & cx.notify()",
            active_file: "src/main.rs",
            project_files: &["Cargo.toml", "src/main.rs"],
            lore: "A Ghost Orchid blooms only for an hour beneath dripping moss, and is notoriously stubborn about being sketched twice. Yet our ledger remains silent stone: tapping its entry leaves no mark at all. We must house each sighting in an Entity<T>, wire a living cx.listener(), and sound cx.notify() so every observation kindles an emerald seal.",
            source: S1_E02_SOURCE,
        },
        EpisodeSpec {
            id: "s1e03",
            number: "03",
            title: "Biome Badges & Themes",
            subtitle: "#[derive(IntoElement)], RenderOnce, Global, & .group_hover()",
            active_file: "src/components.rs",
            project_files: &["Cargo.toml", "src/main.rs", "src/theme.rs", "src/components.rs"],
            lore: "What thrives in the salt-dark of the Abyssal Reef would wither in the wind-scoured Alpine crags, and a tidy naturalist never mixes the ink of one realm with another. We shall forge a reusable BiomeBadge crest under a single Global BiomeTheme lantern, letting .hover() and .group_hover() awaken its gilded edge at the brush of a sleeve.",
            source: S1_E03_SOURCE,
        },
        EpisodeSpec {
            id: "s1e04",
            number: "04",
            title: "Field Navigation",
            subtitle: "FocusHandle, track_focus, actions!, & on_action",
            active_file: "src/actions.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/theme.rs",
                "src/components.rs",
                "src/actions.rs",
            ],
            lore: "In driving sleet on the high scree, a brass pointer is clumsy and slow; only swift keystrokes keep pace with a fleeing silhouette. Yet the ledger ignores every key until we aim GPUI's unseen lantern—FocusHandle—and bind PrevSpecimen and NextSpecimen to our command.",
            source: S1_E04_SOURCE,
        },
        EpisodeSpec {
            id: "s1e05",
            number: "05",
            title: "Habitat Sync Pulse",
            subtitle: "cx.spawn, WeakEntity, & Timer::after",
            active_file: "src/sync.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/theme.rs",
                "src/components.rs",
                "src/actions.rs",
                "src/sync.rs",
            ],
            lore: "Far out among the kelp beds, distant ward-beacons chime every six hundred milliseconds with news of drifting Moon Jellyfish. A clumsy watchman would freeze the whole camp waiting for the bell; instead we dispatch an async courier with a WeakEntity charm so the atlas breathes undisturbed.",
            source: S1_E05_SOURCE,
        },
        EpisodeSpec {
            id: "s1e06",
            number: "06",
            title: "Specimen Event Bus",
            subtitle: "EventEmitter, cx.emit, cx.subscribe, & Subscription",
            active_file: "src/bus.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/theme.rs",
                "src/components.rs",
                "src/actions.rs",
                "src/sync.rs",
                "src/bus.rs",
            ],
            lore: "Our field notes have outgrown a single crowded scroll; the SpecimenList and the DetailInspector must dwell in separate chambers yet know each other's mind. When an Axolotl stirs in the list, cx.emit sends word down the hall—provided we guard our Subscription scroll lest it vanish at block's end.",
            source: S1_E06_SOURCE,
        },
        EpisodeSpec {
            id: "s1e07",
            number: "07",
            title: "Habitat Radar",
            subtitle: "canvas(), PathBuilder, & request_animation_frame",
            active_file: "src/radar.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/theme.rs",
                "src/components.rs",
                "src/actions.rs",
                "src/sync.rs",
                "src/bus.rs",
                "src/radar.rs",
            ],
            lore: "Rigid boxes cannot trace the song of deep-water creatures or the wind-ripple across sedge grass. Setting aside rectangles, we take up PathBuilder and the bare GPU canvas to sweep a living sonar wave across the dark glass at every turn of the frame.",
            source: S1_E07_SOURCE,
        },
    ],
};
