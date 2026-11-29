use crate::curriculum::{EpisodeSpec, SeasonSpec};

const S7_E01_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Context, FocusHandle, IntoElement, Render, Window, accesskit, div,
/// @static     prelude::*, rgb,
/// @static };
/// @static
struct AccessibleConsole {
    focus: FocusHandle,
    armed: bool,
}

impl Render for AccessibleConsole {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .tab_group()
            .flex()
            .gap_3()
            .child(
                div()
                    .id("arm-thrusters-btn")
                    .track_focus(&self.focus)
                    .tab_stop(true)
                    .tab_index(0)
                    .aria_role(accesskit::Role::Button)
                    .aria_label("Arm Warp Thrusters")
                    .on_a11y_action(accesskit::Action::Click, cx.listener(|this, _, _w, cx| {
                        this.armed = !this.armed;
                        cx.notify();
                    }))
                    .p_3()
                    .rounded_md()
                    .bg(rgb(0x11151e))
                    .child(if self.armed { "Thrusters Armed" } else { "Arm Thrusters" }),
            )
    }
}"#;

const S7_E02_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Bounds, ContentMask, Context, IntoElement, Pixels, Render, SharedString,
/// @static     Window, canvas, div, prelude::*, px, rgb,
/// @static };
/// @static
struct OptimizedBridge {
    dirty: bool,
    cached_title: SharedString,
}

impl OptimizedBridge {
    fn sync_cache(&mut self, next: &str) {
        if self.dirty {
            self.cached_title = SharedString::from(next.to_owned());
            self.dirty = false;
        }
    }
}

impl Render for OptimizedBridge {
    fn render(&mut self, _w: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let title = self.cached_title.clone();
        div().flex().flex_col().gap_2().child(title).child(
            canvas(
                |bounds, _, _| bounds,
                |bounds: Bounds<Pixels>, _, window, _| {
                    window.with_content_mask(Some(ContentMask { bounds }), |window| {
                        window.paint_quad(gpui::fill(bounds, rgb(0x11151e)));
                    });
                },
            )
            .w(px(240.))
            .h(px(64.)),
        )
    }
}"#;

const S7_E03_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Context, FocusHandle, IntoElement, Keystroke, Render, TestAppContext,
/// @static     Window, div, prelude::*,
/// @static };
/// @static
struct IgnitionSwitch {
    focus: FocusHandle,
    ignited: bool,
}

impl Render for IgnitionSwitch {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, ev: &gpui::KeyDownEvent, _w, cx| {
                if ev.keystroke.key == "enter" {
                    this.ignited = true;
                    cx.notify();
                }
            }))
            .child(if self.ignited { "IGNITED" } else { "STANDBY" })
    }
}

#[gpui::test]
async fn enter_key_ignites_thrusters(cx: &mut TestAppContext) {
    let (view, vcx) = cx.add_window_view(|_w, cx| IgnitionSwitch {
        focus: cx.focus_handle(),
        ignited: false,
    });
    vcx.dispatch_keystroke(Keystroke::parse("enter").unwrap());
    cx.run_until_parked();
    let is_ignited = view.read_with(cx, |v, _| v.ignited);
    assert!(is_ignited);
}"#;

const S7_E04_SOURCE: &str = r#"/// @static use gpui::{Context, Entity, LeakDetectorSnapshot, WeakEntity};
/// @static
struct TelemetryFeed;

struct LeakSafeBridge {
    feed: Option<WeakEntity<TelemetryFeed>>,
}

impl LeakSafeBridge {
    fn attach_safely(&mut self, feed: &Entity<TelemetryFeed>, cx: &mut Context<Self>) {
        // Store WeakEntity to break reference cycles across bridge views.
        self.feed = Some(feed.downgrade());
        let snapshot = LeakDetectorSnapshot::capture(cx);
        let _active_entities = snapshot.entity_count();
    }
}"#;

const S7_E05_SOURCE: &str = r#"/// @static use gpui::{App, Context, IntoElement, Render, Window, WindowOptions, div, prelude::*};
/// @static use gpui_platform::application;
/// @static
struct HelioOsApp;

