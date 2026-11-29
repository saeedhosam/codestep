use crate::curriculum::{EpisodeSpec, SeasonSpec};

const S4_E01_SOURCE: &str = r#"/// @static use gpui::{
/// @static     ClipboardItem, Context, EntityInputHandler, ShapedLine, UTF16Selection,
/// @static     Window,
/// @static };
/// @static use std::ops::Range;
/// @static
struct SignalInput {
    text: String,
    cursor: usize,
    shaped: Option<ShapedLine>,
}

impl SignalInput {
    fn copy_to_clipboard(&self, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(self.text.clone()));
    }
}

impl EntityInputHandler for SignalInput {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        _actual: &mut Option<Range<usize>>,
        _w: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        self.text.get(range).map(str::to_string)
    }

    fn selected_text_range(
        &mut self,
        _ignore: bool,
        _w: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.cursor..self.cursor,
            reversed: false,
        })
    }

    fn replace_text_in_range(
        &mut self,
        _range: Option<Range<usize>>,
        text: &str,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.text.insert_str(self.cursor, text);
        self.cursor += text.len();
        self.shaped = None;
        cx.notify();
    }
}"#;

const S4_E02_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Context, IntoElement, KeyDownEvent, Render, Window, anchored, deferred,
/// @static     div, prelude::*, px, rgb, uniform_list,
/// @static };
/// @static
struct FrequencySearch {
    query: String,
    matches: Vec<&'static str>,
    active: usize,
}

impl FrequencySearch {
    fn on_key(&mut self, ev: &KeyDownEvent, _w: &mut Window, cx: &mut Context<Self>) {
        match ev.keystroke.key.as_str() {
            "down" if !self.matches.is_empty() => {
                self.active = (self.active + 1) % self.matches.len();
            }
            "up" if !self.matches.is_empty() => {
                self.active = self
                    .active
                    .checked_sub(1)
                    .unwrap_or(self.matches.len() - 1);
            }
            "tab" | "enter" => {
                if let Some(&picked) = self.matches.get(self.active) {
                    self.query = picked.to_string();
                }
            }
            _ => return,
        }
        cx.notify();
    }
}

impl Render for FrequencySearch {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let count = self.matches.len();
        div()
            .relative()
            .on_key_down(cx.listener(Self::on_key))
            .child(div().p_3().rounded_md().bg(rgb(0x11151e)).child(self.query.clone()))
            .when(count > 0, |el| {
                el.child(deferred(
                    anchored().child(
                        div().w(px(260.)).h(px(140.)).bg(rgb(0x11151e)).child(
                            uniform_list(
                                "freq-matches",
                                count,
                                cx.processor(|this, range, _w, _cx| {
                                    range
                                        .map(|idx| {
                                            let bg = if idx == this.active { 0x1e293b } else { 0x11151e };
                                            div().px_3().py_2().bg(rgb(bg)).child(this.matches[idx])
                                        })
                                        .collect()
                                }),
                            )
                            .size_full(),
                        ),
                    ),
                ))
            })
    }
}"#;

const S4_E03_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Context, IntoElement, KeyDownEvent, MouseButton, Render, Window, div,
/// @static     prelude::*, rgb,
/// @static };
/// @static
struct AnomalyCard {
    title: String,
    is_editing: bool,
    tags: Vec<&'static str>,
}

impl AnomalyCard {
    fn remove_tag(&mut self, idx: usize, cx: &mut Context<Self>) {
        if idx < self.tags.len() {
            self.tags.remove(idx);
            cx.notify();
        }
    }

    fn commit_or_cancel(&mut self, ev: &KeyDownEvent, _w: &mut Window, cx: &mut Context<Self>) {
        if matches!(ev.keystroke.key.as_str(), "enter" | "escape") {
            self.is_editing = false;
            cx.notify();
        }
    }
}

impl Render for AnomalyCard {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .bg(rgb(0x11151e))
            .child(if self.is_editing {
                div()
                    .p_2()
                    .border_1()
                    .border_color(rgb(0x22d3ee))
                    .on_key_down(cx.listener(Self::commit_or_cancel))
                    .child(self.title.clone())
            } else {
                div()
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            this.is_editing = true;
                            cx.notify();
                        }),
                    )
                    .child(self.title.clone())
            })
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .children(self.tags.iter().enumerate().map(|(i, &tag)| {
                        div()
                            .px_2()
                            .py_1()
                            .rounded_full()
                            .bg(rgb(0x1e2430))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _, _, cx| {
                                    this.remove_tag(i, cx);
                                }),
                            )
                            .child(format!("{tag} ×"))
                    })),
            )
    }
}"#;

const S4_E04_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Bounds, Context, IntoElement, MouseMoveEvent, Pixels, Render, Window,
/// @static     canvas, div, prelude::*, px, rgb,
/// @static };
/// @static use std::collections::HashMap;
/// @static
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum BurnField {
    Thrust,
}

