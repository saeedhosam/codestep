pub use crate::glossary::*;

pub struct EpisodeSpec {
    pub id: &'static str,
    pub number: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub active_file: &'static str,
    pub project_files: &'static [&'static str],
    pub story: &'static str,
    pub purpose: &'static str,
    pub next_hook: &'static str,
    pub source: &'static str,
}

pub struct SeasonSpec {
    pub number: &'static str,
    pub title: &'static str,
    pub episodes: &'static [EpisodeSpec],
}

// ===========================================================================
// SEASON 1: Core GPUI — WildAtlas Foundations (8 Episodes)
// ===========================================================================

const S1_E01_SOURCE: &str = r#"/// @static use gpui::{Context, IntoElement, Render, Window, div, prelude::*, rgb};
/// @static
struct Specimen {
    name: &'static str,
    biome: &'static str,
}

struct WildAtlas {
    specimens: Vec<Specimen>,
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
                    .child(self.specimens[0].name),
            )
    }
}"#;

const S1_E02_SOURCE: &str = r#"/// @static use gpui::{Context, IntoElement, MouseButton, div, prelude::*, rgb};
/// @static
struct Specimen {
    name: &'static str,
    observed: bool,
}

struct WildAtlas {
    specimen: Specimen,
}

impl WildAtlas {
    fn render_specimen(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let accent = if self.specimen.observed { 0x34d399 } else { 0x1e2430 };
        div()
            .p_4()
            .rounded_md()
            .border_1()
            .cursor_pointer()
            .border_color(rgb(accent))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _ev, _w, cx| {
                    this.specimen.observed = !this.specimen.observed;
                    cx.notify();
                }),
            )
            .child(self.specimen.name)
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
            .p_4()
            .rounded_md()
            .border_1()
            .bg(rgb(theme.badge_bg))
            .border_color(rgb(theme.accent))
            .child(self.label)
    }
}"#;

const S1_E04_SOURCE: &str = r#"/// @static use gpui::{Context, FocusHandle, IntoElement, Render, Window, actions, div, prelude::*};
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
        cx.emit(SightingEvent(0));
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

const S1_E08_SOURCE: &str = r#"/// @static use gpui::{Context, IntoElement, MouseButton, deferred, div, prelude::*, rgb};
/// @static
struct WildAtlas {
    note_open: bool,
}

impl WildAtlas {
    fn render_field_note(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        deferred(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .flex()
                .p_6()
                .bg(rgb(0x0b0e14))
                .child(
                    div()
                        .p_4()
                        .rounded_md()
                        .border_1()
                        .border_color(rgb(0x34d399))
                        .child("WildAtlas v1.0 · Sighting Logged"),
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        this.note_open = false;
                        cx.notify();
                    }),
                ),
        )
    }
}"#;

// ===========================================================================
// SEASON 2: Deep GPUI — Interactive Craft (6 Episodes)
// ===========================================================================

const S2_E01_SOURCE: &str = r#"/// @static use gpui::{App, Bounds, Element, ElementId, GlobalElementId, IntoElement, LayoutId, Pixels, Window, px, rgb};
/// @static
struct HabitatMeter {
    ratio: f32,
}

impl IntoElement for HabitatMeter {
    type Element = Self;
    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for HabitatMeter {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn request_layout(&mut self, _id: Option<&GlobalElementId>, _w: &mut Window, cx: &mut App) -> (LayoutId, ()) {
        let mut style = gpui::Style::default();
        style.size.height = px(8.0).into();
        (cx.request_layout(style, []), ())
    }

    fn prepaint(&mut self, _id: Option<&GlobalElementId>, _b: Bounds<Pixels>, _: &mut (), _w: &mut Window, _cx: &mut App) {}

    fn paint(&mut self, _id: Option<&GlobalElementId>, bounds: Bounds<Pixels>, _: &mut (), _: &mut (), window: &mut Window, _cx: &mut App) {
        let fill = Bounds::new(bounds.origin, gpui::size(bounds.size.width * self.ratio, bounds.size.height));
        window.paint_quad(gpui::fill(fill, rgb(0x22d3ee)));
    }
}"#;

const S2_E02_SOURCE: &str = r#"/// @static use gpui::{Context, EntityInputHandler, FocusHandle, UTF16Selection, Window};
/// @static use std::ops::Range;
/// @static
struct SearchInput {
    focus: FocusHandle,
    query: String,
    cursor: usize,
}

impl EntityInputHandler for SearchInput {
    fn text_for_range(&mut self, range: Range<usize>, _actual: &mut Option<Range<usize>>, _w: &mut Window, _cx: &mut Context<Self>) -> Option<String> {
        self.query.get(range).map(str::to_string)
    }

