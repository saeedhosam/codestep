use crate::curriculum::{EpisodeSpec, SeasonSpec};

const S2_E01_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Context, FocusHandle, IntoElement, MouseButton, deferred, div, prelude::*,
/// @static     rgb,
/// @static };
/// @static
struct OverrideModal {
    focus: FocusHandle,
    open: bool,
}

impl OverrideModal {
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
                        .child("Confirm: vent Airlock-B seal lockout?")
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
struct DeckMenu {
    open: bool,
    deck: &'static str,
}

impl DeckMenu {
    fn render_trigger(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .p_4()
            .rounded_md()
            .on_aux_click(cx.listener(|this, _, _, cx| {
                this.open = true;
                cx.notify();
            }))
            .child(self.deck)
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
                                .child("Deck A · Airlock-B · Reactor"),
                        ),
                ))
            })
    }
}"#;

const S2_E03_SOURCE: &str = r#"/// @static use gpui::{Context, IntoElement, Timer, WeakEntity, div, prelude::*, rgb};
/// @static use std::collections::VecDeque;
/// @static use std::time::Duration;
/// @static
struct AlertToast {
    message: &'static str,
}

struct BridgeAlerts {
    toasts: VecDeque<AlertToast>,
}

impl BridgeAlerts {
    fn push_alert(&mut self, message: &'static str, cx: &mut Context<Self>) {
        self.toasts.push_back(AlertToast { message });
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

    fn render_sensor_tag(&self) -> impl IntoElement {
        div()
            .id("sensor-tag")
            .p_4()
            .tooltip(|_w, cx| cx.new(|_| div().child("O2 Pressure: 101.3 kPa")))
            .hoverable_tooltip(|_w, cx| {
                cx.new(|_| div().bg(rgb(0x11151e)).child("Bulkhead seal nominal"))
            })
            .child("Airlock-B")
    }
}"#;

const S2_E04_SOURCE: &str = r#"/// @static use gpui::{Context, IntoElement, actions, deferred, div, prelude::*, rgb};
/// @static
actions!(helio_os, [TogglePalette]);

struct CommandPalette {
    open: bool,
    query: String,
    commands: Vec<&'static str>,
}

impl CommandPalette {
    fn filtered(&self) -> Vec<&'static str> {
        let q = self.query.to_lowercase();
        self.commands
            .iter()
            .copied()
            .filter(|name| name.to_lowercase().contains(&q))
            .collect()
    }

    fn render_palette(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let matches = self.filtered();
        div()
            .on_action(cx.listener(|this, _: &TogglePalette, _w, cx| {
                this.open = !this.open;
                cx.notify();
            }))
            .when(self.open, |el| {
                el.child(
                    deferred(
                        div()
                            .absolute()
                            .occlude()
                            .p_4()
                            .rounded_md()
                            .bg(rgb(0x11151e))
                            .border_1()
                            .border_color(rgb(0x22d3ee))
                            .children(matches.into_iter().map(|c| div().child(c))),
                    )
                    .with_priority(20),
                )
            })
    }
}"#;

const S2_E05_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Animation, AnimationExt, Context, IntoElement, MouseButton, div, prelude::*,
/// @static     rgb,
/// @static };
/// @static use std::collections::HashSet;
/// @static use std::time::Duration;
/// @static
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum DiagSection {
    Hull,
    Power,
}

struct DiagAccordion {
    open: HashSet<DiagSection>,
}

impl DiagAccordion {
    fn render_section(
        &mut self,
        id: DiagSection,
        title: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let is_open = self.open.contains(&id);
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .p_3()
                    .bg(rgb(0x11151e))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, cx| {
                            if !this.open.remove(&id) {
                                this.open.insert(id);
                            }
                            cx.notify();
                        }),
                    )
                    .child(title),
            )
            .when(is_open, |el| {
                el.child(
                    div()
                        .p_3()
                        .child("Hull integrity 98% · Seal locked manually")
                        .with_animation(
                            "section-reveal",
                            Animation::new(Duration::from_millis(180)),
                            |el, delta| el.opacity(delta),
                        ),
                )
            })
    }
}"#;

const S2_E06_SOURCE: &str = r#"/// @static use gpui::{Context, IntoElement, MouseButton, div, prelude::*, rgb};
/// @static
#[derive(Clone, Copy, PartialEq, Eq)]
enum AirlockStep {
    Equalize,
    VerifyKey,
    Unseal,
}

struct AirlockWizard {
    step: AirlockStep,
    pressure_ok: bool,
    key_code: String,
}

impl AirlockWizard {
    fn can_advance(&self) -> bool {
        match self.step {
            AirlockStep::Equalize => self.pressure_ok,
            AirlockStep::VerifyKey => !self.key_code.is_empty(),
            AirlockStep::Unseal => true,
        }
    }

    fn render_wizard(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let ready = self.can_advance();
        let accent = if ready { 0x34d399 } else { 0x475569 };
        div()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .bg(rgb(0x11151e))
            .child("AIRLOCK-B OVERRIDE WIZARD")
            .child(
                div()
                    .p_3()
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(accent))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            if this.can_advance() {
                                this.step = match this.step {
                                    AirlockStep::Equalize => AirlockStep::VerifyKey,
                                    AirlockStep::VerifyKey => AirlockStep::Unseal,
                                    AirlockStep::Unseal => AirlockStep::Unseal,
                                };
                                cx.notify();
                            }
                        }),
                    )
                    .child("Next Step"),
            )
    }
}"#;

