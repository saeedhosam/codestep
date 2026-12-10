//! Evondev Dracula High Contrast adapted to the CodeStep learner app.
//! Palette reference (UI colors and TextMate scopes):
//! https://github.com/evondev/evondev-dracula/blob/388ada2140ec3ea78995308f0d1f4c3ea504ff67/themes/Dracula-high-contrast.json

use crate::{
    storage::AppTheme,
    syntax::{TokenSpan, palette},
};

use gpui::{App, Axis, div, prelude::*, px, rgb, rgba};
use gpui_component::{ActiveTheme, Theme, resizable::ResizablePanelGroup};
use std::{rc::Rc, sync::Arc};
pub const PROMPT_TITLE: &str = "> codestep";
const TEXT: u32 = 0xf8f8f2;
// Lift muted controls above the upstream comment tone for small UI text.
const MUTED: u32 = 0xa6accd;
const DIM: u32 = 0x7f848e;
const COMMENT: u32 = 0x91b9ba;
const ACCENT: u32 = 0xbd93f9;
const ACTIVE_LINE: u32 = 0x44475a75;
const SUCCESS: u32 = 0x20e3b2;

const KEYWORD: u32 = 0xff6bcb;
const STRING: u32 = 0xf1fa8c;
const TYPE: u32 = 0x2cccff;
const PARAMETER: u32 = 0xffb86c;

pub(crate) struct AppPalette {
    pub canvas: u32,
    pub panel: u32,
    pub line: u32,
    pub hover: u32,
    pub text: u32,
    pub muted: u32,
    pub accent: u32,
    pub accent_soft: u32,
    pub error: u32,
    pub warning: u32,
    pub success: u32,
    pub info: u32,
    pub rust_file: u32,
    primary_hover: u32,
}

const DRACULA: AppPalette = AppPalette {
    canvas: 0x191a21,
    panel: 0x191a2e,
    line: 0x44475a,
    hover: 0x282a36,
    text: TEXT,
    muted: MUTED,
    accent: ACCENT,
    accent_soft: (ACCENT << 8) | 0x28,
    error: 0xff5555,
    warning: 0xfde181,
    success: SUCCESS,
    info: 0x8be9fd,
    rust_file: PARAMETER,
    primary_hover: 0xcdaaff,
};

const GRAPHITE: AppPalette = AppPalette {
    canvas: 0x101417,
    panel: 0x15191d,
    line: 0x475661,
    hover: 0x232c33,
    text: 0xe8edf2,
    muted: 0xacbbc7,
    accent: 0x72dac4,
    accent_soft: 0x72dac428,
    error: 0xff8585,
    warning: 0xffda88,
    success: 0x92e2ad,
    info: 0xa4cdff,
    rust_file: 0xffd495,
    primary_hover: 0x9be6d7,
};

pub(crate) fn app_palette(preference: AppTheme) -> &'static AppPalette {
    match preference {
        AppTheme::Dracula => &DRACULA,
        AppTheme::Graphite => &GRAPHITE,
    }
}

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