    fn selected_text_range(&mut self, _a: bool, _w: &mut Window, _cx: &mut Context<Self>) -> Option<UTF16Selection> {
        Some(UTF16Selection { range: self.cursor..self.cursor, reversed: false })
    }

    fn replace_text_in_range(&mut self, _r: Option<Range<usize>>, text: &str, _w: &mut Window, cx: &mut Context<Self>) {
        self.query.insert_str(self.cursor, text);
        self.cursor += text.len();
        cx.notify();
    }
}"#;

const S2_E03_SOURCE: &str = r#"/// @static use gpui::{Context, IntoElement, Render, Window, div, prelude::*, rgb};
/// @static
#[derive(Clone)]
struct DraggedSpecimen {
    index: usize,
    name: &'static str,
}

struct SpecimenDeck {
    items: Vec<&'static str>,
}

impl SpecimenDeck {
    fn render_card(&self, index: usize, name: &'static str, cx: &mut Context<Self>) -> impl IntoElement {
        let payload = DraggedSpecimen { index, name };
        div()
            .id(("card", index))
            .p_4()
            .rounded_md()
            .border_1()
            .border_color(rgb(0x1e2430))
            .on_drag(payload, |drag, _pos, _w, cx| {
                cx.new(|_| div().p_4().bg(rgb(0x161b26)).child(drag.name))
            })
            .on_drop(cx.listener(move |this, drag: &DraggedSpecimen, _w, cx| {
                this.items.swap(drag.index, index);
                cx.notify();
            }))
            .child(name)
    }
}"#;

const S2_E04_SOURCE: &str = r#"/// @static use gpui::{App, Context, IntoElement, Render, Window, WindowBounds, WindowOptions, bounds, div, point, prelude::*, px, size};
/// @static
struct SpecimenPopout {
    title: &'static str,
}

impl Render for SpecimenPopout {
    fn render(&mut self, _w: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().p_6().child(self.title)
    }
}

fn open_specimen_popout(title: &'static str, cx: &mut App) {
    let opts = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds(
            point(px(120.), px(120.)),
            size(px(360.), px(240.)),
        ))),
        ..Default::default()
    };
    let _ = cx.open_window(opts, |_, cx| cx.new(|_| SpecimenPopout { title }));
}"#;

const S2_E05_SOURCE: &str = r#"/// @static use gpui::{IntoElement, SharedString, div, img, prelude::*, px, rgb, svg};
/// @static
struct MediaCard {
    icon_path: SharedString,
    photo_path: SharedString,
    caption: &'static str,
}

fn render_media_card(card: &MediaCard) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .p_4()
        .rounded_md()
        .bg(rgb(0x11151e))
        .child(svg().path(card.icon_path.clone()).size(px(24.)).text_color(rgb(0x22d3ee)))
        .child(img(card.photo_path.clone()).h(px(140.)).rounded_md())
        .child(card.caption)
}"#;

const S2_E06_SOURCE: &str = r#"/// @static use gpui::{Animation, AnimationExt, IntoElement, div, prelude::*, px, rgb};
/// @static use std::time::Duration;
/// @static
struct PulseBadge {
    armed: bool,
}

fn render_animated_badge(badge: &PulseBadge) -> impl IntoElement {
    let target_border = if badge.armed { 0x34d399 } else { 0x1e2430 };
    div()
        .p_4()
        .rounded_md()
        .border_1()
        .border_color(rgb(target_border))
        .child("Live Habitat Beacon")
        .with_animation(
            "beacon-pulse",
            Animation::new(Duration::from_millis(800)).repeat(),
            |el, delta| {
                let lift = (delta * std::f32::consts::PI).sin() * 4.0;
                el.mt(px(lift))
            },
        )
}"#;

