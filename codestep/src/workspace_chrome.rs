//! Evondev Dracula High Contrast adapted to the guided lesson workspace.
//! Palette reference (UI colors and TextMate scopes):
//! https://github.com/evondev/evondev-dracula/blob/388ada2140ec3ea78995308f0d1f4c3ea504ff67/themes/Dracula-high-contrast.json

use crate::syntax::{TokenSpan, palette};

use gpui::{App, Axis, div, prelude::*, px, rgb, rgba};
use gpui_component::resizable::ResizablePanelGroup;
use std::rc::Rc;
pub const CANVAS: u32 = 0x191a21;
pub const EDITOR: u32 = 0x191a2e;
pub const PANEL: u32 = EDITOR;
pub const LINE: u32 = 0x44475a;
pub const HOVER: u32 = 0x282a36;
pub const NOTE: u32 = HOVER;
pub const TEXT: u32 = 0xf8f8f2;
// Lift muted controls above the upstream comment tone for small UI text.
pub const MUTED: u32 = 0xa6accd;
pub const DIM: u32 = 0x7f848e;
pub const ACCENT: u32 = 0xbd93f9;
pub const ACCENT_SOFT: u32 = 0xbd93f928;
pub const ACTIVE_LINE: u32 = 0x44475a75;
pub const ERROR: u32 = 0xff5555;
pub const WARNING: u32 = 0xfde181;
pub const SUCCESS: u32 = 0x20e3b2;
pub const INFO: u32 = 0x8be9fd;

const KEYWORD: u32 = 0xff6bcb;
const STRING: u32 = 0xf1fa8c;
const TYPE: u32 = 0x2cccff;
const PARAMETER: u32 = 0xffb86c;

/// Adapt the existing guided tokenizer's colors without changing the shared
/// tokenizer (used by Studio) or overriding the course-authored note colors.
pub fn syntax_color(span: &TokenSpan) -> u32 {
    match span.accent {
        Some(palette::ACCENT_PURPLE) if span.text.ends_with('!') => SUCCESS,
        Some(palette::ACCENT_PURPLE) => KEYWORD,
        Some(palette::ACCENT_EMERALD) if span.text.starts_with('"') => STRING,
        Some(palette::ACCENT_EMERALD | palette::ACCENT_CYAN) => SUCCESS,
        Some(palette::ACCENT_SKY) => TYPE,
        Some(palette::ACCENT_AMBER)
            if span.text.starts_with("0x") || span.text.starts_with("0X") =>
        {
            ACCENT
        }
        Some(palette::ACCENT_AMBER) => PARAMETER,
        Some(palette::ACCENT_INDIGO) => ACCENT,
        Some(palette::ACCENT_PINK) => KEYWORD,
        Some(color) => color,
        None if span.text.starts_with("//") => DIM,
        None if span.text.starts_with('\'') && span.text.ends_with('\'') && span.text.len() > 2 => {
            STRING
        }
        None if span.text.as_bytes().first().is_some_and(u8::is_ascii_digit) => ACCENT,
        None => TEXT,
    }
}

pub const MONO: &str = if cfg!(target_os = "windows") {
    "Consolas"
} else if cfg!(target_os = "macos") {
    "Menlo"
} else {
    "DejaVu Sans Mono"
};

pub fn workspace_font(cx: &App) -> &'static str {
    const PREFERRED: &str = "JetBrainsMono Nerd Font";
    if cx
        .text_system()
        .all_font_names()
        .iter()
        .any(|family| family == PREFERRED)
    {
        PREFERRED
    } else {
        MONO
    }
}

/// Leave the gutter empty at rest. Draw a small square-ended grip on hover
/// or drag, without replacing the resizable panel's hit area or resize cursor.
pub fn with_gutter_grip(group: ResizablePanelGroup) -> ResizablePanelGroup {
    group.with_handle_appearance(Rc::new(|handle, _, _| {
        let active = handle.is_active();
        Some(
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .flex_none()
                        .when(handle.axis() == Axis::Horizontal, |grip| {
                            grip.w(px(1.0)).h(px(28.0))
                        })
                        .when(handle.axis() == Axis::Vertical, |grip| {
                            grip.w(px(28.0)).h(px(1.0))
                        })
                        .when(active, |grip| grip.bg(rgb(ACCENT)))
                        .group_hover("handle", |style| {
                            style.bg(if active {
                                rgb(ACCENT)
                            } else {
                                rgba((ACCENT << 8) | 0x90)
                            })
                        }),
                )
                .into_any_element(),
        )
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::syntax::tokenize_rust_line;

    #[test]
    fn maps_guided_rust_syntax_to_evondev_colors() {
        let spans = tokenize_rust_line("fn main() { println!(\"Dracula\", 42); } // note");
        for (token, color) in [
            ("fn", KEYWORD),
            ("main", SUCCESS),
            ("println!", SUCCESS),
            ("\"Dracula\"", STRING),
            ("42", ACCENT),
            ("// note", DIM),
        ] {
            let span = spans.iter().find(|span| span.text == token).unwrap();
            assert_eq!(syntax_color(span), color, "{token}");
        }
    }
}
