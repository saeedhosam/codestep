use crate::curriculum::{EpisodeSpec, SeasonSpec};

const S6_E01_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Context, IntoElement, Render, SpringAnimation, SpringConfig, Window, div,
/// @static     prelude::*, px, rgb,
/// @static };
/// @static
struct SpecimenDrawer {
    open: bool,
}

impl Render for SpecimenDrawer {
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let target = if self.open { 0.0 } else { -240.0 };
        let base = div()
            .w(px(240.0))
            .p_4()
            .rounded_md()
            .bg(rgb(0x11151e))
            .child("Nocturnal Field Drawer");

        if window.reduce_motion() {
            return base.ml(px(target)).into_any_element();
        }

        let spring = SpringAnimation::new(SpringConfig {
            stiffness: 260.0,
            damping: 24.0,
            mass: 1.0,
        });
        base.with_spring("drawer-slide", spring, move |el, value| {
            el.ml(px(target * (1.0 - value)))
        })
        .into_any_element()
    }
}"#;

const S6_E02_SOURCE: &str = r#"/// @static use gpui::{Context, IntoElement, Render, Window, actions, div, prelude::*};
/// @static
actions!(wild_atlas, [Undo, Redo]);

trait Command {
    fn apply(&self, notes: &mut Vec<String>);
    fn revert(&self, notes: &mut Vec<String>);
}

struct AddNote(String);

impl Command for AddNote {
    fn apply(&self, notes: &mut Vec<String>) {
        notes.push(self.0.clone());
    }

    fn revert(&self, notes: &mut Vec<String>) {
        notes.pop();
    }
}

struct AtlasHistory {
    notes: Vec<String>,
    undo_stack: Vec<Box<dyn Command>>,
    redo_stack: Vec<Box<dyn Command>>,
}

impl Render for AtlasHistory {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .on_action(cx.listener(|this, _: &Undo, _w, cx| {
                if let Some(cmd) = this.undo_stack.pop() {
                    cmd.revert(&mut this.notes);
                    this.redo_stack.push(cmd);
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &Redo, _w, cx| {
                if let Some(cmd) = this.redo_stack.pop() {
                    cmd.apply(&mut this.notes);
                    this.undo_stack.push(cmd);
                    cx.notify();
                }
            }))
            .child(format!("Logged notes: {}", self.notes.len()))
    }
}"#;

const S6_E03_SOURCE: &str = r#"/// @static use gpui::{
/// @static     App, Bounds, BoxShadow, Element, ElementId, GlobalElementId, IntoElement,
/// @static     LayoutId, Pixels, Style, Window, fill, point, px, rgb, rgba, size,
/// @static };
/// @static
struct ElevationMeter {
    id: ElementId,
    ratio: f32,
}

impl IntoElement for ElevationMeter {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for ElevationMeter {
    type RequestLayoutState = ();
    type PrepaintState = f32;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _w: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.height = px(12.0).into();
        (cx.request_layout(style, []), ())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        _cx: &mut App,
    ) -> f32 {
        window.with_element_state(id.unwrap(), |prev: Option<f32>, _| {
            let smoothed = prev.unwrap_or(self.ratio) * 0.8 + self.ratio * 0.2;
            (smoothed, smoothed)
        })
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        smoothed: &mut f32,
        window: &mut Window,
        _cx: &mut App,
    ) {
        let shadow = BoxShadow {
            color: rgba(0x00000088).into(),
            offset: point(px(0.0), px(6.0)),
            blur_radius: px(16.0),
            spread_radius: px(0.0),
        };
        window.paint_shadows(bounds, gpui::Corners::all(px(6.0)), &[shadow]);
        let bar = Bounds::new(
            bounds.origin,
            size(bounds.size.width * *smoothed, bounds.size.height),
        );
        window.paint_quad(fill(bar, rgb(0x22d3ee)));
    }
}"#;

const S6_E04_SOURCE: &str = r#"/// @static use gpui::{
/// @static     App, Menu, MenuItem, SystemNotification, TitlebarOptions, WindowOptions,
/// @static     actions, point, px,
/// @static };
/// @static
actions!(wild_atlas, [NewSighting, ExportArchive, QuitAtlas]);

fn chrome_window_options() -> WindowOptions {
    WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some("WildAtlas Observatory".into()),
            appears_transparent: true,
            traffic_light_position: Some(point(px(14.0), px(14.0))),
        }),
        ..Default::default()
    }
}

