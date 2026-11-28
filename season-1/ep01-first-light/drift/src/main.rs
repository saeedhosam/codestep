use gpui::{
    App, Bounds, Context, FontWeight, Window, WindowBounds, WindowOptions, div, prelude::*, px,
    rgb, size,
};
use gpui_platform::application;

struct PadSpec {
    index: &'static str,
    key: &'static str,
    name: &'static str,
    accent: u32,
    armed: bool,
}

struct DriftApp {
    pads: Vec<PadSpec>,
}

impl DriftApp {
    fn new() -> Self {
        Self {
            pads: vec![
                PadSpec {
                    index: "01",
                    key: "1",
                    name: "KICK",
                    accent: 0x22d3ee,
                    armed: true,
                },
                PadSpec {
                    index: "02",
                    key: "2",
                    name: "SNARE",
                    accent: 0x38bdf8,
                    armed: false,
                },
                PadSpec {
                    index: "03",
                    key: "3",
                    name: "HI-HAT",
                    accent: 0x818cf8,
                    armed: false,
                },
                PadSpec {
                    index: "04",
                    key: "4",
                    name: "CHORD",
                    accent: 0xc084fc,
                    armed: true,
                },
                PadSpec {
                    index: "05",
                    key: "5",
                    name: "BASS",
                    accent: 0xf472b6,
                    armed: false,
                },
                PadSpec {
                    index: "06",
                    key: "6",
                    name: "ARP",
                    accent: 0xfb7185,
                    armed: false,
                },
                PadSpec {
                    index: "07",
                    key: "7",
                    name: "NOISE",
                    accent: 0xfbbf24,
                    armed: false,
                },
                PadSpec {
                    index: "08",
                    key: "8",
                    name: "LEAD",
                    accent: 0x34d399,
                    armed: false,
                },
            ],
        }
    }
}

impl Render for DriftApp {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let top_row = self.pads[0..4].iter().map(render_pad);
        let bottom_row = self.pads[4..8].iter().map(render_pad);

        div()
            .flex()
            .flex_col()
            .justify_between()
            .size_full()
            .p_6()
            .bg(rgb(0x0d0f14))
            .text_color(rgb(0xe6edf3))
            // Studio telemetry header
            .child(render_header())
            // 4x2 hardware pad deck
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .my_auto()
                    .child(div().flex().gap_4().children(top_row))
                    .child(div().flex().gap_4().children(bottom_row)),
            )
            // Bottom status strip
            .child(render_footer())
    }
}

fn render_header() -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .pb_4()
        .border_b_1()
        .border_color(rgb(0x1f2430))
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(div().size_2p5().rounded_full().bg(rgb(0x22d3ee)))
                .child(div().text_lg().font_weight(FontWeight::SEMIBOLD).child("DRIFT"))
                .child(
                    div()
                        .px_2()
                        .py_0p5()
                        .rounded_sm()
                        .bg(rgb(0x161b26))
                        .border_1()
                        .border_color(rgb(0x262c3a))
                        .text_xs()
                        .text_color(rgb(0x8b949e))
                        .child("EP 01 // FIRST LIGHT"),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(telemetry_pill("BPM", "120"))
                .child(telemetry_pill("FOCUS", "25:00")),
        )
}

fn telemetry_pill(label: &'static str, value: &'static str) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_2()
        .px_3()
        .py_1()
        .rounded_md()
        .bg(rgb(0x131720))
        .border_1()
        .border_color(rgb(0x1f2430))
        .child(div().text_xs().text_color(rgb(0x6e7681)).child(label))
        .child(div().text_sm().text_color(rgb(0xe6edf3)).child(value))
}

fn render_pad(pad: &PadSpec) -> impl IntoElement {
    let (bg_color, border_color, title_color) = if pad.armed {
        (0x182232, pad.accent, 0xffffff)
    } else {
        (0x131720, 0x222836, 0x9da7b3)
    };

    div()
        .flex()
        .flex_col()
        .justify_between()
        .flex_1()
        .h(px(148.0))
        .p_3p5()
        .rounded_xl()
        .bg(rgb(bg_color))
        .border_2()
        .border_color(rgb(border_color))
        .shadow_md()
        // Top row: pad index + keyboard keycap badge
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(pad.accent))
                        .child(pad.index),
                )
                .child(
                    div()
                        .px_1p5()
                        .py_0p5()
                        .rounded_sm()
                        .bg(rgb(0x0d0f14))
                        .border_1()
                        .border_color(rgb(0x262c3a))
                        .text_xs()
                        .text_color(rgb(0x6e7681))
                        .child(pad.key),
                ),
        )
        // Bottom row: instrument name + armed indicator dot
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(title_color))
                        .child(pad.name),
                )
                .child(div().size_2().rounded_full().bg(rgb(if pad.armed {
                    pad.accent
                } else {
                    0x262c3a
                }))),
        )
}

fn render_footer() -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .pt_3()
        .border_t_1()
        .border_color(rgb(0x1f2430))
        .text_xs()
        .text_color(rgb(0x6e7681))
        .child("4x2 HARDWARE DECK  •  2 PADS ARMED")
        .child("STATIC SHELL — CLICKING UNLOCKS IN EP 02")
}

fn main() {
    application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(880.0), px(540.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| DriftApp::new()),
        )
        .unwrap();
        cx.activate(true);
    });
}