// ===========================================================================
// SEASON 3: Production Scale — Real-World WildAtlas (6 Episodes)
// ===========================================================================

const S3_E01_SOURCE: &str = r#"/// @static use gpui::{Context, IntoElement, Render, Window, div, prelude::*, uniform_list};
/// @static
struct CatalogView {
    species: Vec<&'static str>,
}

impl Render for CatalogView {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let count = self.species.len();
        uniform_list(
            "species-catalog",
            count,
            cx.processor(|this, range, _w, _cx| {
                range
                    .map(|idx| div().p_4().child(this.species[idx]))
                    .collect()
            }),
        )
        .size_full()
    }
}"#;

const S3_E02_SOURCE: &str = r#"/// @static use gpui::{Context, Task};
/// @static
struct JournalStore {
    notes: Vec<String>,
    _save_task: Option<Task<()>>,
}

impl JournalStore {
    fn save_async(&mut self, payload: String, cx: &mut Context<Self>) {
        let task = cx.spawn(|this, mut cx| async move {
            let saved = cx
                .background_spawn(async move {
                    format!("archived: {}", payload)
                })
                .await;
            let _ = this.update(&mut cx, |view, cx| {
                view.notes.push(saved);
                cx.notify();
            });
        });
        self._save_task = Some(task);
    }
}"#;

const S3_E03_SOURCE: &str = r#"/// @static use gpui::{App, Menu, MenuItem, actions};
/// @static
actions!(wild_atlas, [NewSighting, ExportCatalog, QuitApp]);

fn install_menus(cx: &mut App) {
    cx.set_menus(vec![Menu {
        name: "WildAtlas".into(),
        items: vec![
            MenuItem::action("New Sighting", NewSighting),
            MenuItem::action("Export Catalog", ExportCatalog),
            MenuItem::separator(),
            MenuItem::action("Quit WildAtlas", QuitApp),
        ],
    }]);
}"#;

const S3_E04_SOURCE: &str = r#"/// @static use gpui::{Context, FocusHandle, IntoElement, Render, Window, div, prelude::*, rgb};
/// @static
struct AccessibleCard {
    focus: FocusHandle,
    label: &'static str,
}

impl Render for AccessibleCard {
    fn render(&mut self, _w: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("specimen-card")
            .track_focus(&self.focus)
            .tab_stop(true)
            .p_4()
            .rounded_md()
            .border_1()
            .border_color(rgb(0x22d3ee))
            .child(self.label)
    }
}"#;

const S3_E05_SOURCE: &str = r#"/// @static use gpui::{Context, IntoElement, Render, TestAppContext, Window, div, prelude::*};
/// @static
struct CounterView {
    sightings: usize,
}

impl Render for CounterView {
    fn render(&mut self, _w: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().child(format!("Sightings: {}", self.sightings))
    }
}

#[gpui::test]
async fn test_sighting_increment(cx: &mut TestAppContext) {
    let view = cx.new(|_| CounterView { sightings: 0 });
    view.update(cx, |this, cx| {
        this.sightings += 1;
        cx.notify();
    });
    view.read_with(cx, |this, _| assert_eq!(this.sightings, 1));
}"#;

const S3_E06_SOURCE: &str = r#"/// @static use gpui::{Context, Entity, Subscription, WeakEntity};
/// @static
struct ChildFeed;

struct SafeParent {
    _subs: Vec<Subscription>,
}

impl SafeParent {
    fn attach_cleanly(&mut self, feed: &Entity<ChildFeed>, cx: &mut Context<Self>) {
        let weak: WeakEntity<Self> = cx.entity().downgrade();
        let sub = cx.observe(feed, move |_, _, cx| {
            let _ = weak.update(cx, |_, cx| cx.notify());
        });
        self._subs.push(sub);
    }
}"#;

// ===========================================================================
// SEASON 4: Mastery & Ecosystem (5 Episodes)
// ===========================================================================

const S4_E01_SOURCE: &str = r#"/// @static use gpui::{BoxShadow, IntoElement, div, point, prelude::*, px, rgb, rgba};
/// @static
fn render_elevated_card(title: &'static str) -> impl IntoElement {
    div()
        .p_6()
        .rounded_md()
        .bg(rgb(0x0f131b))
        .border_1()
        .border_color(rgb(0x2a3242))
        .shadow(vec![BoxShadow {
            color: rgba(0x00000088).into(),
            offset: point(px(0.), px(12.)),
            blur_radius: px(28.),
            spread_radius: px(0.),
        }])
        .child(title)
}"#;