pub const SEASON: SeasonSpec = SeasonSpec {
    number: "02",
    title: "Bulkhead & Overrides · Overlays",
    episodes: &[
        EpisodeSpec {
            id: "s2e01",
            number: "01",
            title: "Airlock Override Modal",
            subtitle: "deferred().with_priority(), .occlude(), & FocusHandle trap",
            active_file: "src/modal.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/theme.rs",
                "src/components.rs",
                "src/actions.rs",
                "src/telemetry.rs",
                "src/bus.rs",
                "src/radar.rs",
                "src/modal.rs",
            ],
            lore: "SERA: \"Forget the beacon for a second—Airlock-B is sealed with a Level-3 lockout. Pop the manual override!\"\n\nVEX: \"Whoa, slow down. One stray click on the wrong button vents Deck B into space. Build an OverrideModal with deferred() and .occlude() so nothing behind it can be triggered by accident.\"",
            source: S2_E01_SOURCE,
        },
        EpisodeSpec {
            id: "s2e02",
            number: "02",
            title: "Deck Context Menu",
            subtitle: "anchored().attach(), on_aux_click, & on_mouse_down_out",
            active_file: "src/menu.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/theme.rs",
                "src/components.rs",
                "src/actions.rs",
                "src/telemetry.rs",
                "src/bus.rs",
                "src/radar.rs",
                "src/modal.rs",
                "src/menu.rs",
            ],
            lore: "VEX: \"Weird. The bulkhead lock wasn't triggered by a hull breach—it was switched from Deck A.\"\n\nSERA: \"Let me check the other decks fast. Give each deck badge a right-click menu with anchored() and on_mouse_down_out so we can jump between compartments cleanly.\"",
            source: S2_E02_SOURCE,
        },
        EpisodeSpec {
            id: "s2e03",
            number: "03",
            title: "Sensor Tooltips & Alert Toasts",
            subtitle: ".tooltip(), .hoverable_tooltip(), & VecDeque<Toast> + Timer",
            active_file: "src/alerts.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/theme.rs",
                "src/components.rs",
                "src/actions.rs",
                "src/telemetry.rs",
                "src/bus.rs",
                "src/radar.rs",
                "src/modal.rs",
                "src/menu.rs",
                "src/alerts.rs",
            ],
            lore: "SERA: \"VEX, stop filling my screen with popups every time a valve sneezes!\"\n\nVEX: \"Fine, fine. We'll tuck pressure readouts into hover .tooltip() cards and stack live bridge alerts in a VecDeque that dismisses itself after three seconds.\"",
            source: S2_E03_SOURCE,
        },
        EpisodeSpec {
            id: "s2e04",
            number: "04",
            title: "Flight Command Palette",
            subtitle: "Cmd+K deferred overlay, fuzzy filter, & keyboard nav",
            active_file: "src/palette.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/theme.rs",
                "src/components.rs",
                "src/actions.rs",
                "src/telemetry.rs",
                "src/bus.rs",
                "src/radar.rs",
                "src/modal.rs",
                "src/menu.rs",
                "src/alerts.rs",
                "src/palette.rs",
            ],
            lore: "[Airlock-B's O2 warning chimes. 14 minutes of reserve air left.]\n\nVEX: \"No time for clicking through sub-menus. Wire up a Cmd+K CommandPalette with deferred() and live filtering so you can fire any bridge command in two keystrokes.\"",
            source: S2_E04_SOURCE,
        },
        EpisodeSpec {
            id: "s2e05",
            number: "05",
            title: "Ship Diagnostics Accordion",
            subtitle: "HashSet<SectionId> & AnimationExt::with_animation",
            active_file: "src/accordion.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/theme.rs",
                "src/components.rs",
                "src/actions.rs",
                "src/telemetry.rs",
                "src/bus.rs",
                "src/radar.rs",
                "src/modal.rs",
                "src/menu.rs",
                "src/alerts.rs",
                "src/palette.rs",
                "src/accordion.rs",
            ],
            lore: "VEX: \"I found the lockout trail—it's buried across Hull and Power diagnostics.\"\n\nSERA: \"Fold them into a clean collapsible accordion with HashSet and with_animation so we can inspect both without burying the console.\"",
            source: S2_E05_SOURCE,
        },
        EpisodeSpec {
            id: "s2e06",
            number: "06",
            title: "Airlock Pressurization Wizard",
            subtitle: "enum Step state machine & per-step validation",
            active_file: "src/wizard.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/theme.rs",
                "src/components.rs",
                "src/actions.rs",
                "src/telemetry.rs",
                "src/bus.rs",
                "src/radar.rs",
                "src/modal.rs",
                "src/menu.rs",
                "src/alerts.rs",
                "src/palette.rs",
                "src/accordion.rs",
                "src/wizard.rs",
            ],
            lore: "SERA: \"Equalize pressure, verify the override key, then unseal—in that exact order, or I'm taking an unplanned spacewalk.\"\n\nVEX: \"Build a strict enum AirlockStep state machine. Once it's green, Airlock-B opens and we can finally ask who locked us out.\"",
            source: S2_E06_SOURCE,
        },
    ],
};
