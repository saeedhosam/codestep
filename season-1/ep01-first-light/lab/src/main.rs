use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, rgb, size,
};
use gpui_platform::application;

struct CrushedDeckLab;

impl Render for CrushedDeckLab {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            // ???: Delete `.size_full()` below and re-run to see why root sizing matters!
            .size_full()
            .bg(rgb(0x0d0f14))
            .justify_center()
            .items_center()
            .gap_5()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().size_2().rounded_full().bg(rgb(0xf43f5e)))
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(0xfda4af))
                            .child("EP01 LAB // DECK OVERFLOW — FIX ME"),
                    ),
            )
            // BROKEN TOY: This 280px container holds four 88px pads in a single row.
            // Pad 04 overflows the right edge!
            // Fix it by adding `.flex_wrap()` (for a 2x2 grid) OR `.w(px(420.0))` / `.flex_1()`.
            .child(
                div()
                    .flex()
                    .w(px(280.0))
                    .p_3()
                    .gap_3()
                    .rounded_xl()
                    .bg(rgb(0x131720))
                    .border_1()
                    .border_color(rgb(0xf43f5e))
                    .child(neon_box("01", 0x22d3ee))
                    .child(neon_box("02", 0xa78bfa))
                    .child(neon_box("03", 0xf472b6))
                    .child(neon_box("04", 0x34d399)),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(0x6e7681))
                    .child("Hint: open season-1/ep01-first-light/lab/src/main.rs"),
            )
    }
}

fn neon_box(label: &'static str, accent: u32) -> impl IntoElement {
    div()
        .flex()
        .flex_shrink_0()
        .justify_center()
        .items_center()
        .size(px(88.0))
        .rounded_lg()
        .bg(rgb(0x161b26))
        .border_2()
        .border_color(rgb(accent))
        .text_lg()
        .text_color(rgb(0xffffff))
        .child(label)
}

fn main() {
    application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(520.0), px(440.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| CrushedDeckLab),
        )
        .unwrap();
        cx.activate(true);
    });
}