const S4_E02_SOURCE: &str = r#"/// @static use gpui::{Context, IntoElement, Render, Window, div, prelude::*};
/// @static
struct CachedDeck {
    dirty: bool,
    summary: String,
}

impl Render for CachedDeck {
    fn render(&mut self, _w: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        if self.dirty {
            self.summary = "42 Specimens Indexed".into();
            self.dirty = false;
        }
        div().p_4().child(self.summary.clone())
    }
}"#;

const S4_E03_SOURCE: &str = r#"/// @static use gpui::{App, TitlebarOptions, WindowOptions, point, px};
/// @static
fn custom_chrome_options() -> WindowOptions {
    WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some("WildAtlas Studio".into()),
            appears_transparent: true,
            traffic_light_position: Some(point(px(14.), px(14.))),
        }),
        ..Default::default()
    }
}"#;

const S4_E04_SOURCE: &str = r#"/// @static use gpui::{Context, IntoElement, Render, Window, div, prelude::*};
/// @static
struct StudioToolbar {
    filter: &'static str,
}

impl Render for StudioToolbar {
    fn render(&mut self, _w: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .gap_3()
            .p_4()
            .child("gpui-component::Button::new(\"filter\")")
            .child(self.filter)
    }
}"#;

const S4_E05_SOURCE: &str = r#"/// @static use gpui::{App, Application};
/// @static
struct WildAtlasRelease {
    version: &'static str,
}

fn main() {
    let release = WildAtlasRelease { version: "1.0.0" };
    Application::new().run(move |cx: &mut App| {
        println!("Launching WildAtlas v{}", release.version);
        cx.activate(true);
    });
}"#;

// ===========================================================================
// Full 4-Season Curriculum (25 Episodes)
// ===========================================================================

