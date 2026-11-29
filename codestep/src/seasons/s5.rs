use crate::curriculum::{EpisodeSpec, SeasonSpec};

const S5_E01_SOURCE: &str = r#"/// @static use gpui::{
/// @static     ImageCache, IntoElement, ObjectFit, SharedString, div, img, prelude::*,
/// @static     px, rgb, svg,
/// @static };
/// @static
struct HullFrame {
    label: SharedString,
    image_path: &'static str,
    badge_svg: &'static str,
}

fn render_hull_frame(frame: &HullFrame, cache: ImageCache) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .p_4()
        .rounded_md()
        .bg(rgb(0x11151e))
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(svg().path(frame.badge_svg).size(px(16.)))
                .child(frame.label.clone()),
        )
        .child(
            img(frame.image_path)
                .w(px(280.))
                .h(px(180.))
                .object_fit(ObjectFit::Cover)
                .with_image_cache(cache)
                .rounded_md(),
        )
}"#;

const S5_E02_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Context, IntoElement, MouseMoveEvent, Pixels, Point, Render, ScrollEvent,
/// @static     Window, div, img, prelude::*, px, rgb,
/// @static };
/// @static
struct OpticalLoupe {
    zoom: f32,
    pan: Point<Pixels>,
    dragging: bool,
}

impl Render for OpticalLoupe {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let size_px = 320.0 * self.zoom;
        div()
            .size(px(320.))
            .overflow_hidden()
            .rounded_md()
            .bg(rgb(0x0b0e14))
            .on_scroll(cx.listener(|this, ev: &ScrollEvent, _w, cx| {
                let dy = f32::from(ev.delta.pixel_delta(px(24.)).y);
                this.zoom = (this.zoom + dy * 0.004).clamp(1.0, 5.0);
                cx.notify();
            }))
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _w, cx| {
                if this.dragging {
                    this.pan = ev.position;
                    cx.notify();
                }
            }))
            .child(
                img("assets/beacon_pod.png")
                    .w(px(size_px))
                    .h(px(size_px))
                    .ml(self.pan.x)
                    .mt(self.pan.y),
            )
    }
}"#;

const S5_E03_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Bounds, Context, IntoElement, PaintQuad, Pixels, Render, Window, canvas,
/// @static     div, fill, point, prelude::*, px, rgba, size,
/// @static };
/// @static
struct PlateCropper {
    crop: Bounds<Pixels>,
}

impl PlateCropper {
    fn mask_quads(&self, outer: Bounds<Pixels>) -> [PaintQuad; 4] {
        let shade = rgba(0x00000099);
        let top = fill(
            Bounds::new(outer.origin, size(outer.size.width, self.crop.top() - outer.top())),
            shade,
        );
        let bottom = fill(
            Bounds::new(
                point(outer.left(), self.crop.bottom()),
                size(outer.size.width, outer.bottom() - self.crop.bottom()),
            ),
            shade,
        );
        let left = fill(
            Bounds::new(
                point(outer.left(), self.crop.top()),
                size(self.crop.left() - outer.left(), self.crop.size.height),
            ),
            shade,
        );
        let right = fill(
            Bounds::new(
                point(self.crop.right(), self.crop.top()),
                size(outer.right() - self.crop.right(), self.crop.size.height),
            ),
            shade,
        );
        [top, bottom, left, right]
    }
}

impl Render for PlateCropper {
    fn render(&mut self, _w: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let crop = self.crop;
        let quads = self.mask_quads(Bounds::new(point(px(0.), px(0.)), size(px(360.), px(240.))));
        div().relative().w(px(360.)).h(px(240.)).child(canvas(
            move |_, _, _| (crop, quads),
            move |_, (_, quads), window, _| {
                for quad in quads {
                    window.paint_quad(quad);
                }
            },
        ))
    }
}"#;

const S5_E04_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Context, ExternalPaths, IntoElement, PathPromptOptions, Render, Window,
/// @static     div, prelude::*, rgb,
/// @static };
/// @static use std::path::PathBuf;
/// @static
struct FlightDropzone {
    loaded_files: Vec<PathBuf>,
}

impl FlightDropzone {
    fn ingest_paths(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        self.loaded_files.extend(paths);
        cx.notify();
    }

