use gpui::{App, Bounds, Pixels, Size, px, size};

/// Minimum window dimensions that keep the editor, topbar, and overlays usable.
pub const MIN_WINDOW_SIZE: Size<Pixels> = size(px(640.0), px(520.0));

/// Width below which the right Lore sidebar automatically collapses on resize.
pub const LORE_AUTOCOLLAPSE_WIDTH: f32 = 840.0;
/// Width below which opening one sidebar automatically closes the other.
pub const SINGLE_SIDEBAR_WIDTH: f32 = 960.0;
/// Width below which the left Project sidebar automatically collapses on resize.
pub const PROJECT_AUTOCOLLAPSE_WIDTH: f32 = 1120.0;
pub const EDITOR_MIN_WIDTH: f32 = 320.0;
pub const LORE_MIN_WIDTH: f32 = 180.0;
pub const LORE_MAX_WIDTH: f32 = 420.0;
pub const PREVIEW_MIN_WIDTH: f32 = 260.0;
pub const PREVIEW_MAX_WIDTH: f32 = 560.0;

/// Keep user choices separate from temporary constraints imposed by a tiled window.
#[derive(Default, Clone, Copy)]
pub struct DockPreferences {
    files: Option<bool>,
    notes: Option<bool>,
    files_first: bool,
}

