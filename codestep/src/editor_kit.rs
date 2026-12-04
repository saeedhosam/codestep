use crate::syntax::palette;
use gpui::{App, Entity, Hsla, Window, prelude::*, rgb, rgba};
use gpui_component::input::{EditorState, InputState, TabSize, TextareaState};
use gpui_component::{Theme, ThemeMode};

fn hex(color: u32) -> Hsla {
    rgb(color).into()
}

fn hexa(color: u32) -> Hsla {
    rgba(color).into()
}

/// Initializes `gpui-component` globals, switches to Dark mode, and applies
/// the **CodeStep Midnight** color preset so every `gpui-component` widget
/// matches CodeStep's `#0b0e14` / `#22d3ee` dark aesthetic seamlessly.
pub fn init_editor_kit(cx: &mut App) {
    gpui_component::init(cx);
    Theme::change(ThemeMode::Dark, None, cx);
    apply_codestep_midnight_theme(cx);
}

/// Applies CodeStep Midnight colors and monospace font to the active `gpui-component` `Theme`.
///
/// Uses [`Theme::update`] so `theme.tokens` is reconciled with `theme.colors` (preventing
/// token drift where button backgrounds stay on default dark-mode values).
pub fn apply_codestep_midnight_theme(cx: &mut App) {
    Theme::update(cx, configure_codestep_midnight_theme);
}

/// Populates CodeStep Midnight palette colors and monospace font on a [`Theme`].
pub(crate) fn configure_codestep_midnight_theme(theme: &mut Theme) {
    theme.mono_font_family = "JetBrainsMono Nerd Font".into();

    let c = &mut theme.colors;
    c.background = hex(palette::BG_WINDOW);
    c.foreground = hex(palette::TEXT_TYPED);
    c.border = hex(palette::BORDER_SUBTLE);
    c.input = hex(palette::BORDER_BUTTON);
    c.ring = hex(palette::ACCENT_CYAN);
    c.caret = hex(palette::ACCENT_CYAN);
    c.link = hex(palette::ACCENT_SKY);
    c.selection = hexa(palette::ACCENT_CYAN_SOFT);

    c.popover = hex(palette::BG_CARD);
    c.popover_foreground = hex(palette::TEXT_TYPED);
    c.sidebar = hex(palette::BG_CARD);
    c.sidebar_foreground = hex(palette::TEXT_TYPED);
    c.sidebar_border = hex(palette::BORDER_SUBTLE);
    c.sidebar_accent = hexa(palette::ACCENT_CYAN_HOVER);
    c.sidebar_accent_foreground = hex(palette::ACCENT_CYAN);
    c.sidebar_primary = hex(palette::ACCENT_CYAN);
    c.sidebar_primary_foreground = hex(palette::BG_WINDOW);

    c.group_box = hex(palette::BG_CARD);
    c.group_box_foreground = hex(palette::TEXT_TYPED);
    c.accordion = hex(palette::BG_CARD);

    c.muted = hex(palette::BG_BUTTON);
    c.muted_foreground = hex(palette::TEXT_MUTED);

    c.accent = hexa(palette::ACCENT_CYAN_HOVER);
    c.accent_foreground = hex(palette::ACCENT_CYAN);

    c.primary = hex(palette::ACCENT_CYAN);
    c.primary_foreground = hex(palette::BG_WINDOW);
    c.primary_hover = hex(palette::ACCENT_SKY);
    c.primary_active = hex(palette::ACCENT_CYAN);

    c.secondary = hex(palette::BG_BUTTON);
    c.secondary_foreground = hex(palette::TEXT_TYPED);
    c.secondary_hover = hex(palette::BORDER_SUBTLE);
    c.secondary_active = hex(palette::BORDER_BUTTON);

    c.success = hex(palette::ACCENT_EMERALD);
    c.success_foreground = hex(palette::BG_WINDOW);
    c.success_hover = hex(palette::ACCENT_EMERALD);
    c.success_active = hex(palette::ACCENT_EMERALD);

    c.warning = hex(palette::ACCENT_AMBER);
    c.warning_foreground = hex(palette::BG_WINDOW);
    c.warning_hover = hex(palette::ACCENT_AMBER);
    c.warning_active = hex(palette::ACCENT_AMBER);

    c.danger = hex(palette::TEXT_ERROR);
    c.danger_foreground = hex(palette::TEXT_TYPED);
    c.danger_hover = hex(palette::TEXT_ERROR);
    c.danger_active = hex(palette::TEXT_ERROR);

    c.info = hex(palette::ACCENT_SKY);
    c.info_foreground = hex(palette::BG_WINDOW);
    c.info_hover = hex(palette::ACCENT_SKY);
    c.info_active = hex(palette::ACCENT_SKY);

    c.button = hex(palette::BG_BUTTON);
    c.button_foreground = hex(palette::TEXT_TYPED);
    c.button_hover = hex(palette::BORDER_SUBTLE);
    c.button_active = hex(palette::BORDER_BUTTON);

    c.button_secondary = hex(palette::BG_BUTTON);
    c.button_secondary_foreground = hex(palette::TEXT_TYPED);
    c.button_secondary_hover = hex(palette::BORDER_SUBTLE);
    c.button_secondary_active = hex(palette::BORDER_BUTTON);

    c.button_primary = hexa(palette::ACCENT_CYAN_SOFT);
    c.button_primary_foreground = hex(palette::ACCENT_CYAN);
    c.button_primary_hover = hexa(0x22d3ee38);
    c.button_primary_active = hexa(0x22d3ee48);

    c.button_success = hexa(palette::ACCENT_EMERALD_SOFT);
    c.button_success_foreground = hex(palette::ACCENT_EMERALD);
    c.button_success_hover = hexa(0x34d39936);
    c.button_success_active = hexa(0x34d39948);

    c.button_warning = hexa(0xfbbf2424);
    c.button_warning_foreground = hex(palette::ACCENT_AMBER);
    c.button_warning_hover = hexa(0xfbbf2436);
    c.button_warning_active = hexa(0xfbbf2448);

    c.button_info = hexa(0x38bdf824);
    c.button_info_foreground = hex(palette::ACCENT_SKY);
    c.button_info_hover = hexa(0x38bdf836);
    c.button_info_active = hexa(0x38bdf848);

    c.button_danger = hexa(0xf43f5e24);
    c.button_danger_foreground = hex(0xfb7185);
    c.button_danger_hover = hexa(0xf43f5e36);
    c.button_danger_active = hexa(0xf43f5e48);

    c.list = hex(palette::BG_CARD);
    c.list_even = hex(palette::BG_CARD);
    c.list_head = hex(palette::BG_BUTTON);
    c.list_hover = hexa(0xffffff0a);
    c.list_active = hexa(palette::ACCENT_CYAN_HOVER);
    c.list_active_border = hex(palette::ACCENT_CYAN);

    c.progress_bar = hex(palette::ACCENT_CYAN);
    c.switch = hex(0x5c687d);
    c.switch_thumb = hex(palette::BG_WINDOW);
    c.drag_border = hex(palette::ACCENT_CYAN);
    c.drop_target = hexa(palette::ACCENT_CYAN_SOFT);
    c.scrollbar = hexa(0x00000000);
    c.scrollbar_thumb = hexa(0x484f58aa);
    c.scrollbar_thumb_hover = hexa(0x7d8590dd);
}