    fn browse_files(&mut self, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Select black-box telemetry dumps".into()),
        });
        cx.spawn(|this, mut cx| async move {
            if let Ok(Ok(Some(paths))) = receiver.await {
                let _ = this.update(&mut cx, |view, cx| view.ingest_paths(paths, cx));
            }
        })
        .detach();
    }
}

impl Render for FlightDropzone {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .p_6()
            .rounded_md()
            .border_1()
            .border_color(rgb(0x1e2430))
            .bg(rgb(0x11151e))
            .drag_over::<ExternalPaths>(|style, _, _, _| style.border_color(rgb(0x34d399)))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _w, cx| {
                this.ingest_paths(paths.paths().to_vec(), cx);
            }))
            .child(format!("Loaded telemetry dumps: {}", self.loaded_files.len()))
    }
}"#;

const S5_E05_SOURCE: &str = r#"/// @static use gpui::{Context, Entity, IntoElement, Render, Window, div, prelude::*, rgb};
/// @static
#[derive(Clone)]
struct DraggedTask {
    from_col: usize,
    task: &'static str,
}

struct RepairColumn {
    title: &'static str,
    items: Vec<&'static str>,
}

struct RepairBoard {
    columns: Vec<Entity<RepairColumn>>,
}

impl Render for RepairBoard {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().flex().gap_4().children(self.columns.iter().enumerate().map(|(col_idx, col)| {
            let col_entity = col.clone();
            let title = col.read(cx).title;
            let cards = col.read(cx).items.clone();
            div()
                .flex_1()
                .p_3()
                .rounded_md()
                .bg(rgb(0x11151e))
                .border_1()
                .border_color(rgb(0x1e2430))
                .drag_over::<DraggedTask>(|style, _, _, _| style.border_color(rgb(0x22d3ee)))
                .on_drop(cx.listener(move |this, drag: &DraggedTask, _w, cx| {
                    this.columns[drag.from_col].update(cx, |c, _| {
                        c.items.retain(|&s| s != drag.task);
                    });
                    col_entity.update(cx, |c, _| c.items.push(drag.task));
                    cx.notify();
                }))
                .child(title)
                .children(cards.into_iter().enumerate().map(move |(card_idx, task)| {
                    div()
                        .id(("task", col_idx * 100 + card_idx))
                        .p_2()
                        .mt_2()
                        .rounded_sm()
                        .bg(rgb(0x1e2430))
                        .on_drag(
                            DraggedTask {
                                from_col: col_idx,
                                task,
                            },
                            |d, _, _, cx| {
                                cx.new(|_| div().p_2().bg(rgb(0x22d3ee)).child(d.task))
                            },
                        )
                        .child(task)
                }))
        }))
    }
}"#;

const S5_E06_SOURCE: &str = r#"/// @static use gpui::{
/// @static     App, Context, CursorStyle, IntoElement, Render, Window, WindowBounds,
/// @static     WindowOptions, div, prelude::*, px, rgb, size,
/// @static };
/// @static
enum PaneNode {
    Leaf {
        tabs: Vec<&'static str>,
        active: usize,
    },
    Split {
        ratio: f32,
        left: Box<PaneNode>,
        right: Box<PaneNode>,
    },
}

struct BridgeWorkbench {
    root: PaneNode,
}

impl BridgeWorkbench {
    fn pop_out_panel(title: &'static str, cx: &mut App) {
        let bounds = WindowBounds::Windowed(gpui::Bounds::centered(
            None,
            size(px(480.), px(360.)),
            cx,
        ));
        let _ = cx.open_window(
            WindowOptions {
                window_bounds: Some(bounds),
                ..Default::default()
            },
            |_, cx| cx.new(|_| div().p_4().child(title)),
        );
    }

    fn render_node(node: &PaneNode) -> gpui::AnyElement {
        match node {
            PaneNode::Leaf { tabs, active } => div()
                .flex_1()
                .p_3()
                .bg(rgb(0x11151e))
                .child(tabs.get(*active).copied().unwrap_or("Empty"))
                .into_any_element(),
            PaneNode::Split { left, right, .. } => div()
                .flex()
                .size_full()
                .child(Self::render_node(left))
                .child(
                    div()
                        .w(px(4.))
                        .bg(rgb(0x1e2430))
                        .cursor(CursorStyle::ResizeLeftRight),
                )
                .child(Self::render_node(right))
                .into_any_element(),
        }
    }
}

