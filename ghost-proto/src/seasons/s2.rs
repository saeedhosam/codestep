use crate::curriculum::{EpisodeSpec, SeasonSpec};

const S2_E01_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Context, FocusHandle, IntoElement, MouseButton, deferred, div, prelude::*,
/// @static     rgb,
/// @static };
/// @static
struct DeleteModal {
    focus: FocusHandle,
    open: bool,
}

impl DeleteModal {
    fn render_modal(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        deferred(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .track_focus(&self.focus)
                .flex()
                .p_6()
                .bg(rgb(0x0b0e14))
                .child(
                    div()
                        .p_4()
                        .rounded_md()
                        .border_1()
                        .border_color(rgb(0xf43f5e))
                        .child("Confirm: erase this sighting from the atlas?")
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                this.open = false;
                                cx.notify();
                            }),
                        ),
                ),
        )
        .with_priority(10)
    }
}"#;

const S2_E02_SOURCE: &str = r#"/// @static use gpui::{Context, Corner, IntoElement, anchored, deferred, div, prelude::*, rgb};
/// @static
struct BiomeMenu {
    open: bool,
    biome: &'static str,
}

impl BiomeMenu {
    fn render_trigger(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .p_4()
            .rounded_md()
            .on_aux_click(cx.listener(|this, _, _, cx| {
                this.open = true;
                cx.notify();
            }))
            .child(self.biome)
            .when(self.open, |el| {
                el.child(deferred(
                    anchored()
                        .anchor(Corner::TopLeft)
                        .attach(Corner::BottomLeft)
                        .child(
                        div()
                            .p_4()
                            .rounded_md()
                            .bg(rgb(0x11151e))
                            .border_1()
                            .border_color(rgb(0x1e2430))
                            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                                this.open = false;
                                cx.notify();
                            }))
                            .child("Alpine · Abyssal · Cloud Forest"),
                    ),
                ))
            })
    }
}"#;

const S2_E03_SOURCE: &str = r#"/// @static use gpui::{Context, IntoElement, Timer, WeakEntity, div, prelude::*, rgb};
/// @static use std::collections::VecDeque;
/// @static use std::time::Duration;
/// @static
struct Toast {
    message: &'static str,
}

struct FieldNotifs {
    toasts: VecDeque<Toast>,
}

impl FieldNotifs {
    fn push_toast(&mut self, message: &'static str, cx: &mut Context<Self>) {
        self.toasts.push_back(Toast { message });
        cx.notify();
        cx.spawn(|weak: WeakEntity<Self>, mut cx| async move {
            Timer::after(Duration::from_secs(3)).await;
            let _ = weak.update(&mut cx, |this, cx| {
                this.toasts.pop_front();
                cx.notify();
            });
        })
        .detach();
    }

    fn render_latin_tag(&self) -> impl IntoElement {
        div()
            .id("latin-tag")
            .p_4()
            .tooltip(|_w, cx| cx.new(|_| div().child("Panthera uncia")))
            .hoverable_tooltip(|_w, cx| {
                cx.new(|_| div().bg(rgb(0x11151e)).child("High-altitude feline"))
            })
            .child("Snow Leopard")
    }
}"#;

const S2_E04_SOURCE: &str = r#"/// @static use gpui::{Context, IntoElement, actions, deferred, div, prelude::*, rgb};
/// @static
actions!(palette, [TogglePalette, PaletteNext]);

struct QuickJump {
    open: bool,
    query: String,
    selected: usize,
    entries: Vec<&'static str>,
}

impl QuickJump {
    fn render_palette(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let needle = self.query.to_lowercase();
        let hits: Vec<_> = self
            .entries
            .iter()
            .copied()
            .filter(|name| name.to_lowercase().contains(&needle))
            .collect();
        deferred(
            div()
                .p_4()
                .rounded_md()
                .bg(rgb(0x11151e))
                .on_action(cx.listener(|this, _: &TogglePalette, _, cx| {
                    this.open = !this.open;
                    cx.notify();
                }))
                .on_action(cx.listener(move |this, _: &PaletteNext, _, cx| {
                    this.selected = (this.selected + 1) % hits.len().max(1);
                    cx.notify();
                }))
                .child(format!("Cmd+K · {} matches", hits.len())),
        )
    }
}"#;

const S2_E05_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Animation, AnimationExt, Context, IntoElement, MouseButton, div, prelude::*,
/// @static     px, rgb,
/// @static };
/// @static use std::collections::HashSet;
/// @static use std::time::Duration;
/// @static
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum SectionId {
    Mammalia,
    Amphibia,
}

struct FacetAccordion {
    expanded: HashSet<SectionId>,
}

impl FacetAccordion {
    fn render_section(
        &mut self,
        id: SectionId,
        title: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let open = self.expanded.contains(&id);
        div()
            .flex()
            .flex_col()
            .p_4()
            .rounded_md()
            .bg(rgb(0x11151e))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    if !this.expanded.remove(&id) {
                        this.expanded.insert(id);
                    }
                    cx.notify();
                }),
            )
            .child(title)
            .when(open, |el| {
                el.child(div().child("6 cataloged species").with_animation(
                    "facet-unfold",
                    Animation::new(Duration::from_millis(220)),
                    |node, delta| node.h(px(24.0 * delta)),
                ))
            })
    }
}"#;

