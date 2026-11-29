use crate::glossary::palette;
use gpui::{FontWeight, IntoElement, div, prelude::*, px, rgb, rgba};

/// Renders a macOS-style raised keyboard shortcut keycap group (e.g., `⌃ ↵`).
pub fn render_shortcut(keys: &[&'static str], accent: u32) -> impl IntoElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap_0p5()
        .children(keys.iter().map(|&key| {
            div()
                .px_1p5()
                .py_0p5()
                .rounded_sm()
                .bg(rgba(0x0b0e14cc))
                .border_1()
                .border_b_2()
                .border_color(rgb(palette::BORDER_BUTTON))
                .font_family("JetBrainsMono Nerd Font")
                .text_size(px(10.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(accent))
                .whitespace_nowrap()
                .child(key)
        }))
}

/// Renders a keycap group paired with a muted action label for the footer bar.
pub fn shortcut_hint(keys: &[&'static str], label: &'static str) -> impl IntoElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap_1p5()
        .child(render_shortcut(keys, palette::TEXT_MUTED))
        .child(
            div()
                .text_xs()
                .text_color(rgb(palette::TEXT_FOOTER))
                .child(label),
        )
}
