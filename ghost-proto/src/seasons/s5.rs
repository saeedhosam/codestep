use crate::curriculum::{EpisodeSpec, SeasonSpec};

const S5_E01_SOURCE: &str = r#"/// @static use gpui::{
/// @static     ImageCache, IntoElement, ObjectFit, SharedString, div, img, prelude::*, px,
/// @static     rgb, svg,
/// @static };
/// @static
struct SpecimenPlate {
    crest_icon: SharedString,
    plate_photo: SharedString,
    caption: &'static str,
}

fn render_specimen_plate(plate: &SpecimenPlate, cache: ImageCache) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .p_4()
        .rounded_md()
        .bg(rgb(0x11151e))
        .child(
            svg()
                .path(plate.crest_icon.clone())
                .size(px(24.0))
                .text_color(rgb(0x22d3ee)),
        )
        .child(
            img(plate.plate_photo.clone())
                .with_image_cache(cache)
                .h(px(160.0))
                .w_full()
                .object_fit(ObjectFit::Cover)
                .rounded_md(),
        )
        .child(plate.caption)
}"#;

const S5_E02_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Context, IntoElement, MouseMoveEvent, Pixels, Point, Render, ScrollEvent,
/// @static     Window, div, point, prelude::*, px, rgb,
/// @static };
/// @static
struct SpecimenLoupe {
    zoom: f32,
    pan: Point<Pixels>,
    dragging: bool,
    last_pos: Option<Point<Pixels>>,
}

impl Render for SpecimenLoupe {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("specimen-loupe")
            .overflow_hidden()
            .size_full()
            .bg(rgb(0x0b0e14))
            .on_scroll(cx.listener(|this, ev: &ScrollEvent, _w, cx| {
                let delta = ev.delta.pixel_delta(px(20.0)).y.0 * 0.005;
                this.zoom = (this.zoom + delta).clamp(0.5, 6.0);
                cx.notify();
            }))
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _w, cx| {
                if this.dragging {
                    if let Some(prev) = this.last_pos {
                        this.pan = point(
                            this.pan.x + (ev.position.x - prev.x),
                            this.pan.y + (ev.position.y - prev.y),
                        );
                    }
                    this.last_pos = Some(ev.position);
                    cx.notify();
                }
            }))
            .child(format!("Zoom: {:.1}x", self.zoom))
    }
}"#;

const S5_E03_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Bounds, Context, IntoElement, PaintQuad, Pixels, Render, Window, canvas, div,
/// @static     fill, point, prelude::*, px, rgba, size,
/// @static };
/// @static
struct PlateCropper {
    crop: Bounds<Pixels>,
}

impl PlateCropper {
    fn render_mask(&self) -> impl IntoElement {
        let crop = self.crop;
        canvas(
            move |_, _, _| crop,
            move |bounds, crop, window, _| {
                let veil = rgba(0x070a10b8);
                let top = Bounds::new(
                    bounds.origin,
                    size(bounds.size.width, crop.origin.y - bounds.origin.y),
                );
                let bottom = Bounds::new(
                    point(bounds.origin.x, crop.bottom()),
                    size(bounds.size.width, bounds.bottom() - crop.bottom()),
                );
                window.paint_quad(PaintQuad::from(fill(top, veil)));
                window.paint_quad(PaintQuad::from(fill(bottom, veil)));
            },
        )
        .size_full()
    }
}

impl Render for PlateCropper {
    fn render(&mut self, _w: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .relative()
            .size_full()
            .child(self.render_mask())
            .child(
                div()
                    .absolute()
                    .left(self.crop.origin.x - px(5.0))
                    .top(self.crop.origin.y - px(5.0))
                    .size(px(10.0))
                    .bg(rgba(0x34d399ff)),
            )
    }
}"#;

const S5_E04_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Context, ExternalPaths, IntoElement, PathPromptOptions, Render, Window, div,
/// @static     prelude::*, relative, rgb,
/// @static };
/// @static use std::path::PathBuf;
/// @static
struct SpecimenDropzone {
    imported: Vec<PathBuf>,
    progress: f32,
}

