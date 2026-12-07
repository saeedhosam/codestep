//! Terminal-inspired chrome for the guided lesson workspace. Syntax and
//! diagnostic colors remain in the shared editor palette.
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
