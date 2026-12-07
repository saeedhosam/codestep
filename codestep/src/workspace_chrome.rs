//! Terminal-inspired chrome for the guided lesson workspace. Syntax and
//! diagnostic colors remain in the shared editor palette.

use gpui::{Axis, div, prelude::*, px, rgb, rgba};
use gpui_component::resizable::ResizablePanelGroup;
use std::rc::Rc;
pub const CANVAS: u32 = 0x151412;
pub const EDITOR: u32 = 0x1a1917;
pub const PANEL: u32 = 0x171614;
pub const LINE: u32 = 0x34312b;
pub const HOVER: u32 = 0x292620;
pub const TEXT: u32 = 0xe7dfd3;
pub const MUTED: u32 = 0xa69e90;
pub const ACCENT: u32 = 0xf0b485;
pub const ACCENT_SOFT: u32 = 0xf0b48524;
pub const ACTIVE_LINE: u32 = 0x26221d;

pub const MONO: &str = if cfg!(target_os = "windows") {
    "Consolas"
} else if cfg!(target_os = "macos") {
    "Menlo"
} else {
    "DejaVu Sans Mono"
};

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