struct BurnSliderForm {
    min_kn: f32,
    max_kn: f32,
    track_bounds: Bounds<Pixels>,
    errors: HashMap<BurnField, &'static str>,
}

impl BurnSliderForm {
    fn validate(&mut self) {
        self.errors.clear();
        if self.min_kn >= self.max_kn {
            self.errors.insert(BurnField::Thrust, "Min burn must stay below max");
        }
    }

    fn drag_min(&mut self, ev: &MouseMoveEvent, _w: &mut Window, cx: &mut Context<Self>) {
        let width = f32::from(self.track_bounds.size.width).max(1.0);
        let dx = f32::from(ev.position.x - self.track_bounds.origin.x);
        let ratio = (dx / width).clamp(0.0, 1.0);
        self.min_kn = ratio * 5000.0;
        self.validate();
        cx.notify();
    }
}

impl Render for BurnSliderForm {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let has_err = self.errors.contains_key(&BurnField::Thrust);
        let border = if has_err { 0xf43f5e } else { 0x1e2430 };
        div()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .border_1()
            .border_color(rgb(border))
            .on_mouse_move(cx.listener(Self::drag_min))
            .child(format!("Burn window: {:.0} kN .. {:.0} kN", self.min_kn, self.max_kn))
            .child(
                div()
                    .relative()
                    .h(px(24.))
                    .bg(rgb(0x11151e))
                    .child(canvas(
                        cx.processor(|this, bounds, _w, _cx| {
                            this.track_bounds = bounds;
                        }),
                        |_, _, _, _| {},
                    )),
            )
    }
}"#;

const S4_E05_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Context, IntoElement, MouseButton, Render, Window, anchored, deferred,
/// @static     div, prelude::*, px, rgb,
/// @static };
/// @static
struct TimestampPicker {
    open: bool,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
}

impl Render for TimestampPicker {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .relative()
            .child(
                div()
                    .p_3()
                    .rounded_md()
                    .bg(rgb(0x11151e))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            this.open = !this.open;
                            cx.notify();
                        }),
                    )
                    .child(format!(
                        "Sol {:02}-{:02} · {:02}:{:02} UTC",
                        self.month, self.day, self.hour, self.minute
                    )),
            )
            .when(self.open, |el| {
                el.child(deferred(
                    anchored().child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .w(px(260.))
                            .p_4()
                            .rounded_md()
                            .bg(rgb(0x11151e))
                            .border_1()
                            .border_color(rgb(0x1e2430))
                            .child(
                                div()
                                    .grid()
                                    .grid_cols(7)
                                    .gap_1()
                                    .children((1..=30).map(|d| {
                                        let bg = if d == self.day { 0x22d3ee } else { 0x11151e };
                                        div()
                                            .p_1()
                                            .rounded_sm()
                                            .bg(rgb(bg))
                                            .cursor_pointer()
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(move |this, _, _, cx| {
                                                    this.day = d;
                                                    cx.notify();
                                                }),
                                            )
                                            .child(format!("{d}"))
                                    })),
                            )
                            .child(
                                div()
                                    .flex()
                                    .gap_2()
                                    .child(
                                        div()
                                            .px_2()
                                            .py_1()
                                            .bg(rgb(0x1e2430))
                                            .cursor_pointer()
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(|this, _, _, cx| {
                                                    this.hour = (this.hour + 1) % 24;
                                                    cx.notify();
                                                }),
                                            )
                                            .child(format!("{:02}h +", self.hour)),
                                    )
                                    .child(
                                        div()
                                            .px_2()
                                            .py_1()
                                            .bg(rgb(0x1e2430))
                                            .cursor_pointer()
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(|this, _, _, cx| {
                                                    this.minute = (this.minute + 15) % 60;
                                                    cx.notify();
                                                }),
                                            )
                                            .child(format!("{:02}m +", self.minute)),
                                    ),
                            ),
                    ),
                ))
            })
    }
}"#;

const S4_E06_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Context, HighlightStyle, InteractiveText, IntoElement, MouseButton,
/// @static     Render, StyledText, TextLayout, Timer, WeakEntity, Window, div,
/// @static     prelude::*, rgb,
/// @static };
/// @static use std::time::Duration;
/// @static
struct IncidentEditor {
    body: String,
    cursor: usize,
    blink_on: bool,
    layout: TextLayout,
}

