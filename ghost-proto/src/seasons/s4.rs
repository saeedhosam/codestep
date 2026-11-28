use crate::curriculum::{EpisodeSpec, SeasonSpec};

// ===========================================================================
// SEASON 04: Text, Forms, Pickers & Rich Inputs (6 Episodes)
// ===========================================================================

const S4_E01_SOURCE: &str = r#"/// @static use gpui::{
/// @static     ClipboardItem, Context, EntityInputHandler, ShapedLine, UTF16Selection,
/// @static     Window,
/// @static };
/// @static use std::ops::Range;
/// @static
struct BinomialSearch {
    query: String,
    cursor: usize,
    shaped: Option<ShapedLine>,
    copied: bool,
}

impl BinomialSearch {
    fn copy_binomial(&mut self, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(self.query.clone()));
        self.copied = true;
        cx.notify();
    }
}

impl EntityInputHandler for BinomialSearch {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        _actual: &mut Option<Range<usize>>,
        _w: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        self.query.get(range).map(str::to_string)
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
        self.query.insert_str(self.cursor, text);
        self.cursor += text.len();
        self.shaped = None;
        cx.notify();
    }
}"#;

const S4_E02_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Context, IntoElement, KeyDownEvent, Render, Window, anchored, deferred, div,
/// @static     prelude::*, px, rgb, uniform_list,
/// @static };
/// @static
struct BinomialAutocomplete {
    query: String,
    matches: Vec<&'static str>,
    active: usize,
    open: bool,
}

impl BinomialAutocomplete {
    fn on_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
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
                if let Some(chosen) = self.matches.get(self.active) {
                    self.query = (*chosen).to_string();
                    self.open = false;
                }
            }
            _ => return,
        }
        cx.notify();
    }
}

impl Render for BinomialAutocomplete {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let count = self.matches.len();
        div()
            .relative()
            .on_key_down(cx.listener(|this, ev, _w, cx| this.on_key(ev, cx)))
            .child(div().p_3().rounded_md().bg(rgb(0x11151e)).child(self.query.clone()))
            .when(self.open && count > 0, |el| {
                el.child(deferred(
                    anchored().child(
                        uniform_list(
                            "binomial-matches",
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
                        .h(px(160.))
                        .w(px(260.)),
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
struct SpecimenTags {
    title: String,
    is_editing: bool,
    tags: Vec<String>,
}

impl SpecimenTags {
    fn handle_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        match ev.keystroke.key.as_str() {
            "enter" | "escape" if self.is_editing => self.is_editing = false,
            "backspace" if !self.is_editing => {
                self.tags.pop();
            }
            _ => return,
        }
        cx.notify();
    }
}

impl Render for SpecimenTags {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .on_key_down(cx.listener(|this, ev, _w, cx| this.handle_key(ev, cx)))
            .child(if self.is_editing {
                div().p_2().border_1().border_color(rgb(0x22d3ee)).child(self.title.clone())
            } else {
                div()
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.is_editing = true;
                        cx.notify();
                    }))
                    .child(self.title.clone())
            })
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .children(self.tags.iter().enumerate().map(|(idx, tag)| {
                        div()
                            .px_2()
                            .py_1()
                            .rounded_md()
                            .bg(rgb(0x161b26))
                            .cursor_pointer()
                            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                                this.tags.remove(idx);
                                cx.notify();
                            }))
                            .child(format!("{} ×", tag))
                    })),
            )
    }
}"#;

const S4_E04_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Bounds, Context, IntoElement, MouseButton, MouseMoveEvent, Pixels, Render,
/// @static     Window, div, prelude::*, px, rgb,
/// @static };
/// @static use std::collections::HashMap;
/// @static
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum FieldId {
    Altitude,
}

struct AltitudeRangeForm {
    min_m: f32,
    max_m: f32,
    track_bounds: Bounds<Pixels>,
    dragging_max: bool,
    errors: HashMap<FieldId, String>,
}

impl AltitudeRangeForm {
    fn validate(&mut self) {
        self.errors.clear();
        if self.min_m >= self.max_m {
            self.errors.insert(FieldId::Altitude, "Min altitude must be below max".into());
        }
    }