impl DockPreferences {
    pub fn set_files(&mut self, visible: bool) {
        self.files = Some(visible);
        self.files_first = visible;
    }
    pub fn set_notes(&mut self, visible: bool) {
        self.notes = Some(visible);
        self.files_first = !visible;
    }
    pub fn visible(self, width: f32, scale: f32, preview_width: f32) -> (bool, bool) {
        let usable = (width - preview_width) / scale.max(1.);
        // A newly opened preview occupies the side lane in a narrow tile.
        if preview_width > 0. && usable < LORE_AUTOCOLLAPSE_WIDTH {
            return (false, false);
        }
        let files = self.files.unwrap_or(usable >= PROJECT_AUTOCOLLAPSE_WIDTH);
        let notes = self.notes.unwrap_or(usable >= LORE_AUTOCOLLAPSE_WIDTH);
        if files && notes && usable < SINGLE_SIDEBAR_WIDTH {
            return (self.files_first, !self.files_first);
        }
        (files, notes)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScreenTier {
    Compact,
    Standard,
    Large,
}

#[derive(Clone, Copy, Debug)]
pub struct LayoutMetrics {
    pub vp_w: f32,
    pub tier: ScreenTier,
    pub rem_px: f32,
    pub root_pad: f32,
    pub root_gap: f32,
    pub panel_gap: f32,
    pub code_card_pad: f32,
    pub dock_tab_w: f32,
    pub project_sidebar_w: f32,
    pub lore_sidebar_w: f32,
    pub preview_docked_w: f32,
    pub selector_w: f32,
    pub selector_max_h: f32,
    pub tooltip_w: f32,
    pub preview_modal_w: f32,
    pub preview_modal_h: f32,
    pub show_topbar_subtitle: bool,
    pub compact_footer: bool,
}

impl LayoutMetrics {
    pub fn from_viewport(viewport: Size<Pixels>) -> Self {
        let vp_w = f32::from(viewport.width).max(320.0);
        let vp_h = f32::from(viewport.height).max(240.0);

        let tier = if vp_w < 1080.0 || vp_h < 660.0 {
            ScreenTier::Compact
        } else if vp_w >= 1640.0 && vp_h >= 920.0 {
            ScreenTier::Large
        } else {
            ScreenTier::Standard
        };

        let (rem_px, root_pad, root_gap, panel_gap, code_card_pad, dock_tab_w) = match tier {
            ScreenTier::Compact => (14.5, 12.0, 10.0, 8.0, 12.0, 26.0),
            ScreenTier::Standard => (16.0, 18.0, 12.0, 12.0, 16.0, 30.0),
            ScreenTier::Large => (17.0, 24.0, 16.0, 14.0, 20.0, 30.0),
        };

        let project_sidebar_w = (vp_w * 0.165).clamp(184.0, 268.0);
        // Open Book notes at their widest usable size. On compact windows the
        // lanes are mutually exclusive, so no space for Files needs reserving.
        let project_reserve = if vp_w < SINGLE_SIDEBAR_WIDTH {
            0.0
        } else {
            project_sidebar_w
        };
        let lore_sidebar_w =
            (vp_w - root_pad * 2.0 - project_reserve - EDITOR_MIN_WIDTH - panel_gap)
                .clamp(LORE_MIN_WIDTH, LORE_MAX_WIDTH);
        let preview_ideal = match tier {
            ScreenTier::Compact => (vp_w * 0.36).clamp(PREVIEW_MIN_WIDTH, 340.0),
            ScreenTier::Standard => (vp_w * 0.30).clamp(320.0, 440.0),
            ScreenTier::Large => (vp_w * 0.28).clamp(380.0, PREVIEW_MAX_WIDTH),
        };
        let preview_max_fit =
            (vp_w - root_pad * 2.0 - EDITOR_MIN_WIDTH - panel_gap * 2.0).max(PREVIEW_MIN_WIDTH);
        let preview_docked_w = preview_ideal.min(preview_max_fit);

        let max_selector_w = (vp_w - 48.0).max(220.0);
        let selector_w = max_selector_w.min(400.0);
        let max_selector_h = (vp_h - 110.0).max(180.0);
        let selector_max_h = max_selector_h.min(520.0);

        let tooltip_w = (vp_w * 0.34)
            .clamp(240.0, 360.0)
            .min((vp_w - 48.0).max(200.0));

        let modal_max_w = (vp_w - 24.0).max(320.0);
        let preview_modal_w = (vp_w - 48.0).clamp(480.0, 1080.0).min(modal_max_w);
        let modal_max_h = (vp_h - 24.0).max(280.0);
        let preview_modal_h = (vp_h - 48.0).clamp(360.0, 760.0).min(modal_max_h);

        Self {
            vp_w,
            tier,
            rem_px,
            root_pad,
            root_gap,
            panel_gap,
            code_card_pad,
            dock_tab_w,
            project_sidebar_w,
            lore_sidebar_w,
            preview_docked_w,
            selector_w,
            selector_max_h,
            tooltip_w,
            preview_modal_w,
            preview_modal_h,
            show_topbar_subtitle: vp_w >= 1120.0,
            compact_footer: vp_w < 920.0,
        }
    }
}

/// Computes `(err_col_w, line_num_w, total_gutter_w)` scaled proportionally to the editor font size.
pub fn editor_gutter_metrics(code_font_px: f32) -> (f32, f32, f32) {
    let line_num_px = (code_font_px - 2.0).max(10.0);
    let err_col_w = (line_num_px * 1.15).max(14.0);
    let line_num_w = (line_num_px * 2.1).max(26.0);
    // Accounts for row padding + two gaps (8px each) between error icon, line number, and code text.
    let total_gutter_w = err_col_w + line_num_w + 24.0;
    (err_col_w, line_num_w, total_gutter_w)
}

/// Computes a balanced initial window size for the given display's visible area.
pub fn compute_initial_window_size(visible: Option<Size<Pixels>>) -> Size<Pixels> {
    let Some(vis) = visible else {
        return size(px(1280.0), px(780.0));
    };
    let vis_w = f32::from(vis.width);
    let vis_h = f32::from(vis.height);

    let max_w = (vis_w - 32.0).max(f32::from(MIN_WINDOW_SIZE.width));
    let max_h = (vis_h - 32.0).max(f32::from(MIN_WINDOW_SIZE.height));

    let target_w = (vis_w * 0.86).clamp(960.0, 1680.0).min(max_w);
    let target_h = (vis_h * 0.86).clamp(640.0, 1020.0).min(max_h);

    size(px(target_w.round()), px(target_h.round()))
}

/// Returns centered initial window bounds sized proportionally to the primary display.
pub fn initial_window_bounds(cx: &App) -> Bounds<Pixels> {
    let visible = cx.primary_display().map(|d| d.visible_bounds().size);
    let win_size = compute_initial_window_size(visible);
    Bounds::centered(None, win_size, cx)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_resize_preserves_manual_choices_and_restores_auto_panels() {
        let mut dock = DockPreferences::default();
        for (width, expected) in [
            (1900., (true, true)),
            (944., (false, true)),
            (640., (false, false)),
            (1900., (true, true)),
        ] {
            assert_eq!(dock.visible(width, 1., 0.), expected);
        }
        assert_eq!(dock.visible(944., 1., 340.), (false, false));
        assert_eq!(dock.visible(1440., 1.5, 0.), (false, true));
        dock.set_files(true);
        assert_eq!(dock.visible(944., 1., 0.), (true, false));
        dock.set_notes(true);
        assert_eq!(dock.visible(944., 1., 0.), (false, true));
        dock.set_files(false);
        assert_eq!(dock.visible(1900., 1., 0.), (false, true));
        dock.set_notes(false);
        assert_eq!(dock.visible(1900., 1., 0.), (false, false));
    }

    #[test]
    fn metrics_fit_inside_all_common_screen_sizes() {
        let viewports = [
            (640.0, 520.0, ScreenTier::Compact),
            (760.0, 520.0, ScreenTier::Compact),
            (800.0, 600.0, ScreenTier::Compact),
            (1024.0, 640.0, ScreenTier::Compact),
            (1280.0, 720.0, ScreenTier::Standard),
            (1366.0, 768.0, ScreenTier::Standard),
            (1440.0, 900.0, ScreenTier::Standard),
            (1920.0, 1080.0, ScreenTier::Large),
            (2560.0, 1440.0, ScreenTier::Large),
            (3440.0, 1440.0, ScreenTier::Large),
        ];

        for (w, h, expected_tier) in viewports {
            let m = LayoutMetrics::from_viewport(size(px(w), px(h)));
            assert_eq!(m.tier, expected_tier, "viewport {w}x{h}");
            assert!(
                m.preview_modal_w <= w - 24.0,
                "modal width {} overflows {w}",
                m.preview_modal_w
            );
            assert!(
                m.preview_modal_h <= h - 24.0,
                "modal height {} overflows {h}",
                m.preview_modal_h
            );
            assert!(
                m.selector_w <= w - 48.0,
                "selector width {} overflows {w}",
                m.selector_w
            );
            assert!(
                m.selector_max_h <= h - 110.0,
                "selector height {} overflows {h}",
                m.selector_max_h
            );
            assert!(
                m.tooltip_w <= w - 48.0,
                "tooltip width {} overflows {w}",
                m.tooltip_w
            );
        }
    }

    #[test]
    fn book_notes_start_wide_without_squeezing_the_editor() {
        for width in [760.0, 800.0, 959.0, 960.0, 1100.0, 1440.0, 1920.0] {
            let m = LayoutMetrics::from_viewport(size(px(width), px(780.0)));
            let files = if width < SINGLE_SIDEBAR_WIDTH {
                0.0
            } else {
                m.project_sidebar_w
            };
            assert!((LORE_MIN_WIDTH..=LORE_MAX_WIDTH).contains(&m.lore_sidebar_w));
            assert!(m.lore_sidebar_w + files + EDITOR_MIN_WIDTH + m.root_pad * 2.0 <= width);
            if width >= 1100.0 {
                assert_eq!(m.lore_sidebar_w, LORE_MAX_WIDTH);
            }
        }
    }

    #[test]
    fn initial_window_size_fits_display_bounds() {
        let displays = [
            (1280.0, 720.0),
            (1366.0, 768.0),
            (1440.0, 900.0),
            (1920.0, 1080.0),
            (2560.0, 1440.0),
            (3840.0, 2160.0),
        ];

        for (dw, dh) in displays {
            let sz = compute_initial_window_size(Some(size(px(dw), px(dh))));
            let w = f32::from(sz.width);
            let h = f32::from(sz.height);
            assert!(w <= dw - 32.0, "win width {w} exceeds display {dw}");
            assert!(h <= dh - 32.0, "win height {h} exceeds display {dh}");
            assert!(w >= f32::from(MIN_WINDOW_SIZE.width));
            assert!(h >= f32::from(MIN_WINDOW_SIZE.height));
        }
    }

    #[test]
    fn gutter_scales_monotonically_with_font_size() {
        let (e10, n10, t10) = editor_gutter_metrics(10.0);
        let (e14, n14, t14) = editor_gutter_metrics(14.0);
        let (e28, n28, t28) = editor_gutter_metrics(28.0);
        assert!(e10 >= 14.0 && n10 >= 26.0);
        assert!(e14 <= e28 && n14 < n28 && t10 <= t14 && t14 < t28);
    }

    #[test]
    fn docked_preview_width_preserves_editor_min_width() {
        for width in [760.0, 800.0, 959.0, 960.0, 1080.0, 1280.0, 1440.0, 1920.0] {
            let m = LayoutMetrics::from_viewport(size(px(width), px(780.0)));
            assert!((PREVIEW_MIN_WIDTH..=PREVIEW_MAX_WIDTH).contains(&m.preview_docked_w));
            assert!(
                m.preview_docked_w + EDITOR_MIN_WIDTH + m.root_pad * 2.0 + m.panel_gap * 2.0
                    <= width,
                "preview width {} squeezes editor at {width}",
                m.preview_docked_w
            );
        }
    }
}