const S2_E06_SOURCE: &str = r#"/// @static use gpui::{Context, IntoElement, MouseButton, div, prelude::*, rgb};
/// @static
#[derive(Clone, Copy, PartialEq)]
enum Step {
    Region,
    Gear,
    Confirm,
}

struct ExpeditionWizard {
    step: Step,
    region: String,
    pack_ready: bool,
}

impl ExpeditionWizard {
    fn can_advance(&self) -> bool {
        match self.step {
            Step::Region => !self.region.trim().is_empty(),
            Step::Gear => self.pack_ready,
            Step::Confirm => true,
        }
    }

    fn render_next(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let ready = self.can_advance();
        let accent = if ready { 0x34d399 } else { 0x1e2430 };
        div()
            .p_4()
            .rounded_md()
            .border_1()
            .border_color(rgb(accent))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.can_advance() {
                        this.step = match this.step {
                            Step::Region => Step::Gear,
                            Step::Gear => Step::Confirm,
                            Step::Confirm => Step::Confirm,
                        };
                        cx.notify();
                    }
                }),
            )
            .child("Continue Expedition")
    }
}"#;

pub const SEASON: SeasonSpec = SeasonSpec {
    number: "02",
    title: "Overlays, Layering & Navigation",
    episodes: &[
        EpisodeSpec {
            id: "s2e01",
            number: "01",
            title: "Delete Sighting Modal",
            subtitle: "deferred().with_priority(), .occlude(), & FocusHandle trap",
            active_file: "src/modal.rs",
            project_files: &["Cargo.toml", "src/main.rs", "src/modal.rs"],
            lore: "A hasty blot of ink can erase a century-rare Clouded Leopard sighting from the archive forever. Before any entry is struck from the roll, we raise a crimson ward via deferred().with_priority(), sealing the ledger beneath .occlude() and holding focus inside a steadfast FocusHandle trap.",
            source: S2_E01_SOURCE,
        },
        EpisodeSpec {
            id: "s2e02",
            number: "02",
            title: "Biome Dropdown & Context Menu",
            subtitle: "anchored().attach(), on_aux_click, & on_mouse_down_out",
            active_file: "src/menu.rs",
            project_files: &["Cargo.toml", "src/main.rs", "src/modal.rs", "src/menu.rs"],
            lore: "Across mist-drenched canopies and volcanic vents, a naturalist's satchel must open right beneath the hand without cluttering the map. By pairing on_aux_click with anchored() and dismissing on_mouse_down_out, our biome parchment unfurls beside the cursor and vanishes the instant attention wanders.",
            source: S2_E02_SOURCE,
        },
        EpisodeSpec {
            id: "s2e03",
            number: "03",
            title: "Latin Tooltips & Toast Stack",
            subtitle: ".tooltip(), .hoverable_tooltip(), & VecDeque<Toast> + Timer",
            active_file: "src/toasts.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/modal.rs",
                "src/menu.rs",
                "src/toasts.rs",
            ],
            lore: "Every highland creature carries two names: the rough tongue of trail guides and the silver Latin of the royal taxonomists. We hang quiet .tooltip() and .hoverable_tooltip() whispers over each crest, while a VecDeque<Toast> chimney clears field dispatches on a gentle Timer.",
            source: S2_E03_SOURCE,
        },
        EpisodeSpec {
            id: "s2e04",
            number: "04",
            title: "Quick-Jump Atlas Palette",
            subtitle: "Cmd+K deferred overlay, fuzzy filter, & keyboard nav",
            active_file: "src/palette.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/modal.rs",
                "src/menu.rs",
                "src/toasts.rs",
                "src/palette.rs",
            ],
            lore: "When a Glasswing Butterfly alights on a lantern post for three heartbeats, there is no time to leaf through seven leather volumes. Summoned by Cmd+K in a deferred() veil, our Quick-Jump Palette narrows hundreds of entries by a few whispered letters and steps cleanly down the matches by keystroke.",
            source: S2_E04_SOURCE,
        },
        EpisodeSpec {
            id: "s2e05",
            number: "05",
            title: "Taxonomic Facet Accordion",
            subtitle: "HashSet<SectionId> & AnimationExt::with_animation",
            active_file: "src/accordion.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/modal.rs",
                "src/menu.rs",
                "src/toasts.rs",
                "src/palette.rs",
                "src/accordion.rs",
            ],
            lore: "From scaled salamanders of sunken caves to horned owls of the timberline, the branches of life fold neatly only when each drawer opens at our bidding. Backed by a HashSet<SectionId> and softened by with_animation(), every taxonomic folio unfurls like pressed linen.",
            source: S2_E05_SOURCE,
        },
        EpisodeSpec {
            id: "s2e06",
            number: "06",
            title: "New Expedition Wizard",
            subtitle: "enum Step state machine & per-step validation",
            active_file: "src/wizard.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/modal.rs",
                "src/menu.rs",
                "src/toasts.rs",
                "src/palette.rs",
                "src/accordion.rs",
                "src/wizard.rs",
            ],
            lore: "No seasoned chronicler marches into the Frostfang Ridge without charting the basin, checking the lantern oil, and sealing the dispatch. We encode the journey as an enum Step state machine whose per-step guard refuses passage until the gear and bearings are sound.",
            source: S2_E06_SOURCE,
        },
    ],
};