    fn scrub(&mut self, ev: &MouseMoveEvent, cx: &mut Context<Self>) {
        let width = f32::from(self.track_bounds.size.width).max(1.0);
        let ratio = ((f32::from(ev.position.x - self.track_bounds.origin.x)) / width).clamp(0.0, 1.0);
        let meters = ratio * 6000.0;
        if self.dragging_max {
            self.max_m = meters;
        } else {
            self.min_m = meters;
        }
        self.validate();
        cx.notify();
    }
}

impl Render for AltitudeRangeForm {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let border = if self.errors.contains_key(&FieldId::Altitude) { 0xf43f5e } else { 0x1e2430 };
        div()
            .flex()
            .flex_col()
            .gap_2()
            .p_4()
            .rounded_md()
            .border_1()
            .border_color(rgb(border))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                this.dragging_max = !this.dragging_max;
                cx.notify();
            }))
            .on_mouse_move(cx.listener(|this, ev, _w, cx| this.scrub(ev, cx)))
            .child(format!("Altitude: {:.0}m – {:.0}m", self.min_m, self.max_m))
            .child(div().h(px(6.)).w_full().rounded_full().bg(rgb(0x22d3ee)))
    }
}"#;

const S4_E05_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Context, IntoElement, MouseButton, Render, Window, anchored, deferred, div,
/// @static     prelude::*, px, rgb,
/// @static };
/// @static
struct SightingDateTimePicker {
    month: u32,
    day: u32,
    hour: u8,
    minute: u8,
    open: bool,
}

fn days_in_month(month: u32) -> u32 {
    match month {
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl Render for SightingDateTimePicker {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let total_days = days_in_month(self.month);
        div()
            .relative()
            .child(
                div()
                    .p_3()
                    .rounded_md()
                    .bg(rgb(0x11151e))
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.open = !this.open;
                        cx.notify();
                    }))
                    .child(format!(
                        "Month {:02} · Day {:02} · {:02}:{:02}",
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
                            .p_3()
                            .w(px(240.))
                            .rounded_md()
                            .bg(rgb(0x161b26))
                            .child(
                                div()
                                    .grid()
                                    .grid_cols(7)
                                    .gap_1()
                                    .children((1..=total_days).map(|d| {
                                        let bg = if d == self.day { 0x22d3ee } else { 0x11151e };
                                        div()
                                            .p_1()
                                            .rounded_sm()
                                            .bg(rgb(bg))
                                            .cursor_pointer()
                                            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                                                this.day = d;
                                                cx.notify();
                                            }))
                                            .child(d.to_string())
                                    })),
                            )
                            .child(
                                div()
                                    .flex()
                                    .gap_2()
                                    .child(
                                        div()
                                            .cursor_pointer()
                                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                                this.hour = (this.hour + 1) % 24;
                                                cx.notify();
                                            }))
                                            .child("+1h"),
                                    )
                                    .child(
                                        div()
                                            .cursor_pointer()
                                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                                this.minute = (this.minute + 15) % 60;
                                                cx.notify();
                                            }))
                                            .child("+15m"),
                                    ),
                            ),
                    ),
                ))
            })
    }
}"#;

const S4_E06_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Context, HighlightStyle, InteractiveText, IntoElement, MouseButton, Render,
/// @static     StyledText, TextLayout, Timer, WeakEntity, Window, div, prelude::*, rgb,
/// @static };
/// @static use std::time::Duration;
/// @static
struct MarkdownNoteEditor {
    body: String,
    cursor: usize,
    caret_visible: bool,
    layout: TextLayout,
}

impl MarkdownNoteEditor {
    fn start_blink(&mut self, cx: &mut Context<Self>) {
        cx.spawn(|weak: WeakEntity<Self>, mut cx| async move {
            loop {
                Timer::after(Duration::from_millis(530)).await;
                let alive = weak
                    .update(&mut cx, |this, cx| {
                        this.caret_visible = !this.caret_visible;
                        cx.notify();
                    })
                    .is_ok();
                if !alive {
                    break;
                }
            }
        })
        .detach();
    }
}

impl Render for MarkdownNoteEditor {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let heading = HighlightStyle {
            color: Some(rgb(0x34d399).into()),
            ..Default::default()
        };
        let end = self.body.find('\n').unwrap_or(self.body.len());
        let styled = StyledText::new(self.body.clone()).with_highlights([(0..end, heading)]);