impl SpecimenDropzone {
    fn ingest_paths(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        cx.spawn(|this, mut cx| async move {
            let loaded = cx
                .background_spawn(async move { paths })
                .await;
            let _ = this.update(&mut cx, |view, cx| {
                view.imported.extend(loaded);
                view.progress = 1.0;
                cx.notify();
            });
        })
        .detach();
    }

    fn browse_plates(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Select Field Plates".into()),
        });
        cx.spawn(|this, mut cx| async move {
            if let Ok(Ok(Some(paths))) = rx.await {
                let _ = this.update(&mut cx, |view, cx| view.ingest_paths(paths, cx));
            }
        })
        .detach();
    }
}

impl Render for SpecimenDropzone {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pct = self.progress.clamp(0.0, 1.0);
        div()
            .id("specimen-dropzone")
            .p_6()
            .rounded_md()
            .border_1()
            .border_color(rgb(0x1e2430))
            .drag_over::<ExternalPaths>(|style, _, _, _| style.border_color(rgb(0x34d399)))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _w, cx| {
                this.ingest_paths(paths.paths().to_vec(), cx);
            }))
            .child(div().h_2().w(relative(pct)).bg(rgb(0x22d3ee)))
            .child(format!("{} plates cataloged", self.imported.len()))
    }
}"#;

const S5_E05_SOURCE: &str = r#"/// @static use gpui::{Context, Entity, IntoElement, Render, Window, div, prelude::*, rgb};
/// @static
#[derive(Clone)]
struct DraggedSighting {
    from_col: usize,
    card_idx: usize,
    species: &'static str,
}

struct Column {
    title: &'static str,
    cards: Vec<&'static str>,
}

struct TriageBoard {
    columns: Vec<Entity<Column>>,
}

impl Render for TriageBoard {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .gap_4()
            .p_4()
            .children(self.columns.iter().enumerate().map(|(col_idx, col)| {
                let col_entity = col.clone();
                let title = col.read(cx).title;
                let cards = col.read(cx).cards.clone();
                div()
                    .id(("triage-col", col_idx))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .rounded_md()
                    .bg(rgb(0x11151e))
                    .drag_over::<DraggedSighting>(|s, _, _, _| s.bg(rgb(0x182130)))
                    .on_drop(cx.listener(move |this, drag: &DraggedSighting, _w, cx| {
                        this.columns[drag.from_col].update(cx, |src, _| {
                            src.cards.remove(drag.card_idx);
                        });
                        col_entity.update(cx, |dst, _| dst.cards.push(drag.species));
                        cx.notify();
                    }))
                    .child(title)
                    .children(cards.into_iter().enumerate().map(move |(card_idx, species)| {
                        let payload = DraggedSighting {
                            from_col: col_idx,
                            card_idx,
                            species,
                        };
                        div()
                            .id(("card", col_idx * 100 + card_idx))
                            .p_2()
                            .rounded_sm()
                            .bg(rgb(0x1a2030))
                            .on_drag(payload, |d, _, _, cx| {
                                cx.new(|_| div().p_2().bg(rgb(0x22d3ee)).child(d.species))
                            })
                            .child(species)
                    }))
            }))
    }
}"#;

const S5_E06_SOURCE: &str = r#"/// @static use gpui::{
/// @static     App, Context, CursorStyle, IntoElement, Render, Window, WindowBounds,
/// @static     WindowOptions, bounds, div, point, prelude::*, px, rgb, size,
/// @static };
/// @static
enum PaneNode {
    Tabs {
        titles: Vec<&'static str>,
        active: usize,
    },
    Split {
        ratio: f32,
        left: Box<PaneNode>,
        right: Box<PaneNode>,
    },
}

struct AtlasWorkbench {
    root: PaneNode,
}

