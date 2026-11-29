use crate::curriculum::{EpisodeSpec, SeasonSpec};

const S6_E01_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Context, IntoElement, Render, SpringAnimation, SpringConfig, Window, div,
/// @static     prelude::*, px, rgb,
/// @static };
/// @static
struct ThrusterPanel {
    expanded: bool,
}

impl Render for ThrusterPanel {
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let target_w = if self.expanded { 320.0 } else { 140.0 };
        let spring = SpringConfig::stiff();
        let reduce = window.reduce_motion();

        div()
            .p_4()
            .rounded_md()
            .bg(rgb(0x11151e))
            .child("Warp Thruster Telemetry")
            .with_spring(
                "thruster-spring",
                SpringAnimation::new(spring, target_w).instant_if(reduce),
                |el, width| el.w(px(width)),
            )
    }
}"#;

const S6_E02_SOURCE: &str = r#"/// @static use gpui::{Context, IntoElement, Render, Window, actions, div, prelude::*, rgb};
/// @static
actions!(helio_os, [Undo, Redo]);

trait Command {
    fn apply(&self, plan: &mut String);
    fn revert(&self, plan: &mut String);
}

struct RenameCourse {
    before: String,
    after: String,
}

impl Command for RenameCourse {
    fn apply(&self, plan: &mut String) {
        *plan = self.after.clone();
    }

    fn revert(&self, plan: &mut String) {
        *plan = self.before.clone();
    }
}

struct FlightHistory {
    course: String,
    undo_stack: Vec<Box<dyn Command>>,
    redo_stack: Vec<Box<dyn Command>>,
}

impl Render for FlightHistory {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .p_4()
            .bg(rgb(0x11151e))
            .on_action(cx.listener(|this, _: &Undo, _w, cx| {
                if let Some(cmd) = this.undo_stack.pop() {
                    cmd.revert(&mut this.course);
                    this.redo_stack.push(cmd);
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &Redo, _w, cx| {
                if let Some(cmd) = this.redo_stack.pop() {
                    cmd.apply(&mut this.course);
                    this.undo_stack.push(cmd);
                    cx.notify();
                }
            }))
            .child(self.course.clone())
    }
}"#;

const S6_E03_SOURCE: &str = r#"/// @static use gpui::{
/// @static     App, Bounds, BoxShadow, Element, ElementId, GlobalElementId, IntoElement,
/// @static     LayoutId, Pixels, Style, Window, fill, hsla, point, px, rgb, size,
/// @static };
/// @static
struct ReactorMeter {
    output: f32,
}

impl IntoElement for ReactorMeter {
    type Element = Self;
    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for ReactorMeter {
    type RequestLayoutState = ();
    type PrepaintState = Bounds<Pixels>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.size.width = px(180.).into();
        style.size.height = px(16.).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _window: &mut Window,
        _cx: &mut App,
    ) -> Bounds<Pixels> {
        bounds
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _pre: &mut Bounds<Pixels>,
        window: &mut Window,
        _cx: &mut App,
    ) {
        let filled = size(bounds.size.width * self.output.clamp(0.0, 1.0), bounds.size.height);
        window.paint_quad(fill(bounds, rgb(0x1e2430)));
        window.paint_quad(fill(Bounds::new(bounds.origin, filled), rgb(0x34d399)));
        let _shadow = BoxShadow {
            color: hsla(0.55, 0.9, 0.5, 0.35),
            offset: point(px(0.), px(4.)),
            blur_radius: px(12.),
            spread_radius: px(0.),
        };
    }
}"#;

const S6_E04_SOURCE: &str = r#"/// @static use gpui::{
/// @static     App, Menu, MenuItem, SystemNotification, TitlebarOptions, WindowOptions,
/// @static     actions, px,
/// @static };
/// @static
actions!(helio_os, [IgniteCore, Quit]);

fn configure_bridge_chrome(cx: &mut App) -> WindowOptions {
    cx.set_menus(vec![Menu {
        name: "HelioOS".into(),
        items: vec![
            MenuItem::action("Ignite Warp Core", IgniteCore),
            MenuItem::separator(),
            MenuItem::action("Quit HelioOS", Quit),
        ],
    }]);

    cx.notify_system(SystemNotification::new(
        "HelioOS Proximity Alert",
        "Gravity well threshold reached — ready for burn",
    ));

    WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some("HELIO-OS // ISV Helios-9".into()),
            appears_transparent: true,
            traffic_light_position: Some(gpui::point(px(12.), px(12.))),
        }),
        ..Default::default()
    }
}"#;