impl IncidentEditor {
    fn start_blink(&mut self, cx: &mut Context<Self>) {
        cx.spawn(|weak: WeakEntity<Self>, mut cx| async move {
            loop {
                Timer::after(Duration::from_millis(530)).await;
                let ok = weak
                    .update(&mut cx, |this, cx| {
                        this.blink_on = !this.blink_on;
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
}

impl Render for IncidentEditor {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let heading = HighlightStyle {
            color: Some(rgb(0x22d3ee).into()),
            ..Default::default()
        };
        let end = self.body.find('\n').unwrap_or(self.body.len());
        let styled = StyledText::new(self.body.clone()).with_highlights([(0..end, heading)]);
        div()
            .p_4()
            .bg(rgb(0x11151e))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, ev: &gpui::MouseDownEvent, _w, cx| {
                    if let Ok(idx) | Err(idx) = this.layout.index_for_position(ev.position) {
                        this.cursor = idx;
                        cx.notify();
                    }
                }),
            )
            .child(InteractiveText::new("incident-md", styled))
    }
}"#;

pub const SEASON: SeasonSpec = SeasonSpec {
    number: "04",
    title: "Signal Decoder · Text & Forms",
    episodes: &[
        EpisodeSpec {
            id: "s4e01",
            number: "01",
            title: "Signal Input & Clipboard",
            subtitle: "EntityInputHandler, ShapedLine, & write_to_clipboard",
            active_file: "src/signal_input.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/table.rs",
                "src/signal_input.rs",
            ],
            lore: "SERA: \"Somebody spoofed my keycard—and that beacon is broadcasting on an encrypted Helios-9 channel.\"\n\nVEX: \"To decode it, you need a real text input, not hardcoded strings. Implement EntityInputHandler and clipboard copy so you can paste raw hex keys right into the decoder.\"",
            source: S4_E01_SOURCE,
        },
        EpisodeSpec {
            id: "s4e02",
            number: "02",
            title: "Frequency Autocomplete",
            subtitle: "deferred(anchored()) uniform_list & Up/Down/Tab/Enter",
            active_file: "src/autocomplete.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/signal_input.rs",
                "src/autocomplete.rs",
            ],
            lore: "VEX: \"There are 400 harmonic bands on the deep-space dish. Typing them by hand will take all week.\"\n\nSERA: \"Attach an anchored() autocomplete list with Up/Down/Tab/Enter so we can lock onto the beacon's exact carrier frequency.\"",
            source: S4_E02_SOURCE,
        },
        EpisodeSpec {
            id: "s4e03",
            number: "03",
            title: "Anomaly Tags & Inline Edit",
            subtitle: "flex_wrap removable tag chips & is_editing inline swap",
            active_file: "src/tags.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/signal_input.rs",
                "src/autocomplete.rs",
                "src/tags.rs",
            ],
            lore: "SERA: \"The signal has a familiar cipher header—tag it 'Helios-Cipher' and 'High-Priority' before VEX files it under 'Junk'.\"\n\nVEX: \"Hey, I resent that. Build wrapping removable tag chips and an inline title editor so we can classify anomalies on the fly.\"",
            source: S4_E03_SOURCE,
        },
        EpisodeSpec {
            id: "s4e04",
            number: "04",
            title: "Thruster Burn Slider & Validation",
            subtitle: "Captured Bounds dual-thumb slider & HashMap errors",
            active_file: "src/burn_form.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/signal_input.rs",
                "src/autocomplete.rs",
                "src/tags.rs",
                "src/burn_form.rs",
            ],
            lore: "VEX: \"Bad news: the blue dwarf's gravity well is nudging us inward. We need a safe thruster burn window.\"\n\nSERA: \"Capture the track Bounds for a dual-thumb slider and validate the min/max range in a HashMap—if those numbers cross, we snap the hull.\"",
            source: S4_E04_SOURCE,
        },
        EpisodeSpec {
            id: "s4e05",
            number: "05",
            title: "Mission Timestamp Picker",
            subtitle: "7-col calendar grid in deferred(anchored()) & time steppers",
            active_file: "src/timestamp.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/signal_input.rs",
                "src/autocomplete.rs",
                "src/tags.rs",
                "src/burn_form.rs",
                "src/timestamp.rs",
            ],
            lore: "[The cipher cracks. The decoded header prints onto the bridge glass.]\n\nSERA: \"Wait... read that date again. That's impossible.\"\n\nVEX: \"Wire up the TimestampPicker calendar and clock steppers—this distress call wasn't sent yesterday. It's stamped 11 days in the future.\"",
            source: S4_E05_SOURCE,
        },
        EpisodeSpec {
            id: "s4e06",
            number: "06",
            title: "Markdown Incident Editor",
            subtitle: "StyledText, InteractiveText, TextLayout, & cursor blink",
            active_file: "src/incident_editor.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/signal_input.rs",
                "src/autocomplete.rs",
                "src/tags.rs",
                "src/burn_form.rs",
                "src/timestamp.rs",
                "src/incident_editor.rs",
            ],
            lore: "SERA: \"A distress call from our own ship, eleven days from now? Log every word of the transcript before we lose the carrier wave.\"\n\nVEX: \"Use StyledText, InteractiveText, and TextLayout with a blinking caret so we can edit and highlight the full incident report.\"",
            source: S4_E06_SOURCE,
        },
    ],
};
