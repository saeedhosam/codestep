use crate::curriculum::{EpisodeSpec, SeasonSpec};

const S7_E01_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Context, FocusHandle, IntoElement, Render, Window, accesskit, div,
/// @static     prelude::*, rgb,
/// @static };
/// @static
struct AccessibleSpecimen {
    focus: FocusHandle,
    name: &'static str,
    observed: bool,
}

impl Render for AccessibleSpecimen {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("specimen-group")
            .tab_group()
            .child(
                div()
                    .id("specimen-toggle")
                    .track_focus(&self.focus)
                    .tab_stop(true)
                    .tab_index(0)
                    .aria_role(accesskit::Role::Button)
                    .aria_label(self.name)
                    .aria_checked(self.observed)
                    .on_a11y_action(accesskit::Action::Click, cx.listener(|this, _, _w, cx| {
                        this.observed = !this.observed;
                        cx.notify();
                    }))
                    .p_4()
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(0x22d3ee))
                    .child(self.name),
            )
    }
}"#;

const S7_E02_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Bounds, ContentMask, Context, IntoElement, Pixels, Render, SharedString,
/// @static     Window, canvas, div, prelude::*,
/// @static };
/// @static
struct OptimizedCatalog {
    dirty: bool,
    cached_summary: SharedString,
    count: usize,
}

impl OptimizedCatalog {
    fn paint_clipped(bounds: Bounds<Pixels>, window: &mut Window) {
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            window.paint_quad(gpui::fill(bounds, gpui::rgb(0x11151e)));
        });
    }
}

impl Render for OptimizedCatalog {
    fn render(&mut self, _w: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        if self.dirty {
            self.cached_summary = format!("{} Specimens Indexed", self.count).into();
            self.dirty = false;
        }
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(self.cached_summary.clone())
            .child(canvas(|_, _, _| (), |bounds, _, window, _| {
                Self::paint_clipped(bounds, window);
            }))
    }
}"#;

const S7_E03_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Context, FocusHandle, IntoElement, Keystroke, Render, TestAppContext, Window,
/// @static     actions, div, prelude::*,
/// @static };
/// @static
actions!(wild_atlas, [LogSighting]);

struct FieldCounter {
    focus: FocusHandle,
    sightings: usize,
}

impl Render for FieldCounter {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &LogSighting, _w, cx| {
                this.sightings += 1;
                cx.notify();
            }))
            .child(format!("Sightings: {}", self.sightings))
    }
}

#[gpui::test]
async fn test_keystroke_logs_sighting(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_w, cx| FieldCounter {
        focus: cx.focus_handle(),
        sightings: 0,
    });
    cx.dispatch_keystroke(Keystroke::parse("cmd-l").unwrap());
    cx.run_until_parked();
    view.read_with(cx, |this, _| assert_eq!(this.sightings, 1));
}"#;

const S7_E04_SOURCE: &str = r#"/// @static use gpui::{Context, Entity, LeakDetectorSnapshot, Subscription, WeakEntity};
/// @static
struct TelemetryFeed;

struct LeakFreeInspector {
    _subs: Vec<Subscription>,
}

impl LeakFreeInspector {
    fn observe_safely(&mut self, feed: &Entity<TelemetryFeed>, cx: &mut Context<Self>) {
        // Run with GPUI_LEAK_DETECTION=1 to catch retained entity cycles.
        let before = LeakDetectorSnapshot::capture();
        let weak: WeakEntity<Self> = cx.entity().downgrade();
        let sub = cx.observe(feed, move |_, _, cx| {
            let _ = weak.update(cx, |_, cx| cx.notify());
        });
        self._subs.push(sub);
        let _after = LeakDetectorSnapshot::capture();
        let _ = before;
    }
}"#;

const S7_E05_SOURCE: &str = r#"/// @static use gpui::{App, Context, IntoElement, Render, Window, div, prelude::*};
/// @static use gpui_platform::application;
/// @static
struct WildAtlasRelease {
    version: &'static str,
    filter: &'static str,
}