pub const SEASONS: &[SeasonSpec] = &[
    SeasonSpec {
        number: "01",
        title: "Core GPUI · WildAtlas Foundations",
        episodes: &[
            EpisodeSpec {
                id: "s1e01",
                number: "01",
                title: "Field Journal Shell",
                subtitle: "Render, div(), .flex_col(), & Specimen Card",
                active_file: "src/main.rs",
                project_files: &["Cargo.toml", "src/main.rs"],
                story: "You open your blank field notebook—WildAtlas—ready to catalog rare flora and fauna across alpine peaks and abyssal reefs. Before you can track sightings, you need a crisp dark-botanical studio shell that renders at 120fps.",
                purpose: "Learn GPUI's Render trait and Flexbox div() builder chain to lay out WildAtlas's root container and your very first Snow Leopard specimen card.",
                next_hook: "The journal looks sharp, but clicking the Ghost Orchid card does nothing—it's a static painting, not a live field log.",
                source: S1_E01_SOURCE,
            },
            EpisodeSpec {
                id: "s1e02",
                number: "02",
                title: "Mark Observed",
                subtitle: "Entity<T>, cx.listener(), & cx.notify()",
                active_file: "src/main.rs",
                project_files: &["Cargo.toml", "src/main.rs"],
                story: "Spotting a Ghost Orchid in the mist means nothing if you can't log it! You wire a tactile click handler so tapping any specimen card flips its Observed status and lights up its emerald border.",
                purpose: "Understand GPUI's reactive loop: cx.listener(...) mutates Entity state safely, and cx.notify() schedules the next frame's re-render.",
                next_hook: "Copying card styles for every creature is getting messy—what if each biome had its own reusable badge and color palette?",
                source: S1_E02_SOURCE,
            },
            EpisodeSpec {
                id: "s1e03",
                number: "03",
                title: "Biome Badges & Themes",
                subtitle: "#[derive(IntoElement)], RenderOnce, & Global",
                active_file: "src/components.rs",
                project_files: &["Cargo.toml", "src/main.rs", "src/theme.rs", "src/components.rs"],
                story: "From Cloud Forest to Abyssal Reef, every habitat deserves its own atmosphere. You extract a reusable BiomeBadge component and store the active BiomeTheme as a GPUI Global.",
                purpose: "Master stateless RenderOnce components with #[derive(IntoElement)] and app-wide Global state read via cx.global::<BiomeTheme>().",
                next_hook: "Clicking badges with a mouse slows down field work—a real naturalist navigates specimens from the keyboard.",
                source: S1_E03_SOURCE,
            },
            EpisodeSpec {
                id: "s1e04",
                number: "04",
                title: "Field Navigation",
                subtitle: "FocusHandle, actions!, on_action, & track_focus",
                active_file: "src/actions.rs",
                project_files: &["Cargo.toml", "src/main.rs", "src/theme.rs", "src/components.rs", "src/actions.rs"],
                story: "With gloved hands in the field, you want J/K and arrow keys to glide through your specimen deck. You wire GPUI's invisible spotlight—Focus—so keyboard actions route straight to WildAtlas.",
                purpose: "Declare typed actions with actions!, bind a FocusHandle using .track_focus(), and handle dispatched commands with .on_action().",
                next_hook: "You can browse specimens at lightning speed, but the journal feels frozen in time—there's no live habitat pulse.",
                source: S1_E04_SOURCE,
            },
            EpisodeSpec {
                id: "s1e05",
                number: "05",
                title: "Habitat Sync Pulse",
                subtitle: "cx.spawn, WeakEntity, & Timer::after",
                active_file: "src/sync.rs",
                project_files: &["Cargo.toml", "src/main.rs", "src/theme.rs", "src/components.rs", "src/actions.rs", "src/sync.rs"],
                story: "Remote wildlife beacons ping every 600ms. You build a non-blocking async heartbeat that pulses the WildAtlas sync indicator without ever freezing clicks or animations.",
                purpose: "Use cx.spawn with WeakEntity<Self> and Timer::after(...).await so background loops stay responsive and never crash on closed views.",
                next_hook: "As WildAtlas grows, keeping the specimen list and detail inspector in one giant struct turns into spaghetti.",
                source: S1_E05_SOURCE,
            },
            EpisodeSpec {
                id: "s1e06",
                number: "06",
                title: "Specimen Event Bus",
                subtitle: "EventEmitter, cx.emit, cx.subscribe, & Subscription",
                active_file: "src/bus.rs",
                project_files: &["Cargo.toml", "src/main.rs", "src/theme.rs", "src/components.rs", "src/actions.rs", "src/sync.rs", "src/bus.rs"],
                story: "You split WildAtlas into a SpecimenList and a DetailInspector. When you pick an Axolotl in the list, the inspector updates automatically via decoupled GPUI events.",
                purpose: "Implement EventEmitter<T>, broadcast events with cx.emit(), and store RAII Subscription handles from cx.subscribe().",
                next_hook: "Everything so far is built from rectangles—what if we draw a real-time GPU habitat radar wave?",
                source: S1_E06_SOURCE,
            },
            EpisodeSpec {
                id: "s1e07",
                number: "07",
                title: "Habitat Radar",
                subtitle: "canvas(), PathBuilder, & request_animation_frame",
                active_file: "src/radar.rs",
                project_files: &["Cargo.toml", "src/main.rs", "src/theme.rs", "src/components.rs", "src/actions.rs", "src/sync.rs", "src/bus.rs", "src/radar.rs"],
                story: "Break out of Flexbox boxes! You paint a glowing 120fps sonar wave directly on the GPU to visualize live acoustic pings from Moon Jellyfish and Alpine ridges.",
                purpose: "Combine canvas(), PathBuilder, window.paint_path(), and window.request_animation_frame() for custom GPU vector graphics.",
                next_hook: "The radar hums, the cards glow—now let's ship WildAtlas v1.0 with a floating Quick-Note modal.",
                source: S1_E07_SOURCE,
            },
            EpisodeSpec {
                id: "s1e08",
                number: "08",
                title: "WildAtlas v1.0",
                subtitle: "deferred() modal, .occlude(), & v1.0 polish",
                active_file: "src/modal.rs",
                project_files: &["Cargo.toml", "src/main.rs", "src/theme.rs", "src/components.rs", "src/actions.rs", "src/sync.rs", "src/bus.rs", "src/radar.rs", "src/modal.rs"],
                story: "Final expedition of Season 1! You add a floating Quick-Note overlay with a dimmed backdrop that blocks click-throughs, bringing WildAtlas v1.0 to life.",
                purpose: "Layer floating modals cleanly above any UI tree using deferred(), .absolute().inset_0(), and .occlude().",
                next_hook: "Season 2 begins: step beneath div() to build a custom Element from scratch!",
                source: S1_E08_SOURCE,
            },
        ],
    },
    SeasonSpec {
        number: "02",
        title: "Deep GPUI · Interactive Craft",
        episodes: &[
            EpisodeSpec {
                id: "s2e01",
                number: "01",
                title: "Custom Element",
                subtitle: "request_layout -> prepaint -> paint",
                active_file: "src/meter.rs",
                project_files: &["Cargo.toml", "src/main.rs", "src/meter.rs"],
                story: "Step beneath div()! You craft a custom HabitatMeter element that measures its own bounds and paints a razor-sharp GPU bar directly.",
                purpose: "Implement GPUI's three-phase Element lifecycle: request_layout, prepaint, and paint.",
                next_hook: "Next up: building a real text search box with EntityInputHandler.",
                source: S2_E01_SOURCE,
            },
            EpisodeSpec {
                id: "s2e02",
                number: "02",
                title: "Text Input & Search",
                subtitle: "EntityInputHandler, cursors, & IME",
                active_file: "src/search.rs",
                project_files: &["Cargo.toml", "src/main.rs", "src/meter.rs", "src/search.rs"],
                story: "With hundreds of field entries, you need instant search. You wire EntityInputHandler so WildAtlas speaks natively to the OS text & IME pipeline.",
                purpose: "Implement EntityInputHandler for text ranges, UTF-16 selections, and live cursor insertion.",
                next_hook: "Next up: dragging specimens to reorder your field deck.",
                source: S2_E02_SOURCE,
            },
            EpisodeSpec {
                id: "s2e03",
                number: "03",
                title: "Drag & Drop Reordering",
                subtitle: "on_drag, on_drop, & drag visuals",
                active_file: "src/deck.rs",
                project_files: &["Cargo.toml", "src/main.rs", "src/meter.rs", "src/search.rs", "src/deck.rs"],
                story: "Reorganize your expedition priority by grabbing a Snow Leopard card and dropping it straight onto another slot.",
                purpose: "Attach typed drag payloads with .on_drag(...) and handle drops with .on_drop(...).",
                next_hook: "Next up: popping out a dedicated specimen card into its own OS window.",
                source: S2_E03_SOURCE,
            },
            EpisodeSpec {
                id: "s2e04",
                number: "04",
                title: "Multi-Window Pop-out",
                subtitle: "open_window, WindowBounds, & companion views",
                active_file: "src/popout.rs",
                project_files: &["Cargo.toml", "src/main.rs", "src/meter.rs", "src/search.rs", "src/deck.rs", "src/popout.rs"],
                story: "Pin a rare Ghost Orchid reference card in a floating companion window while you browse the main WildAtlas journal.",
                purpose: "Spawn independent OS windows with cx.open_window(WindowOptions, ...).",
                next_hook: "Next up: rendering crisp vector icons and specimen photography.",
                source: S2_E04_SOURCE,
            },
            EpisodeSpec {
                id: "s2e05",
                number: "05",
                title: "svg() & img() Assets",
                subtitle: "Vector icons, specimen photos, & asset loading",
                active_file: "src/media.rs",
                project_files: &["Cargo.toml", "src/main.rs", "src/meter.rs", "src/search.rs", "src/deck.rs", "src/popout.rs", "src/media.rs"],
                story: "Bring your field guide to life with crisp tinted SVG biome icons alongside high-resolution specimen photography.",
                purpose: "Use GPUI's svg() and img() elements with SharedString asset paths.",
                next_hook: "Next up: giving habitat beacons fluid spring & wave animations.",
                source: S2_E05_SOURCE,
            },
            EpisodeSpec {
                id: "s2e06",
                number: "06",
                title: "Spring Physics & Motion",
                subtitle: "Animation, with_animation, & smooth easing",
                active_file: "src/motion.rs",
                project_files: &["Cargo.toml", "src/main.rs", "src/meter.rs", "src/search.rs", "src/deck.rs", "src/popout.rs", "src/media.rs", "src/motion.rs"],
                story: "Static UIs feel dead—you give WildAtlas's live habitat beacon a smooth, GPU-driven breathing pulse.",
                purpose: "Attach declarative keyframe/spring animations with .with_animation(...).",
                next_hook: "Season 3 begins: scaling WildAtlas to 10,000 species without dropping a frame!",
                source: S2_E06_SOURCE,
            },
        ],
    },
    SeasonSpec {
        number: "03",
        title: "Production Scale · Real-World WildAtlas",
        episodes: &[
            EpisodeSpec {
                id: "s3e01",
                number: "01",
                title: "10k-Species Virtualized List",
                subtitle: "uniform_list & cx.processor",
                active_file: "src/catalog.rs",
                project_files: &["Cargo.toml", "src/main.rs", "src/catalog.rs"],
                story: "Your field database now holds 10,000 species. Rendering 10k divs at once would crawl—uniform_list renders only what's visible on screen.",
                purpose: "Use uniform_list(...) with cx.processor(...) to virtualize massive scrolling lists at 120fps.",
                next_hook: "Next up: saving field notes to disk without ever stuttering the UI.",
                source: S3_E01_SOURCE,
            },
            EpisodeSpec {
                id: "s3e02",
                number: "02",
                title: "Async Disk Persistence",
                subtitle: "background_spawn, Task, & foreground sync",
                active_file: "src/store.rs",
                project_files: &["Cargo.toml", "src/main.rs", "src/catalog.rs", "src/store.rs"],
                story: "Offload heavy serialization to GPUI's background thread pool, then hop back to the foreground entity to update the UI safely.",
                purpose: "Combine cx.background_spawn(...) with cx.spawn(...) and store Task<()> handles cleanly.",
                next_hook: "Next up: wiring native OS application menus.",
                source: S3_E02_SOURCE,
            },
            EpisodeSpec {
                id: "s3e03",
                number: "03",
                title: "System Menus & Commands",
                subtitle: "Menu, MenuItem, & cx.set_menus",
                active_file: "src/menus.rs",
                project_files: &["Cargo.toml", "src/main.rs", "src/catalog.rs", "src/store.rs", "src/menus.rs"],
                story: "Integrate WildAtlas with the OS menu bar so New Sighting, Export Catalog, and Quit feel native on every desktop.",
                purpose: "Register Menu and MenuItem::action entries via cx.set_menus(...).",
                next_hook: "Next up: making every specimen card keyboard-reachable and screen-reader friendly.",
                source: S3_E03_SOURCE,
            },
            EpisodeSpec {
                id: "s3e04",
                number: "04",
                title: "Accessibility & Tab Stops",
                subtitle: "accesskit, .tab_stop(true), & focus order",
                active_file: "src/a11y.rs",
                project_files: &["Cargo.toml", "src/main.rs", "src/catalog.rs", "src/store.rs", "src/menus.rs", "src/a11y.rs"],
                story: "Great desktop software works for everyone. You make specimen cards Tab-navigable and ready for assistive technologies.",
                purpose: "Configure .tab_stop(true), .id(...), and .track_focus(...) for accessible keyboard traversal.",
                next_hook: "Next up: writing fast, deterministic UI tests with #[gpui::test].",
                source: S3_E04_SOURCE,
            },
            EpisodeSpec {
                id: "s3e05",
                number: "05",
                title: "Automated UI Tests",
                subtitle: "#[gpui::test] & TestAppContext",
                active_file: "tests/sighting_test.rs",
                project_files: &["Cargo.toml", "src/main.rs", "src/catalog.rs", "src/store.rs", "src/menus.rs", "src/a11y.rs", "tests/sighting_test.rs"],
                story: "Before shipping updates, you verify WildAtlas's sighting counter logic automatically in headless GPUI tests.",
                purpose: "Write async GPUI unit/integration tests using #[gpui::test] and TestAppContext.",
                next_hook: "Next up: hunting down memory leaks and zombie subscriptions.",
                source: S3_E05_SOURCE,
            },
            EpisodeSpec {
                id: "s3e06",
                number: "06",
                title: "Leak Detection",
                subtitle: "GPUI_LEAK_DETECTION & WeakEntity discipline",
                active_file: "src/leaks.rs",
                project_files: &["Cargo.toml", "src/main.rs", "src/catalog.rs", "src/store.rs", "src/menus.rs", "src/a11y.rs", "src/leaks.rs"],
                story: "Ensure long-running field sessions never leak entities or cycles by pairing WeakEntity with RAII Subscription storage.",
                purpose: "Prevent reference cycles with WeakEntity::downgrade() and GPUI_LEAK_DETECTION.",
                next_hook: "Season 4 begins: mastering shadows, profiling, and shipping WildAtlas!",
                source: S3_E06_SOURCE,
            },
        ],
    },
    SeasonSpec {
        number: "04",
        title: "Mastery & Ecosystem",
        episodes: &[
            EpisodeSpec {
                id: "s4e01",
                number: "01",
                title: "Shadows & Depth",
                subtitle: "BoxShadow, PaintQuad, & layered surfaces",
                active_file: "src/depth.rs",
                project_files: &["Cargo.toml", "src/main.rs", "src/depth.rs"],
                story: "Elevate WildAtlas's floating cards with soft, GPU-rendered BoxShadow depth against the obsidian studio canvas.",
                purpose: "Configure BoxShadow vectors and layered dark-glass borders.",
                next_hook: "Next up: profiling frames and eliminating unnecessary allocations.",
                source: S4_E01_SOURCE,
            },
            EpisodeSpec {
                id: "s4e02",
                number: "02",
                title: "Render Optimization",
                subtitle: "Dirty flags & zero-alloc render()",
                active_file: "src/perf.rs",
                project_files: &["Cargo.toml", "src/main.rs", "src/depth.rs", "src/perf.rs"],
                story: "Keep render() blazing fast by caching derived summary strings behind dirty flags instead of recomputing every frame.",
                purpose: "Avoid redundant work inside Render::render() for locked 120fps performance.",
                next_hook: "Next up: custom transparent titlebars and native window chrome.",
                source: S4_E02_SOURCE,
            },
            EpisodeSpec {
                id: "s4e03",
                number: "03",
                title: "Native Window Chrome",
                subtitle: "WindowOptions & TitlebarOptions",
                active_file: "src/chrome.rs",
                project_files: &["Cargo.toml", "src/main.rs", "src/depth.rs", "src/perf.rs", "src/chrome.rs"],
                story: "Blend WildAtlas's dark obsidian surface right up into the OS titlebar with custom traffic-light positioning.",
                purpose: "Configure TitlebarOptions inside WindowOptions for seamless native chrome.",
                next_hook: "Next up: integrating gpui-component for complex studio controls.",
                source: S4_E03_SOURCE,
            },
            EpisodeSpec {
                id: "s4e04",
                number: "04",
                title: "gpui-component Integration",
                subtitle: "When to build raw vs. reach for a library",
                active_file: "src/toolbar.rs",
                project_files: &["Cargo.toml", "src/main.rs", "src/depth.rs", "src/perf.rs", "src/chrome.rs", "src/toolbar.rs"],
                story: "Combine your custom GPUI craft with battle-tested gpui-component widgets for tables, inputs, and toolbars.",
                purpose: "Architect clean boundaries between custom GPUI views and community component libraries.",
                next_hook: "Final episode: packaging and distributing WildAtlas to the world!",
                source: S4_E04_SOURCE,
            },
            EpisodeSpec {
                id: "s4e05",
                number: "05",
                title: "Packaging WildAtlas",
                subtitle: "Application::new(), release builds, & launch",
                active_file: "src/main.rs",
                project_files: &["Cargo.toml", "src/main.rs", "src/depth.rs", "src/perf.rs", "src/chrome.rs", "src/toolbar.rs"],
                story: "You've journeyed from a blank div() to a full-featured, GPU-accelerated desktop app. Time to package WildAtlas for release!",
                purpose: "Wire Application::new().run(...) cleanly and prepare a production GPUI binary.",
                next_hook: "Congratulations—you've completed all 4 Seasons of Ghost-Type GPUI!",
                source: S4_E05_SOURCE,
            },
        ],
    },
];