fn wire_os_craft(cx: &mut App) {
    cx.set_menus(vec![Menu {
        name: "WildAtlas".into(),
        items: vec![
            MenuItem::action("New Sighting", NewSighting),
            MenuItem::action("Export Archive", ExportArchive),
            MenuItem::separator(),
            MenuItem::action("Quit WildAtlas", QuitAtlas),
        ],
    }]);
    SystemNotification::new("Rare Sighting Logged")
        .body("Snow Leopard confirmed on the northern ridge.")
        .show(cx);
}"#;

const S6_E05_SOURCE: &str = r#"/// @static use gpui::{Context, Task};
/// @static use std::path::PathBuf;
/// @static
struct ArchiveVault {
    path: PathBuf,
    entries: Vec<String>,
    _flush_task: Option<Task<()>>,
}

impl ArchiveVault {
    fn save_entry(&mut self, entry: String, cx: &mut Context<Self>) {
        let target = self.path.clone();
        let task = cx.spawn(|this, mut cx| async move {
            let written = cx
                .background_spawn(async move {
                    let _ = std::fs::write(&target, entry.as_bytes());
                    entry
                })
                .await;
            let _ = this.update(&mut cx, |vault, cx| {
                vault.entries.push(written);
                cx.notify();
            });
        });
        self._flush_task = Some(task);
    }
}"#;

pub const SEASON: SeasonSpec = SeasonSpec {
    number: "06",
    title: "Motion, Undo/Redo, Custom Elements & OS Craft",
    episodes: &[
        EpisodeSpec {
            id: "s6e01",
            number: "01",
            title: "Physics Springs & Motion",
            subtitle: "SpringConfig, SpringAnimation, with_spring, & reduce_motion()",
            active_file: "src/motion.rs",
            project_files: &["Cargo.toml", "src/main.rs", "src/motion.rs"],
            lore: "Nothing wild moves in stiff straight lines—a barn owl settles onto a pine bough with quiet weight, and a reed bends gently before the gale. Using SpringConfig and with_spring, our drawers glide with natural heft while honoring window.reduce_motion() for scholars who prefer stillness.",
            source: S6_E01_SOURCE,
        },
        EpisodeSpec {
            id: "s6e02",
            number: "02",
            title: "Atlas Undo/Redo Command Stack",
            subtitle: "Vec<Box<dyn Command>> & actions!(Undo, Redo)",
            active_file: "src/history.rs",
            project_files: &["Cargo.toml", "src/main.rs", "src/motion.rs", "src/history.rs"],
            lore: "Even the steadiest field naturalist smudges a taxonomy line when lantern oil runs low in a mountain tent. By recording each edit as a reversible Command inside paired undo and redo stacks, our ledger lets every stroke be unwound or restored without fear.",
            source: S6_E02_SOURCE,
        },
        EpisodeSpec {
            id: "s6e03",
            number: "03",
            title: "Custom Element & Layered Depth",
            subtitle: "Element request_layout/prepaint/paint, with_element_state, & BoxShadow",
            active_file: "src/meter.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/motion.rs",
                "src/history.rs",
                "src/meter.rs",
            ],
            lore: "Ready-made wooden trays cannot hold the subtle barometer of a brewing highland squall. Stepping beneath div() into the threefold ritual of Element, we persist frame-to-frame readings via with_element_state and float our ElevationMeter over dark slate with BoxShadow.",
            source: S6_E03_SOURCE,
        },
        EpisodeSpec {
            id: "s6e04",
            number: "04",
            title: "Native Window Chrome & OS Menus",
            subtitle: "WindowOptions, TitlebarOptions, cx.set_menus, & SystemNotification",
            active_file: "src/chrome.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/motion.rs",
                "src/history.rs",
                "src/meter.rs",
                "src/chrome.rs",
            ],
            lore: "A true observatory belongs to the realm it inhabits—its dark glass seamless against the desktop timber, its commands seated in the native menu bar. Through TitlebarOptions, cx.set_menus, and SystemNotification, WildAtlas speaks the host desktop's own tongue.",
            source: S6_E04_SOURCE,
        },
        EpisodeSpec {
            id: "s6e05",
            number: "05",
            title: "Async Disk Persistence",
            subtitle: "background_spawn, Task<R>, & foreground sync",
            active_file: "src/vault.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/motion.rs",
                "src/history.rs",
                "src/meter.rs",
                "src/chrome.rs",
                "src/vault.rs",
            ],
            lore: "When thunder rolls over the moor, unbound field notes are one gust away from ruin, yet halting the ink-nib to latch the iron chest would freeze the whole camp. Dispatching writes onto background_spawn and holding the Task<R> seals every sighting to disk without dropping a single frame.",
            source: S6_E05_SOURCE,
        },
    ],
};
