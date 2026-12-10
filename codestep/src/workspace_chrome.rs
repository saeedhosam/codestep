//! Evondev Dracula High Contrast adapted to the CodeStep learner app.
//! Palette reference (UI colors and TextMate scopes):
//! https://github.com/evondev/evondev-dracula/blob/388ada2140ec3ea78995308f0d1f4c3ea504ff67/themes/Dracula-high-contrast.json

use crate::{
    storage::EditorTheme,
    syntax::{TokenSpan, palette},
};

use gpui::{App, Axis, div, prelude::*, px, rgb, rgba};
use gpui_component::{Theme, resizable::ResizablePanelGroup};
use std::{rc::Rc, sync::Arc};
pub const PROMPT_TITLE: &str = "> codestep";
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
pub const COMMENT: u32 = 0x91b9ba;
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
        None if span.text.starts_with("//") => COMMENT,
        None if span.text.starts_with('\'') && span.text.ends_with('\'') && span.text.len() > 2 => {
            STRING
        }
        None if span.text.as_bytes().first().is_some_and(u8::is_ascii_digit) => ACCENT,
        None => TEXT,
    }
}

/// Editor-only appearance. Application surfaces deliberately keep their current chrome.
#[derive(Clone, Copy)]
pub(crate) struct EditorPalette {
    pub background: u32,
    pub foreground: u32,
    pub border: u32,
    pub accent: u32,
    pub ghost: u32,
    pub gutter: u32,
    pub comment: u32,
    pub error: u32,
    pub warning: u32,
    pub active_line: u32,
    pub selection: u32,
    pub caret_fill: u32,
    graphite: bool,
}

pub(crate) fn editor_palette(preference: EditorTheme) -> EditorPalette {
    match preference {
        EditorTheme::Dracula => EditorPalette {
            background: EDITOR,
            foreground: TEXT,
            border: LINE,
            accent: ACCENT,
            ghost: DIM,
            gutter: MUTED,
            comment: COMMENT,
            error: ERROR,
            warning: WARNING,
            active_line: ACTIVE_LINE,
            selection: 0xbd93f94d,
            caret_fill: ACCENT_SOFT,
            graphite: false,
        },
        EditorTheme::Graphite => EditorPalette {
            background: 0x15191d,
            foreground: 0xe8edf2,
            border: 0x475661,
            accent: 0x72dac4,
            ghost: 0x8a96a0,
            gutter: 0xacbbc7,
            comment: 0x9babb9,
            error: 0xff8585,
            warning: 0xffda88,
            active_line: 0x41505c79,
            selection: 0x72dac44d,
            caret_fill: 0x72dac428,
            graphite: true,
        },
    }
}

impl EditorPalette {
    pub fn syntax_color(self, span: &TokenSpan) -> u32 {
        let original = syntax_color(span);
        if !self.graphite {
            return original;
        }
        match original {
            KEYWORD => 0xffac9a,
            STRING => 0xb4dfa3,
            TYPE => 0xa4cdff,
            PARAMETER => 0xffd495,
            SUCCESS => 0x72dac4,
            ACCENT => 0xbfb4fd,
            COMMENT => self.comment,
            TEXT => self.foreground,
            preserved => preserved,
        }
    }
}

/// Keep the component-based challenge and read-only file editors in sync with
/// the guided editor's background, foreground, and gutter treatment.
pub(crate) fn apply_code_editor_theme(cx: &mut App, preference: EditorTheme) {
    Theme::update(cx, |theme| configure_code_editor_theme(theme, preference));
}