impl AtlasWorkbench {
    fn pop_out_tab(title: &'static str, cx: &mut App) {
        let opts = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds(
                point(px(140.0), px(120.0)),
                size(px(420.0), px(300.0)),
            ))),
            ..Default::default()
        };
        let _ = cx.open_window(opts, |_, cx| {
            cx.new(|_| AtlasWorkbench {
                root: PaneNode::Tabs {
                    titles: vec![title],
                    active: 0,
                },
            })
        });
    }

    fn render_node(node: &PaneNode) -> gpui::Div {
        match node {
            PaneNode::Tabs { titles, active } => div()
                .flex_1()
                .p_3()
                .bg(rgb(0x11151e))
                .child(titles[*active]),
            PaneNode::Split { left, right, .. } => div()
                .flex()
                .size_full()
                .child(Self::render_node(left))
                .child(
                    div()
                        .w(px(4.0))
                        .bg(rgb(0x1e2430))
                        .cursor(CursorStyle::ResizeColumn),
                )
                .child(Self::render_node(right)),
        }
    }
}

impl Render for AtlasWorkbench {
    fn render(&mut self, _w: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        Self::render_node(&self.root)
    }
}"#;

pub const SEASON: SeasonSpec = SeasonSpec {
    number: "05",
    title: "Canvas, Media, Drag-and-Drop & Spatial UI",
    episodes: &[
        EpisodeSpec {
            id: "s5e01",
            number: "01",
            title: "Specimen Media & Vector Icons",
            subtitle: "svg(), img(), ObjectFit, & ImageCache",
            active_file: "src/media.rs",
            project_files: &["Cargo.toml", "src/main.rs", "src/media.rs"],
            lore: "Ink and parchment scarce capture the iridescent wing-scales of a Morpho moth or the silver crest of a mountain owl. Our expedition opens the lantern-plate vault, pairing crisp svg() guild sigils with cached img() plates framed neatly by ObjectFit.",
            source: S5_E01_SOURCE,
        },
        EpisodeSpec {
            id: "s5e02",
            number: "02",
            title: "Specimen Loupe (Zoom & Pan)",
            subtitle: "on_scroll ScrollEvent, on_mouse_move pan, & overflow_hidden",
            active_file: "src/loupe.rs",
            project_files: &["Cargo.toml", "src/main.rs", "src/media.rs", "src/loupe.rs"],
            lore: "Beneath the translucent carapace of a glass-shrimp lie tiny branching gills invisible to the naked eye. We fit a brass naturalist's loupe over the viewport—clipping stray edges with overflow_hidden while scroll wheels magnify and steady drags glide across the plate.",
            source: S5_E02_SOURCE,
        },
        EpisodeSpec {
            id: "s5e03",
            number: "03",
            title: "Plate Markings Cropper",
            subtitle: "canvas() dimmed PaintQuad masks & corner drag handles",
            active_file: "src/cropper.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/media.rs",
                "src/loupe.rs",
                "src/cropper.rs",
            ],
            lore: "A hasty field exposure often catches half a briar hedge alongside the rare horned owl perched within it. Using canvas() to cast smoky PaintQuad veils around the margins and luminous corner handles to draw the frame tight, our archive isolates the true specimen.",
            source: S5_E03_SOURCE,
        },
        EpisodeSpec {
            id: "s5e04",
            number: "04",
            title: "Field Specimen Dropzone",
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
            lore: "Scouts return from the misty fjords with satchels brimming with wet glass plates and pressed frond rubbings. We open a glowing Field Dropzone that welcomes ExternalPaths straight from the realm's file chest, decodes them on background_spawn, and fills a progress bar by relative(pct).",
            source: S5_E04_SOURCE,
        },
        EpisodeSpec {
            id: "s5e05",
            number: "05",
            title: "Verification Triage Kanban",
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
            lore: "Every rumored sighting—be it a silver fox in the heather or a lantern-fish in the trench—must pass from Unverified through Field Review to Confirmed before entering the grand tome. We lay out horizontal Entity<Column> trays so cards lift cleanly with on_drag and settle onto new lanes with on_drop.",
            source: S5_E05_SOURCE,
        },
        EpisodeSpec {
            id: "s5e06",
            number: "06",
            title: "Atlas Workbench (Splits, Tabs & Pop-outs)",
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
            lore: "A seasoned cartographer rarely studies one map in isolation; alpine migration routes belong side by side with coastal tide tables and a detached specimen plate. Our expedition constructs a recursive PaneNode workbench complete with ResizeColumn sashes, tabbed folios, and open_window pop-outs.",
            source: S5_E06_SOURCE,
        },
    ],
};