/// Creates a single-line `gpui-component` `InputState` with native selection, IME, undo/redo, and clipboard.
pub fn new_single_line_input(
    placeholder: &str,
    window: &mut Window,
    cx: &mut App,
) -> Entity<InputState> {
    let placeholder = placeholder.to_string();
    cx.new(|cx| InputState::new(window, cx).placeholder(placeholder))
}

/// Creates a multi-line `gpui-component` `TextareaState` with auto-grow / scrolling.
pub fn new_multiline_input(
    placeholder: &str,
    min_rows: usize,
    max_rows: usize,
    window: &mut Window,
    cx: &mut App,
) -> Entity<TextareaState> {
    let placeholder = placeholder.to_string();
    cx.new(|cx| {
        TextareaState::new(window, cx)
            .auto_grow(min_rows, max_rows)
            .placeholder(placeholder)
    })
}

/// Creates a full `gpui-component` `EditorState` with Tree-sitter syntax highlighting,
/// line numbers, indent guides, undo/redo, selection, and `cursor_surrounding_lines = 5` (`scrolloff = 5`).
pub fn new_code_editor(
    language: &str,
    placeholder: &str,
    window: &mut Window,
    cx: &mut App,
) -> Entity<EditorState> {
    let lang = language.to_string();
    let placeholder = placeholder.to_string();
    cx.new(|cx| {
        EditorState::new(window, cx)
            .language(lang)
            .line_number(true)
            .indent_guides(true)
            .tab_size(TabSize {
                tab_size: 4,
                hard_tabs: false,
            })
            .cursor_surrounding_lines(Some(5))
            .placeholder(placeholder)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::Rgba;

    fn linearize(channel: f32) -> f32 {
        if channel <= 0.03928 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    }

    fn relative_luminance(rgb: Rgba) -> f32 {
        0.2126 * linearize(rgb.r) + 0.7152 * linearize(rgb.g) + 0.0722 * linearize(rgb.b)
    }

    fn composite_over(fg: Hsla, bg: Hsla) -> Rgba {
        let fg: Rgba = fg.into();
        let bg: Rgba = bg.into();
        let a = fg.a;
        Rgba {
            r: fg.r * a + bg.r * (1.0 - a),
            g: fg.g * a + bg.g * (1.0 - a),
            b: fg.b * a + bg.b * (1.0 - a),
            a: 1.0,
        }
    }

    fn contrast_ratio(fg: Hsla, bg: Hsla, surface: Hsla) -> f32 {
        let bg_rgb = composite_over(bg, surface);
        let fg_rgb = composite_over(fg, bg_rgb.into());
        let l1 = relative_luminance(fg_rgb);
        let l2 = relative_luminance(bg_rgb);
        let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
        (hi + 0.05) / (lo + 0.05)
    }

    #[test]
    fn theme_tokens_reconcile_and_meet_wcag_contrast() {
        let mut theme = Theme::default();
        configure_codestep_midnight_theme(&mut theme);
        theme.tokens = gpui_component::ThemeTokens::from(&theme.colors);

        // Token parity: reconciled token backgrounds must match configured theme.colors
        assert_eq!(
            theme.tokens.button_primary.background,
            theme.colors.button_primary.into()
        );
        assert_eq!(
            theme.tokens.button_secondary.background,
            theme.colors.button_secondary.into()
        );
        assert_eq!(
            theme.tokens.button_success.background,
            theme.colors.button_success.into()
        );
        assert_eq!(
            theme.tokens.button_warning.background,
            theme.colors.button_warning.into()
        );
        assert_eq!(
            theme.tokens.button_info.background,
            theme.colors.button_info.into()
        );
        assert_eq!(
            theme.tokens.button_danger.background,
            theme.colors.button_danger.into()
        );
        assert_eq!(theme.tokens.switch.background, theme.colors.switch.into());
        assert_eq!(
            theme.tokens.switch_thumb.background,
            theme.colors.switch_thumb.into()
        );

        // WCAG AA >= 4.5:1 for all button variants over both BG_WINDOW and BG_CARD
        let button_pairs = [
            (
                "primary",
                theme.colors.button_primary,
                theme.colors.button_primary_foreground,
            ),
            (
                "secondary",
                theme.colors.button_secondary,
                theme.colors.button_secondary_foreground,
            ),
            (
                "success",
                theme.colors.button_success,
                theme.colors.button_success_foreground,
            ),
            (
                "warning",
                theme.colors.button_warning,
                theme.colors.button_warning_foreground,
            ),
            (
                "info",
                theme.colors.button_info,
                theme.colors.button_info_foreground,
            ),
            (
                "danger",
                theme.colors.button_danger,
                theme.colors.button_danger_foreground,
            ),
        ];
        for surface in [hex(palette::BG_WINDOW), hex(palette::BG_CARD)] {
            for (name, bg, fg) in button_pairs {
                let ratio = contrast_ratio(fg, bg, surface);
                assert!(
                    ratio >= 4.5,
                    "button_{name} contrast {ratio:.2}:1 is below WCAG AA (4.5:1)"
                );
            }
            // WCAG non-text >= 3.0:1 for Switch thumb on checked & unchecked tracks
            let checked_ratio =
                contrast_ratio(theme.colors.switch_thumb, theme.colors.primary, surface);
            assert!(
                checked_ratio >= 3.0,
                "checked switch thumb contrast {checked_ratio:.2}:1 is below 3.0:1"
            );
            let unchecked_ratio =
                contrast_ratio(theme.colors.switch_thumb, theme.colors.switch, surface);
            assert!(
                unchecked_ratio >= 3.0,
                "unchecked switch thumb contrast {unchecked_ratio:.2}:1 is below 3.0:1"
            );
        }
    }
}