pub(crate) fn editor_palette(preference: AppTheme) -> EditorPalette {
    let colors = app_palette(preference);
    let graphite = preference == AppTheme::Graphite;
    EditorPalette {
        background: colors.panel,
        foreground: colors.text,
        border: colors.line,
        accent: colors.accent,
        ghost: if graphite { 0x8a96a0 } else { DIM },
        gutter: colors.muted,
        comment: if graphite { 0x9babb9 } else { COMMENT },
        error: colors.error,
        warning: colors.warning,
        active_line: if graphite { 0x41505c79 } else { ACTIVE_LINE },
        selection: (colors.accent << 8) | 0x4d,
        caret_fill: colors.accent_soft,
        graphite,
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

fn configure_code_editor_theme(theme: &mut Theme, preference: AppTheme) {
    let colors = editor_palette(preference);
    let highlight = Arc::make_mut(&mut theme.highlight_theme);
    highlight.name = match preference {
        AppTheme::Dracula => "CodeStep · Dracula",
        AppTheme::Graphite => "CodeStep · Graphite",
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

/// Apply the selected palette to GPUI components and embedded editors.
pub fn apply_learner_theme(cx: &mut App, font: &str, preference: AppTheme) {
    Theme::update(cx, |theme| configure_learner_theme(theme, font, preference));
}

fn configure_learner_theme(theme: &mut Theme, font: &str, preference: AppTheme) {
    let colors = app_palette(preference);
    let color = |value| rgb(value).into();
    let tint = |value: u32, alpha: u32| rgba((value << 8) | alpha).into();
    theme.font_family = font.to_owned().into();
    theme.mono_font_family = font.to_owned().into();
    theme.radius = px(0.0);
    theme.radius_lg = px(0.0);
    theme.window_radius = px(0.0);

    let c = &mut theme.colors;
    c.background = color(colors.canvas);
    c.foreground = color(colors.text);
    c.border = color(colors.line);
    c.input = color(colors.line);
    c.ring = color(colors.accent);
    c.caret = color(colors.accent);
    c.link = color(colors.info);
    c.selection = tint(colors.accent, 0x38);

    c.popover = color(colors.panel);
    c.popover_foreground = color(colors.text);
    c.sidebar = color(colors.panel);
    c.sidebar_foreground = color(colors.text);
    c.sidebar_border = color(colors.line);
    c.sidebar_accent = tint(colors.accent, 0x24);
    c.sidebar_accent_foreground = color(colors.accent);
    c.sidebar_primary = color(colors.accent);
    c.sidebar_primary_foreground = color(colors.canvas);
    c.group_box = color(colors.panel);
    c.group_box_foreground = color(colors.text);
    c.accordion = color(colors.panel);
    c.muted = color(colors.hover);
    c.muted_foreground = color(colors.muted);
    c.accent = tint(colors.accent, 0x24);
    c.accent_foreground = color(colors.accent);

    c.primary = color(colors.accent);
    c.primary_foreground = color(colors.canvas);
    c.primary_hover = color(colors.primary_hover);
    c.primary_active = color(colors.accent);
    c.secondary = color(colors.hover);
    c.secondary_foreground = color(colors.text);
    c.secondary_hover = color(colors.line);
    c.secondary_active = color(colors.line);

    c.success = color(colors.success);
    c.success_foreground = color(colors.canvas);
    c.success_hover = color(colors.success);
    c.success_active = color(colors.success);
    c.warning = color(colors.warning);
    c.warning_foreground = color(colors.canvas);
    c.warning_hover = color(colors.warning);
    c.warning_active = color(colors.warning);
    c.danger = color(colors.error);
    c.danger_foreground = color(colors.canvas);
    c.danger_hover = color(colors.error);
    c.danger_active = color(colors.error);
    c.info = color(colors.info);
    c.info_foreground = color(colors.canvas);
    c.info_hover = color(colors.info);
    c.info_active = color(colors.info);

    c.button = color(colors.hover);
    c.button_foreground = color(colors.text);
    c.button_hover = color(colors.line);
    c.button_active = color(colors.line);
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
        colors.accent
    );
    tinted_button!(
        button_success,
        button_success_foreground,
        button_success_hover,
        button_success_active,
        colors.success
    );
    tinted_button!(
        button_warning,
        button_warning_foreground,
        button_warning_hover,
        button_warning_active,
        colors.warning
    );
    tinted_button!(
        button_info,
        button_info_foreground,
        button_info_hover,
        button_info_active,
        colors.info
    );
    tinted_button!(
        button_danger,
        button_danger_foreground,
        button_danger_hover,
        button_danger_active,
        colors.error
    );

    c.list = color(colors.panel);
    c.list_even = c.list;
    c.list_head = color(colors.hover);
    c.list_hover = color(colors.hover);
    c.list_active = tint(colors.accent, 0x24);
    c.list_active_border = color(colors.accent);
    c.progress_bar = color(colors.accent);
    c.switch = color(colors.line);
    c.switch_thumb = color(colors.text);
    c.drag_border = color(colors.accent);
    c.drop_target = tint(colors.accent, 0x28);
    c.scrollbar = tint(colors.canvas, 0);
    c.scrollbar_thumb = tint(colors.muted, 0x65);
    c.scrollbar_thumb_hover = tint(colors.muted, 0xa0);

    configure_code_editor_theme(theme, preference);
}

/// Leave the gutter empty at rest. Draw a small square-ended grip on hover
/// or drag, without replacing the resizable panel's hit area or resize cursor.
pub fn with_gutter_grip(group: ResizablePanelGroup) -> ResizablePanelGroup {
    group.with_handle_appearance(Rc::new(|handle, _, cx| {
        let active = handle.is_active();
        let accent = cx.theme().colors.primary;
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
                        .when(active, |grip| grip.bg(accent))
                        .group_hover("handle", move |style| {
                            style.bg(if active { accent } else { accent.opacity(0.56) })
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
        configure_learner_theme(&mut theme, MONO, AppTheme::Dracula);
        assert_eq!(theme.colors.background, rgb(DRACULA.canvas).into());
        assert_eq!(theme.colors.button_primary_foreground, rgb(ACCENT).into());
        assert_eq!(
            theme.highlight_theme.style.editor_background,
            Some(rgb(DRACULA.panel).into())
        );
        assert_eq!(theme.font_family.as_ref(), MONO);
        assert_eq!(theme.mono_font_family.as_ref(), MONO);
        assert_eq!(theme.radius, px(0.0));
        assert_eq!(theme.radius_lg, px(0.0));
    }

    #[test]
    fn switching_app_themes_recolors_widgets_and_editors() {
        let mut theme = Theme::default();
        configure_learner_theme(&mut theme, MONO, AppTheme::Dracula);
        let dracula = theme.colors.clone();
        let original = theme.highlight_theme.clone();
        configure_learner_theme(&mut theme, MONO, AppTheme::Graphite);
        assert_eq!(theme.colors.background, rgb(GRAPHITE.canvas).into());
        assert_ne!(theme.colors.background, dracula.background);
        assert_eq!(theme.colors.sidebar, rgb(GRAPHITE.panel).into());
        assert_eq!(
            theme.colors.button_primary_foreground,
            rgb(GRAPHITE.accent).into()
        );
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
            editor_palette(AppTheme::Graphite).syntax_color(keyword),
            editor_palette(AppTheme::Dracula).syntax_color(keyword),
        );
        configure_learner_theme(&mut theme, MONO, AppTheme::Dracula);
        assert_eq!(theme.colors.background, dracula.background);
        assert_eq!(
            theme.colors.button_primary_foreground,
            dracula.button_primary_foreground
        );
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