impl Render for HelioOsApp {
    fn render(&mut self, _w: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        // Use gpui-component for standard controls; keep custom bridge views raw GPUI.
        div().p_6().child("HELIO-OS v1.0 · Escape Velocity Achieved")
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.open_window(WindowOptions::default(), |_w, cx| cx.new(|_| HelioOsApp))
            .unwrap();
    });
}"#;

pub const SEASON: SeasonSpec = SeasonSpec {
    number: "07",
    title: "Escape Velocity · Production GPUI",
    episodes: &[
        EpisodeSpec {
            id: "s7e01",
            number: "01",
            title: "Accessibility & Tab Order",
            subtitle: "accesskit Role/aria_*/on_a11y_action & tab_stop/tab_index/tab_group",
            active_file: "src/a11y.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/vault.rs",
                "src/a11y.rs",
            ],
            lore: "SERA: \"Smoke's rolling off the starboard console—if visibility drops, I need to arm the thrusters blind by Tab order and voice readout!\"\n\nVEX: \"Wire up accesskit roles, aria_label, on_a11y_action, and clean tab_index order right now.\"",
            source: S7_E01_SOURCE,
        },
        EpisodeSpec {
            id: "s7e02",
            number: "02",
            title: "120fps Bridge Optimization",
            subtitle: "Dirty flags, zero-alloc render(), & Window::with_content_mask",
            active_file: "src/perf.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/a11y.rs",
                "src/perf.rs",
            ],
            lore: "VEX: \"T-minus ninety seconds to periapsis. If render() stutters on heap allocations now, we miss the slingshot window!\"\n\nSERA: \"Cache titles with dirty flags and clip off-screen quads with Window::with_content_mask—keep us locked at 120fps.\"",
            source: S7_E02_SOURCE,
        },
        EpisodeSpec {
            id: "s7e03",
            number: "03",
            title: "Automated Pre-Flight UI Tests",
            subtitle: "#[gpui::test], TestAppContext, dispatch_keystroke, & run_until_parked",
            active_file: "tests/bridge_ui_test.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/a11y.rs",
                "src/perf.rs",
                "tests/bridge_ui_test.rs",
            ],
            lore: "SERA: \"We get ONE shot at the ignition key. Prove it works before I press it.\"\n\nVEX: \"Run a headless #[gpui::test] with TestAppContext and dispatch_keystroke(\"enter\")—zero guesswork, 100% verified.\"",
            source: S7_E03_SOURCE,
        },
        EpisodeSpec {
            id: "s7e04",
            number: "04",
            title: "Zero-Leak Warp Jump",
            subtitle: "GPUI_LEAK_DETECTION, LeakDetectorSnapshot, & WeakEntity",
            active_file: "src/leaks.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/a11y.rs",
                "src/perf.rs",
                "src/leaks.rs",
                "tests/bridge_ui_test.rs",
            ],
            lore: "VEX: \"Hold on—telemetry memory is climbing! A strong Entity cycle will crash the nav computer mid-warp!\"\n\nSERA: \"Downgrade it to WeakEntity and check LeakDetectorSnapshot—clean ship before ignition.\"",
            source: S7_E04_SOURCE,
        },
        EpisodeSpec {
            id: "s7e05",
            number: "05",
            title: "Escape Velocity Release Build",
            subtitle: "gpui-component boundaries & gpui_platform::application() release build",
            active_file: "src/main.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/a11y.rs",
                "src/perf.rs",
                "src/leaks.rs",
                "tests/bridge_ui_test.rs",
            ],
            lore: "[The warp core roars. Helios-9 breaks clean out of the blue dwarf's gravity well into open starlight.]\n\nVEX: \"Oh—and I finished decoding the pod's last log. You sent that beacon back through the gravity fold to warn yourself. Clever.\"\n\nSERA (smiling): \"Ship the final HELIO-OS v1.0 release build, Engineer. Let's go home.\"",
            source: S7_E05_SOURCE,
        },
    ],
};