impl Render for WildAtlasRelease {
    fn render(&mut self, _w: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        // Use gpui-component for standard controls; keep custom specimen views raw GPUI.
        div()
            .flex()
            .gap_3()
            .p_4()
            .child("gpui_component::Button::new(\"filter-biome\")")
            .child(self.filter)
            .child(self.version)
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.activate(true);
    });
}"#;

pub const SEASON: SeasonSpec = SeasonSpec {
    number: "07",
    title: "Production Scale, Accessibility & Verification",
    episodes: &[
        EpisodeSpec {
            id: "s7e01",
            number: "01",
            title: "Accessibility & Tab Order",
            subtitle: "accesskit Role/aria_*/on_a11y_action & tab_stop/tab_index/tab_group",
            active_file: "src/a11y.rs",
            project_files: &["Cargo.toml", "src/main.rs", "src/a11y.rs"],
            lore: "The Great Herbarium welcomes every naturalist—whether guided by lantern-light, screen-reader voice, or keyboard alone through the dark stacks. By marking each specimen shelf with accesskit roles, aria labels, and ordered tab_group stops, no creature remains hidden from any scholar.",
            source: S7_E01_SOURCE,
        },
        EpisodeSpec {
            id: "s7e02",
            number: "02",
            title: "Render & GPU Optimization",
            subtitle: "Dirty flags, zero-alloc render(), & Window::with_content_mask",
            active_file: "src/perf.rs",
            project_files: &["Cargo.toml", "src/main.rs", "src/a11y.rs", "src/perf.rs"],
            lore: "When ten thousand pressed ferns and moth plates shimmer across the atlas at once, re-scribing unchanged labels every frame wastes precious lamp oil. Caching derived SharedStrings behind dirty flags and bounding GPU draws with Window::with_content_mask keeps the glass silk-smooth at 120fps.",
            source: S7_E02_SOURCE,
        },
        EpisodeSpec {
            id: "s7e03",
            number: "03",
            title: "Automated UI Tests",
            subtitle: "#[gpui::test], TestAppContext, dispatch_keystroke, & run_until_parked",
            active_file: "tests/atlas_ui_test.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/a11y.rs",
                "src/perf.rs",
                "tests/atlas_ui_test.rs",
            ],
            lore: "Before marching into the uncharted northern pass, careful expedition leaders test every brass compass needle by hearthlight. Armed with #[gpui::test] and TestAppContext, we dispatch keystrokes and run_until_parked to verify every sighting counter without lifting a single window.",
            source: S7_E03_SOURCE,
        },
        EpisodeSpec {
            id: "s7e04",
            number: "04",
            title: "Leak Detection",
            subtitle: "GPUI_LEAK_DETECTION, LeakDetectorSnapshot, & WeakEntity",
            active_file: "src/leaks.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/a11y.rs",
                "src/perf.rs",
                "tests/atlas_ui_test.rs",
                "src/leaks.rs",
            ],
            lore: "Long voyages breed subtle ghosts: forgotten strong handles clinging to closed chambers long after the expedition has moved on. Pairing WeakEntity discipline with GPUI_LEAK_DETECTION and LeakDetectorSnapshot sweeps the archive clean of lingering phantoms.",
            source: S7_E04_SOURCE,
        },
        EpisodeSpec {
            id: "s7e05",
            number: "05",
            title: "Ecosystem & Packaging",
            subtitle: "gpui-component boundaries & gpui_platform::application() release build",
            active_file: "src/main.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/a11y.rs",
                "src/perf.rs",
                "tests/atlas_ui_test.rs",
                "src/leaks.rs",
            ],
            lore: "Master artisans know which clasps to draw from the guild's gpui-component foundry and which living specimen views to forge by hand. With all seven volumes bound, we seal the release binary through gpui_platform::application() and send WildAtlas out across the realm.",
            source: S7_E05_SOURCE,
        },
    ],
};