        div()
            .p_4()
            .rounded_md()
            .bg(rgb(0x11151e))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, ev, _w, cx| {
                    if let Ok(idx) | Err(idx) = this.layout.index_for_position(ev.position) {
                        this.cursor = idx;
                        cx.notify();
                    }
                }),
            )
            .child(InteractiveText::new("field-note-body", styled))
    }
}"#;

pub const SEASON: SeasonSpec = SeasonSpec {
    number: "04",
    title: "Text, Forms, Pickers & Rich Inputs",
    episodes: &[
        EpisodeSpec {
            id: "s4e01",
            number: "01",
            title: "Binomial Search & Clipboard",
            subtitle: "EntityInputHandler, ShapedLine, & write_to_clipboard",
            active_file: "src/search_input.rs",
            project_files: &["Cargo.toml", "src/main.rs", "src/search_input.rs"],
            lore: "Latin binomials twist the tongue and foil hurried scribbling—Panthera uncia, Dendrophylax lindenii. We forge an EntityInputHandler search bar shaped with ShapedLine and paired with ClipboardItem and write_to_clipboard so any verified species name copies cleanly into an expedition dispatch.",
            source: S4_E01_SOURCE,
        },
        EpisodeSpec {
            id: "s4e02",
            number: "02",
            title: "Binomial Autocomplete",
            subtitle: "deferred(anchored()) uniform_list & Up/Down/Tab/Enter",
            active_file: "src/autocomplete.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/search_input.rs",
                "src/autocomplete.rs",
            ],
            lore: "Half-remembered syllables of a rare highland orchid are plenty when the archive can whisper the rest. Beneath our input field, a deferred(anchored()) popover unfurls matching taxa inside a uniform_list, gliding smoothly across candidates on Up, Down, Tab, and Enter.",
            source: S4_E02_SOURCE,
        },
        EpisodeSpec {
            id: "s4e03",
            number: "03",
            title: "Habitat Tags & Inline Editing",
            subtitle: "flex_wrap removable tag chips & is_editing inline swap",
            active_file: "src/tags.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/search_input.rs",
                "src/autocomplete.rs",
                "src/tags.rs",
            ],
            lore: "A single creature may wander through Alpine Scree, Moss Hollow, and Glacial Stream before first frost. With flex_wrap removable tag chips and an is_editing inline swap, our naturalists amend titles and prune habitat badges right on the specimen folio without leaving the page.",
            source: S4_E03_SOURCE,
        },
        EpisodeSpec {
            id: "s4e04",
            number: "04",
            title: "Altitude Range Slider & Validation",
            subtitle: "Captured Bounds dual-thumb slider & HashMap errors",
            active_file: "src/range_form.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/search_input.rs",
                "src/autocomplete.rs",
                "src/tags.rs",
                "src/range_form.rs",
            ],
            lore: "Snow Leopards prowl ridges between three thousand and five thousand meters; an inverted elevation reading would corrupt the entire alpine survey. Capturing the track's Bounds for a dual-thumb slider and guarding the form with a HashMap of validation errors keeps every record honest.",
            source: S4_E04_SOURCE,
        },
        EpisodeSpec {
            id: "s4e05",
            number: "05",
            title: "Sighting Date & Time Picker",
            subtitle: "7-col calendar grid in deferred(anchored()) & time steppers",
            active_file: "src/datetime.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/search_input.rs",
                "src/autocomplete.rs",
                "src/tags.rs",
                "src/range_form.rs",
                "src/datetime.rs",
            ],
            lore: "Moon Jellyfish rise only on the third night after the new moon, just past the second watch. Since GPUI leaves calendar arithmetic to the craftsperson, we assemble a seven-column day grid inside deferred(anchored()) alongside crisp hour and minute steppers.",
            source: S4_E05_SOURCE,
        },
        EpisodeSpec {
            id: "s4e06",
            number: "06",
            title: "Markdown Field-Note Editor",
            subtitle: "StyledText, InteractiveText, TextLayout, & cursor blink",
            active_file: "src/note_editor.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/search_input.rs",
                "src/autocomplete.rs",
                "src/tags.rs",
                "src/range_form.rs",
                "src/datetime.rs",
                "src/note_editor.rs",
            ],
            lore: "Lantern-light pools across the closing journal page, where emerald genus headings and field cautions mingle in one living chronicle. Combining StyledText, InteractiveText, TextLayout::index_for_position, and a steady Timer caret blink, our markdown note editor answers every tap of the quill.",
            source: S4_E06_SOURCE,
        },
    ],
};