const S6_E05_SOURCE: &str = r#"/// @static use gpui::{Context, Task};
/// @static use std::path::PathBuf;
/// @static
struct BlackBoxVault {
    path: PathBuf,
    saving: bool,
    save_task: Option<Task<()>>,
}

impl BlackBoxVault {
    fn save_flight_log(&mut self, payload: String, cx: &mut Context<Self>) {
        self.saving = true;
        cx.notify();
        let path = self.path.clone();
        let write_job = cx.background_spawn(async move {
            std::fs::write(&path, payload)
        });
        let task = cx.spawn(|weak, mut cx| async move {
            let _ = write_job.await;
            let _ = weak.update(&mut cx, |this, cx| {
                this.saving = false;
                cx.notify();
            });
        });
        self.save_task = Some(task);
    }
}"#;

pub const SEASON: SeasonSpec = SeasonSpec {
    number: "06",
    title: "Warp Core · Motion & Native Chrome",
    episodes: &[
        EpisodeSpec {
            id: "s6e01",
            number: "01",
            title: "Spring-Physics Cockpit Panels",
            subtitle: "SpringConfig, SpringAnimation, with_spring, & reduce_motion()",
            active_file: "src/motion.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/workbench.rs",
                "src/motion.rs",
            ],
            lore: "[The blue dwarf's gravity well begins rattling the deck plates.]\n\nVEX: \"Three valves fixed! Now let's make the thruster panels glide with real SpringAnimation physics—and respect window.reduce_motion() so nobody gets motion sick in zero-G.\"",
            source: S6_E01_SOURCE,
        },
        EpisodeSpec {
            id: "s6e02",
            number: "02",
            title: "Flight-Plan Undo/Redo Stack",
            subtitle: "Vec<Box<dyn Command>> & actions!(Undo, Redo)",
            active_file: "src/history.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/motion.rs",
                "src/history.rs",
            ],
            lore: "SERA: \"I just typed the wrong slingshot vector by one decimal place—please tell me we have Undo!\"\n\nVEX: \"We're about to. Build a Vec<Box<dyn Command>> stack with Undo and Redo actions so any bad course entry rewinds instantly.\"",
            source: S6_E02_SOURCE,
        },
        EpisodeSpec {
            id: "s6e03",
            number: "03",
            title: "Custom Reactor Core Element",
            subtitle: "Element request_layout/prepaint/paint, with_element_state, & BoxShadow",
            active_file: "src/reactor.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/motion.rs",
                "src/history.rs",
                "src/reactor.rs",
            ],
            lore: "VEX: \"Standard divs can't render the warp core's live plasma output bar.\"\n\nSERA: \"Drop down to GPUI's low-level Element trait—request_layout, prepaint, and paint—and give our ReactorMeter a crisp BoxShadow glow.\"",
            source: S6_E03_SOURCE,
        },
        EpisodeSpec {
            id: "s6e04",
            number: "04",
            title: "Native Bridge Chrome & OS Menus",
            subtitle: "WindowOptions, TitlebarOptions, cx.set_menus, & SystemNotification",
            active_file: "src/chrome.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/motion.rs",
                "src/history.rs",
                "src/reactor.rs",
                "src/chrome.rs",
            ],
            lore: "SERA: \"If I switch windows to check the star charts, I still need an OS-level alert when we hit the gravity threshold!\"\n\nVEX: \"Configure TitlebarOptions, wire native top menus with cx.set_menus, and fire SystemNotification alerts straight to the OS.\"",
            source: S6_E04_SOURCE,
        },
        EpisodeSpec {
            id: "s6e05",
            number: "05",
            title: "Async Black-Box Vault",
            subtitle: "background_spawn, Task<R>, & foreground sync",
            active_file: "src/vault.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/motion.rs",
                "src/history.rs",
                "src/reactor.rs",
                "src/chrome.rs",
                "src/vault.rs",
            ],
            lore: "VEX: \"When we fire the warp core, the power bus might blink. If we don't save the flight log to disk first, we lose everything.\"\n\nSERA: \"Write it on a background thread with background_spawn and sync back via Task<R> so the bridge never freezes mid-burn.\"",
            source: S6_E05_SOURCE,
        },
    ],
};