fn configure_code_editor_theme(theme: &mut Theme, preference: EditorTheme) {
    let colors = editor_palette(preference);
    theme.colors.caret = rgb(colors.accent).into();
    theme.colors.selection = if colors.graphite {
        rgba(0x72dac438).into()
    } else {
        rgba(0xbd93f938).into()
    };
    let highlight = Arc::make_mut(&mut theme.highlight_theme);
    highlight.name = match preference {
        EditorTheme::Dracula => "CodeStep · Dracula",
        EditorTheme::Graphite => "CodeStep · Graphite",
    }
    .to_owned();
    highlight.style.editor_background = Some(rgb(colors.background).into());
    highlight.style.editor_foreground = Some(rgb(colors.foreground).into());
    highlight.style.editor_line_number = Some(rgb(colors.gutter).into());
    highlight.style.editor_active_line_number = Some(rgb(colors.accent).into());
    highlight.style.editor_active_line = Some(rgba(colors.active_line).into());
    highlight.style.editor_gutter_background = Some(rgb(colors.background).into());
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

/// Apply the same palette to component controls across the learner app.
pub fn apply_learner_theme(cx: &mut App) {
    let font = workspace_font(cx);
    Theme::update(cx, |theme| configure_learner_theme(theme, font));
}

fn configure_learner_theme(theme: &mut Theme, font: &str) {
    let color = |value| rgb(value).into();
    let tint = |value: u32, alpha: u32| rgba((value << 8) | alpha).into();
    theme.font_family = font.to_owned().into();
    theme.mono_font_family = font.to_owned().into();
    theme.radius = px(0.0);
    theme.radius_lg = px(0.0);
    theme.window_radius = px(0.0);

    let c = &mut theme.colors;
    c.background = color(CANVAS);
    c.foreground = color(TEXT);
    c.border = color(LINE);
    c.input = color(LINE);
    c.ring = color(ACCENT);
    c.caret = color(ACCENT);
    c.link = color(INFO);
    c.selection = tint(ACCENT, 0x38);

    c.popover = color(PANEL);
    c.popover_foreground = color(TEXT);
    c.sidebar = color(PANEL);
    c.sidebar_foreground = color(TEXT);
    c.sidebar_border = color(LINE);
    c.sidebar_accent = tint(ACCENT, 0x24);
    c.sidebar_accent_foreground = color(ACCENT);
    c.sidebar_primary = color(ACCENT);
    c.sidebar_primary_foreground = color(CANVAS);
    c.group_box = color(PANEL);
    c.group_box_foreground = color(TEXT);
    c.accordion = color(PANEL);
    c.muted = color(HOVER);
    c.muted_foreground = color(MUTED);
    c.accent = tint(ACCENT, 0x24);
    c.accent_foreground = color(ACCENT);

    c.primary = color(ACCENT);
    c.primary_foreground = color(CANVAS);
    c.primary_hover = color(0xcdaaff);
    c.primary_active = color(ACCENT);
    c.secondary = color(HOVER);
    c.secondary_foreground = color(TEXT);
    c.secondary_hover = color(LINE);
    c.secondary_active = color(LINE);

    c.success = color(SUCCESS);
    c.success_foreground = color(CANVAS);
    c.success_hover = color(SUCCESS);
    c.success_active = color(SUCCESS);
    c.warning = color(WARNING);
    c.warning_foreground = color(CANVAS);
    c.warning_hover = color(WARNING);
    c.warning_active = color(WARNING);
    c.danger = color(ERROR);
    c.danger_foreground = color(CANVAS);
    c.danger_hover = color(ERROR);
    c.danger_active = color(ERROR);
    c.info = color(INFO);
    c.info_foreground = color(CANVAS);
    c.info_hover = color(INFO);
    c.info_active = color(INFO);

    c.button = color(HOVER);
    c.button_foreground = color(TEXT);
    c.button_hover = color(LINE);
    c.button_active = color(LINE);
    c.button_secondary = c.button;
    c.button_secondary_foreground = c.button_foreground;
    c.button_secondary_hover = c.button_hover;
    c.button_secondary_active = c.button_active;

    macro_rules! tinted_button {
        ($base:ident, $fg:ident, $hover:ident, $active:ident, $tone:expr) => {
            c.$base = tint($tone, 0x20);
            c.$fg = color($tone);
            c.$hover = tint($tone, 0x30);
            c.$active = tint($tone, 0x40);
        };
    }
    tinted_button!(
        button_primary,
        button_primary_foreground,
        button_primary_hover,
        button_primary_active,
        ACCENT
    );
    tinted_button!(
        button_success,
        button_success_foreground,
        button_success_hover,
        button_success_active,
        SUCCESS
    );
    tinted_button!(
        button_warning,
        button_warning_foreground,
        button_warning_hover,
        button_warning_active,
        WARNING
    );
    tinted_button!(
        button_info,
        button_info_foreground,
        button_info_hover,
        button_info_active,
        INFO
    );
    tinted_button!(
        button_danger,
        button_danger_foreground,
        button_danger_hover,
        button_danger_active,
        ERROR
    );

    c.list = color(PANEL);
    c.list_even = c.list;
    c.list_head = color(HOVER);
    c.list_hover = color(HOVER);
    c.list_active = tint(ACCENT, 0x24);
    c.list_active_border = color(ACCENT);
    c.progress_bar = color(ACCENT);
    c.switch = color(LINE);
    c.switch_thumb = color(TEXT);
    c.drag_border = color(ACCENT);
    c.drop_target = tint(ACCENT, 0x28);
    c.scrollbar = tint(CANVAS, 0);
    c.scrollbar_thumb = tint(MUTED, 0x65);
    c.scrollbar_thumb_hover = tint(MUTED, 0xa0);

    configure_code_editor_theme(theme, EditorTheme::Dracula);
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
    fn learner_widgets_share_workspace_colors_and_square_corners() {
        let mut theme = Theme::default();
        configure_learner_theme(&mut theme, MONO);
        assert_eq!(theme.colors.background, rgb(CANVAS).into());
        assert_eq!(theme.colors.button_primary_foreground, rgb(ACCENT).into());
        assert_eq!(
            theme.highlight_theme.style.editor_background,
            Some(rgb(EDITOR).into())
        );
        assert_eq!(theme.font_family.as_ref(), MONO);
        assert_eq!(theme.mono_font_family.as_ref(), MONO);
        assert_eq!(theme.radius, px(0.0));
        assert_eq!(theme.radius_lg, px(0.0));
    }

    #[test]
    fn changing_editor_theme_does_not_recolor_the_app_canvas() {
        let mut theme = Theme::default();
        configure_learner_theme(&mut theme, MONO);
        let canvas = theme.colors.background;
        let original = theme.highlight_theme.clone();
        configure_code_editor_theme(&mut theme, EditorTheme::Graphite);
        assert_eq!(theme.colors.background, canvas);
        assert_ne!(
            theme.highlight_theme.style.editor_background,
            original.style.editor_background
        );
        assert_ne!(
            theme.highlight_theme.style.editor_line_number,
            original.style.editor_line_number
        );
        let spans = tokenize_rust_line("fn demo() {}");
        let keyword = spans.iter().find(|span| span.text == "fn").unwrap();
        assert_ne!(
            editor_palette(EditorTheme::Graphite).syntax_color(keyword),
            editor_palette(EditorTheme::Dracula).syntax_color(keyword),
        );
        configure_code_editor_theme(&mut theme, EditorTheme::Dracula);
        assert_eq!(theme.highlight_theme, original);
    }

    #[test]
    fn maps_guided_rust_syntax_to_evondev_colors() {
        let spans = tokenize_rust_line("fn main() { println!(\"Dracula\", 42); } // note");
        for (token, color) in [
            ("fn", KEYWORD),
            ("main", SUCCESS),
            ("println!", SUCCESS),
            ("\"Dracula\"", STRING),
            ("42", ACCENT),
            ("// note", COMMENT),
        ] {
            let span = spans.iter().find(|span| span.text == token).unwrap();
            assert_eq!(syntax_color(span), color, "{token}");
        }
    }
}