impl Render for BridgeWorkbench {
    fn render(&mut self, _w: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        Self::render_node(&self.root)
    }
}"#;

pub const SEASON: SeasonSpec = SeasonSpec {
    number: "05",
    title: "Hull Cameras & Drone Bay · Media",
    episodes: &[
        EpisodeSpec {
            id: "s5e01",
            number: "01",
            title: "Hull Camera Media & Icons",
            subtitle: "svg(), img(), ObjectFit, & ImageCache",
            active_file: "src/media.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/incident_editor.rs",
                "src/media.rs",
            ],
            lore: "SERA: \"I just launched Recon Drone 02 toward the beacon. Its camera feed is live—put it on the main screen!\"\n\nVEX: \"Load the snapshots with img(), ObjectFit::Cover, ImageCache, and crisp svg() camera badges so we don't drop frames while the drone closes in.\"",
            source: S5_E01_SOURCE,
        },
        EpisodeSpec {
            id: "s5e02",
            number: "02",
            title: "Optical Zoom & Pan Loupe",
            subtitle: "on_scroll ScrollEvent, on_mouse_move pan, & overflow_hidden",
            active_file: "src/loupe.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/media.rs",
                "src/loupe.rs",
            ],
            lore: "[The drone's camera spots a scorched metal pod tumbling near the beacon.]\n\nSERA: \"Wait—there's lettering painted on the hull! Zoom in!\"\n\nVEX: \"Wire on_scroll to zoom and on_mouse_move to pan inside an overflow_hidden viewport... oh. Engineer? That pod has YOUR name stenciled on the door.\"",
            source: S5_E02_SOURCE,
        },
        EpisodeSpec {
            id: "s5e03",
            number: "03",
            title: "Hull-Plate Markings Cropper",
            subtitle: "canvas() dimmed PaintQuad masks & corner drag handles",
            active_file: "src/cropper.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/media.rs",
                "src/loupe.rs",
                "src/cropper.rs",
            ],
            lore: "SERA: \"Crop out the star glare around the serial plate so VEX can run optical recognition on the pod's launch code.\"\n\nVEX: \"Paint four dimmed PaintQuad masks on a GPU canvas() around the crop box—let's see when this pod actually launched.\"",
            source: S5_E03_SOURCE,
        },
        EpisodeSpec {
            id: "s5e04",
            number: "04",
            title: "Telemetry File Dropzone",
            subtitle: "ExternalPaths, drag_over, prompt_for_paths, & background_spawn",
            active_file: "src/dropzone.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/media.rs",
                "src/loupe.rs",
                "src/cropper.rs",
                "src/dropzone.rs",
            ],
            lore: "VEX: \"Drone 02 just beamed back raw flight-recorder dumps from the pod.\"\n\nSERA: \"Let me drag those files straight onto the console with ExternalPaths or pick them with prompt_for_paths—no typing file paths while we're drifting toward a star!\"",
            source: S5_E04_SOURCE,
        },
        EpisodeSpec {
            id: "s5e05",
            number: "05",
            title: "Repair Triage Kanban",
            subtitle: "on_drag, drag_over, & on_drop across horizontal Entity<Column>s",
            active_file: "src/triage.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/media.rs",
                "src/loupe.rs",
                "src/cropper.rs",
                "src/dropzone.rs",
                "src/triage.rs",
            ],
            lore: "SERA: \"The pod's flight log is clear: our warp core overloaded in 11 days because three thruster valves jammed. We have to fix them NOW.\"\n\nVEX: \"Build a 3-column RepairBoard with on_drag, drag_over, and on_drop so we can track every repair from Broken to Verified.\"",
            source: S5_E05_SOURCE,
        },
        EpisodeSpec {
            id: "s5e06",
            number: "06",
            title: "Bridge Workbench Splits & Pop-outs",
            subtitle: "Recursive PaneNode split tree, ResizeColumn, tabs, & open_window",
            active_file: "src/workbench.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/media.rs",
                "src/loupe.rs",
                "src/cropper.rs",
                "src/dropzone.rs",
                "src/triage.rs",
                "src/workbench.rs",
            ],
            lore: "SERA: \"I need radar on the left, repairs on the right, and the reactor monitor popped out on the overhead display!\"\n\nVEX: \"Model the bridge layout as a recursive PaneNode split tree with resize handles and open_window() pop-outs.\"",
            source: S5_E06_SOURCE,
        },
    ],
};
