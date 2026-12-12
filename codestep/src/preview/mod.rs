pub mod components;
pub mod foundations;
pub mod live_props;
pub mod patterns;
pub mod wgpu_props;
pub mod wgpu_scene;

use crate::workspace_chrome as chrome;
use gpui::{
    Bounds, Context, EventEmitter, FocusHandle, FontWeight, IntoElement, MouseButton, Pixels,
    Render, ScrollHandle, SharedString, Task, UniformListScrollHandle, Window, div, prelude::*, px,
    rgb, rgba,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::scroll::ScrollableElement as _;
use gpui_component::tag::Tag;
use gpui_component::{IconName, Sizable as _};
use live_props::LiveProps;
use std::cell::Cell;
use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;
use wgpu_props::WgpuLiveProps;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PreviewCheckStatus {
    #[default]
    Idle,
    Checking,
    Passed,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewAction {
    ToggleExpand,
    LaunchNativeApp,
    TriggerCheck,
}

#[derive(Clone, Debug, Default)]
pub struct LivePreviewSnapshot {
    pub lesson_id: String,
    pub chapter_idx: usize,
    pub lesson_idx: usize,
    pub lesson_title: String,
    pub lesson_subtitle: String,
    pub active_file: String,
    pub files: BTreeMap<String, String>,
    pub authored_files: BTreeMap<String, String>,
    pub typed_chars: usize,
    pub target_chars: usize,
    pub error_count: usize,
    pub check_status: PreviewCheckStatus,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewViewport {
    Compact,
    Panel,
    Full,
}

impl PreviewViewport {
    fn label(self) -> &'static str {
        match self {
            Self::Compact => "360px",
            Self::Panel => "520px",
            Self::Full => "Full",
        }
    }

    fn next(self) -> Self {
        match self {
            Self::Compact => Self::Panel,
            Self::Panel => Self::Full,
            Self::Full => Self::Compact,
        }
    }

    fn target_width(self) -> Option<f32> {
        match self {
            Self::Compact => Some(360.0),
            Self::Panel => Some(520.0),
            Self::Full => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ToastSeverity {
    Success,
    Warning,
    Error,
}

impl ToastSeverity {
    pub(super) fn color(self, colors: &chrome::AppPalette) -> u32 {
        match self {
            Self::Success => colors.success,
            Self::Warning => colors.warning,
            Self::Error => colors.error,
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct ToastEntry {
    pub id: usize,
    pub severity: ToastSeverity,
    pub message: String,
}

#[derive(Clone, Debug)]
struct PreviewEventEntry {
    seq: usize,
    category: &'static str,
    message: String,
}

impl EventEmitter<PreviewAction> for PreviewView {}

impl Default for PreviewView {
    fn default() -> Self {
        Self::new()
    }
}

pub struct PreviewView {
    app_theme: crate::storage::AppTheme,
    chapter_idx: usize,
    lesson_idx: usize,
    lesson_id: String,
    lesson_title: String,
    lesson_subtitle: String,
    snapshot: LivePreviewSnapshot,
    pub(super) live_props: LiveProps,
    hot_reload_enabled: bool,
    hot_reload_count: usize,
    docked: bool,
    pub(super) show_bounds: bool,
    viewport: PreviewViewport,
    events_open: bool,
    render_count: usize,
    event_seq: usize,
    event_log: VecDeque<PreviewEventEntry>,

    // Foundations (Ch 1–2) state
    pub(super) flex_row_override: Option<bool>,
    pub(super) flex_justify_idx: usize,
    pub(super) show_offline_items: bool,
    pub(super) selected_alert_idx: Option<usize>,
    pub(super) click_count: usize,
    pub(super) store_latency_ms: u32,
    pub(super) store_alert: bool,
    pub(super) emitter_seq: usize,
    pub(super) emitter_events: Vec<String>,
    pub(super) global_alert_idx: usize,
    pub(super) global_sync_on: bool,

    // Components (Ch 3–4) state
    pub(super) badge_variant_idx: usize,
    pub(super) badge_outline: bool,
    pub(super) card_show_footer: bool,
    pub(super) card_items: usize,
    pub(super) toggle_a: bool,
    pub(super) toggle_b: bool,
    pub(super) segmented_idx: usize,
    pub(super) split_selected: usize,
    pub(super) dropdown_open: bool,
    pub(super) dropdown_selected: usize,
    pub(super) popover_open: bool,
    pub(super) popover_anchor_idx: usize,
    pub(super) modal_open: bool,
    pub(super) modal_confirmed: bool,
    pub(super) modal_focus_restored: bool,
    pub(super) toasts: Vec<ToastEntry>,
    next_toast_id: usize,

    // Patterns (Ch 5–8) state
    pub(super) focus_handles: Vec<FocusHandle>,
    pub(super) focused_card_idx: usize,
    pub(super) active_action_log: Vec<String>,
    pub(super) key_context_active: bool,
    pub(super) palette_query: String,
    pub(super) palette_selected: usize,
    pub(super) palette_last_exec: Option<String>,
    pub(super) active_tab_idx: usize,
    pub(super) capture_phase: bool,
    pub(super) radar_sweep_deg: f32,
    pub(super) radar_selected_blip: usize,
    pub(super) sparkline_series: Vec<f32>,
    pub(super) gauge_hover_pct: Option<f32>,
    pub(super) gauge_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    pub(super) anim_playing: bool,
    pub(super) anim_phase: f32,
    pub(super) uniform_scroll: UniformListScrollHandle,
    pub(super) uniform_selected_row: usize,
    pub(super) sticky_scroll: ScrollHandle,
    pub(super) sticky_follow: bool,
    pub(super) sticky_logs: Vec<String>,
    pub(super) last_scroll_y: f32,
    pub(super) async_progress: u8,
    pub(super) async_running: bool,
    pub(super) async_status: String,
    pub(super) async_task: Option<Task<()>>,
    pub(super) search_query: String,
    pub(super) search_gen: usize,
    pub(super) search_status: String,
    pub(super) search_results: Vec<String>,
    pub(super) search_task: Option<Task<()>>,
    pub(super) custom_elem_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    pub(super) custom_elem_width_pct: f32,
    pub(super) multi_win_alert: bool,
    pub(super) multi_win_power: u32,
    pub(super) test_store_ticks: usize,
    pub(super) test_store_alerts: usize,
    pub(super) test_store_status: &'static str,
    pub(super) capstone_filter: usize,
    pub(super) capstone_filter_open: bool,

    // wgpu Graphics & Shader Preview state
    pub(super) wgpu_props: WgpuLiveProps,
    pub(super) wgpu_wireframe: bool,
    pub(super) wgpu_axes: bool,
    pub(super) wgpu_animate: bool,
    pub(super) wgpu_phase: f32,
    pub(super) wgpu_pipeline_open: bool,
    pub(super) wgpu_yaw_deg: f32,
    pub(super) wgpu_pitch_deg: f32,
    pub(super) wgpu_distance: f32,
    pub(super) wgpu_dragging: bool,
    pub(super) wgpu_last_drag_xy: Option<(f32, f32)>,
    pub(super) wgpu_canvas_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    pub(super) wgpu_picked_beacon: Option<usize>,
    pub(super) wgpu_pick_distance: Option<f32>,
    pub(super) wgpu_pick_ray_info: Option<String>,
    pub(super) wgpu_vignette_override: Option<bool>,
    pub(super) wgpu_msaa_mode: u32,
    pub(super) wgpu_scissor_split: bool,
}

impl PreviewView {
    pub fn new() -> Self {
        let mut log = VecDeque::with_capacity(64);
        log.push_back(PreviewEventEntry {
            seq: 1,
            category: "Init",
            message: "GPUI teaching preview ready".to_string(),
        });
        Self {
            app_theme: crate::storage::AppTheme::default(),
            chapter_idx: 0,
            lesson_idx: 0,
            lesson_id: "g1e01".to_string(),
            lesson_title: "Boot Window & First View".to_string(),
            lesson_subtitle: "open_window, Render, and the root view".to_string(),
            snapshot: LivePreviewSnapshot::default(),
            live_props: LiveProps::default(),
            hot_reload_enabled: true,
            hot_reload_count: 0,
            docked: true,
            show_bounds: false,
            viewport: PreviewViewport::Panel,
            events_open: false,
            render_count: 0,
            event_seq: 1,
            event_log: log,

            flex_row_override: None,
            flex_justify_idx: 0,
            show_offline_items: true,
            selected_alert_idx: None,
            click_count: 0,
            store_latency_ms: 101,
            store_alert: false,
            emitter_seq: 0,
            emitter_events: Vec::new(),
            global_alert_idx: 0,
            global_sync_on: true,

            badge_variant_idx: 0,
            badge_outline: true,
            card_show_footer: true,
            card_items: 2,
            toggle_a: true,
            toggle_b: false,
            segmented_idx: 0,
            split_selected: 0,
            dropdown_open: false,
            dropdown_selected: 0,
            popover_open: false,
            popover_anchor_idx: 0,
            modal_open: false,
            modal_confirmed: false,
            modal_focus_restored: false,
            toasts: Vec::new(),
            next_toast_id: 1,

            focus_handles: Vec::new(),
            focused_card_idx: 0,
            active_action_log: Vec::new(),
            key_context_active: true,
            palette_query: String::new(),
            palette_selected: 0,
            palette_last_exec: None,
            active_tab_idx: 0,
            capture_phase: false,
            radar_sweep_deg: 45.0,
            radar_selected_blip: 0,
            sparkline_series: vec![28.0, 42.0, 39.0, 58.0, 64.0, 52.0, 77.0, 84.0, 71.0, 66.0],
            gauge_hover_pct: None,
            gauge_bounds: Rc::new(Cell::new(None)),
            anim_playing: false,
            anim_phase: 0.0,
            uniform_scroll: UniformListScrollHandle::new(),
            uniform_selected_row: 0,
            sticky_scroll: ScrollHandle::new(),
            sticky_follow: true,
            sticky_logs: vec![
                "[04:01] Dashboard started".to_string(),
                "[04:02] API latency stable (101 ms)".to_string(),
                "[04:03] Storage connectivity verified".to_string(),
            ],
            last_scroll_y: 0.0,
            async_progress: 0,
            async_running: false,
            async_status: "Idle — click Start to spawn Task<()>".to_string(),
            async_task: None,
            search_query: String::new(),
            search_gen: 0,
            search_status: "Click a query chip to test debounced cancellation".to_string(),
            search_results: vec!["API gateway".to_string(), "Background queue".to_string()],
            search_task: None,
            custom_elem_bounds: Rc::new(Cell::new(None)),
            custom_elem_width_pct: 0.65,
            multi_win_alert: false,
            multi_win_power: 80,
            test_store_ticks: 0,
            test_store_alerts: 0,
            test_store_status: "Idle",
            capstone_filter: 0,
            capstone_filter_open: false,

            wgpu_props: WgpuLiveProps::default(),
            wgpu_wireframe: false,
            wgpu_axes: false,
            wgpu_animate: false,
            wgpu_phase: 0.0,
            wgpu_pipeline_open: false,
            wgpu_yaw_deg: 32.0,
            wgpu_pitch_deg: 22.0,
            wgpu_distance: 4.8,
            wgpu_dragging: false,
            wgpu_last_drag_xy: None,
            wgpu_canvas_bounds: Rc::new(Cell::new(None)),
            wgpu_picked_beacon: None,
            wgpu_pick_distance: None,
            wgpu_pick_ray_info: None,
            wgpu_vignette_override: None,
            wgpu_msaa_mode: 0,
            wgpu_scissor_split: true,
        }
    }

    pub(crate) fn apply_app_theme(&mut self, preference: crate::storage::AppTheme) {
        self.app_theme = preference;
    }

    fn colors(&self) -> &'static chrome::AppPalette {
        chrome::app_palette(self.app_theme)
    }

    pub fn should_auto_open_live_preview(lesson_id: &str, chapter_idx: usize) -> bool {
        if lesson_id.starts_with('w') {
            chapter_idx >= 1
                || ["w2", "w3", "w4", "w5", "w6", "w7", "w8"]
                    .iter()
                    .any(|prefix| lesson_id.starts_with(prefix))
        } else {
            chapter_idx >= 2
                || ["g3", "g4", "g5", "g6", "g7", "g8"]
                    .iter()
                    .any(|prefix| lesson_id.starts_with(prefix))
        }
    }

    pub fn set_lesson(
        &mut self,
        chapter_idx: usize,
        lesson_idx: usize,
        lesson_id: String,
        lesson_title: String,
        lesson_subtitle: String,
        cx: &mut Context<Self>,
    ) {
        let changed = self.lesson_id != lesson_id
            || self.chapter_idx != chapter_idx
            || self.lesson_idx != lesson_idx;
        self.chapter_idx = chapter_idx;
        self.lesson_idx = lesson_idx;
        self.lesson_id = lesson_id;
        self.lesson_title = lesson_title;
        self.lesson_subtitle = lesson_subtitle;
        if changed {
            self.reset_widget_state();
            self.push_event_no_notify(
                "Lesson",
                format!(
                    "Loaded C{:02}L{:02} ({})",
                    self.chapter_idx + 1,
                    self.lesson_idx + 1,
                    self.lesson_id
                ),
            );
        }
        cx.notify();
    }

    pub fn sync_live_snapshot(&mut self, snapshot: LivePreviewSnapshot, cx: &mut Context<Self>) {
        let lesson_changed = self.lesson_id != snapshot.lesson_id
            || self.chapter_idx != snapshot.chapter_idx
            || self.lesson_idx != snapshot.lesson_idx;
        self.chapter_idx = snapshot.chapter_idx;
        self.lesson_idx = snapshot.lesson_idx;
        self.lesson_id = snapshot.lesson_id.clone();
        self.lesson_title = snapshot.lesson_title.clone();
        self.lesson_subtitle = snapshot.lesson_subtitle.clone();
        self.snapshot = snapshot;
        if lesson_changed {
            self.reset_widget_state();
            self.push_event_no_notify(
                "Lesson",
                format!(
                    "Loaded C{:02}L{:02} ({})",
                    self.chapter_idx + 1,
                    self.lesson_idx + 1,
                    self.lesson_id
                ),
            );
        }

        if !self.hot_reload_enabled {
            cx.notify();
            return;
        }

        if self.is_wgpu_lesson() {
            let next_wgpu = WgpuLiveProps::from_snapshot(&self.snapshot);
            let changed = next_wgpu.signature != self.wgpu_props.signature;
            self.wgpu_props = next_wgpu;
            if changed {
                self.hot_reload_count = self.hot_reload_count.saturating_add(1);
                self.push_event_no_notify(
                    "HotReload",
                    format!(
                        "#{} {} ({} stages, {} bindings)",
                        self.hot_reload_count,
                        self.wgpu_props.status_summary(),
                        self.wgpu_props.effective_stages().len(),
                        self.wgpu_props.effective_bindings().len()
                    ),
                );
            }
        } else {
            let next_props = LiveProps::from_snapshot(&self.snapshot);
            let changed = next_props.signature != self.live_props.signature;
            self.live_props = next_props;
            if changed {
                self.hot_reload_count = self.hot_reload_count.saturating_add(1);
                self.push_event_no_notify(
                    "HotReload",
                    format!(
                        "#{} {} ({} colors, {} tokens)",
                        self.hot_reload_count,
                        self.live_props.status_summary(),
                        self.live_props.colors.len(),
                        self.live_props.spacing.tokens.len()
                    ),
                );
            }
        }
        cx.notify();
    }

    pub fn set_docked(&mut self, docked: bool, cx: &mut Context<Self>) {
        if self.docked != docked {
            self.docked = docked;
            self.push_event_no_notify(
                "Dock",
                if docked {
                    "Docked beside editor"
                } else {
                    "Expanded to modal"
                }
                .to_string(),
            );
            cx.notify();
        }
    }

    pub fn hot_reload_enabled(&self) -> bool {
        self.hot_reload_enabled
    }

    pub fn hot_reload_count(&self) -> usize {
        self.hot_reload_count
    }

    pub(super) fn effective_viewport_width(&self, window: &Window) -> f32 {
        self.viewport
            .target_width()
            .unwrap_or_else(|| f32::from(window.viewport_size().width))
    }

    pub(super) fn push_event(
        &mut self,
        category: &'static str,
        message: impl Into<String>,
        cx: &mut Context<Self>,
    ) {
        self.push_event_no_notify(category, message.into());
        cx.notify();
    }

    fn push_event_no_notify(&mut self, category: &'static str, message: String) {
        self.event_seq = self.event_seq.saturating_add(1);
        if self.event_log.len() >= 60 {
            self.event_log.pop_front();
        }
        self.event_log.push_back(PreviewEventEntry {
            seq: self.event_seq,
            category,
            message,
        });
    }

    pub(super) fn push_toast(
        &mut self,
        severity: ToastSeverity,
        message: impl Into<String>,
        cx: &mut Context<Self>,
    ) {
        let id = self.next_toast_id;
        self.next_toast_id += 1;
        let msg = message.into();
        self.toasts.push(ToastEntry {
            id,
            severity,
            message: msg.clone(),
        });
        if self.toasts.len() > 6 {
            self.toasts.remove(0);
        }
        self.push_event("Toast", format!("#{id} {msg}"), cx);
    }

    fn reset_widget_state(&mut self) {
        self.flex_row_override = None;
        self.flex_justify_idx = 0;
        self.show_offline_items = true;
        self.selected_alert_idx = None;
        self.click_count = 0;
        self.store_latency_ms = 101;
        self.store_alert = false;
        self.emitter_seq = 0;
        self.emitter_events.clear();
        self.global_alert_idx = 0;
        self.global_sync_on = true;
        self.badge_variant_idx = 0;
        self.badge_outline = true;
        self.card_show_footer = true;
        self.card_items = 2;
        self.toggle_a = true;
        self.toggle_b = false;
        self.segmented_idx = 0;
        self.split_selected = 0;
        self.dropdown_open = false;
        self.dropdown_selected = 0;
        self.popover_open = false;
        self.popover_anchor_idx = 0;
        self.modal_open = false;
        self.modal_confirmed = false;
        self.modal_focus_restored = false;
        self.toasts.clear();
        self.focused_card_idx = 0;
        self.active_action_log.clear();
        self.palette_query.clear();
        self.palette_selected = 0;
        self.palette_last_exec = None;
        self.active_tab_idx = 0;
        self.capture_phase = false;
        self.radar_sweep_deg = 45.0;
        self.radar_selected_blip = 0;
        self.sparkline_series = vec![28.0, 42.0, 39.0, 58.0, 64.0, 52.0, 77.0, 84.0, 71.0, 66.0];
        self.gauge_hover_pct = None;
        self.anim_playing = false;
        self.anim_phase = 0.0;
        self.uniform_selected_row = 0;
        self.sticky_follow = true;
        self.async_progress = 0;
        self.async_running = false;
        self.async_status = "Idle — click Start to spawn Task<()>".to_string();
        self.async_task = None;
        self.search_query.clear();
        self.search_gen = 0;
        self.search_status = "Click a query chip to test debounced cancellation".to_string();
        self.search_task = None;
        self.custom_elem_width_pct = 0.65;
        self.multi_win_alert = false;
        self.multi_win_power = 80;
        self.test_store_ticks = 0;
        self.test_store_alerts = 0;
        self.test_store_status = "Idle";
        self.capstone_filter = 0;
        self.capstone_filter_open = false;

        self.wgpu_wireframe = false;
        self.wgpu_axes = false;
        self.wgpu_animate = false;
        self.wgpu_phase = 0.0;
        self.wgpu_pipeline_open = false;
        self.wgpu_yaw_deg = 32.0;
        self.wgpu_pitch_deg = 22.0;
        self.wgpu_distance = 4.8;
        self.wgpu_dragging = false;
        self.wgpu_last_drag_xy = None;
        self.wgpu_picked_beacon = None;
        self.wgpu_pick_distance = None;
        self.wgpu_pick_ray_info = None;
        self.wgpu_vignette_override = None;
        self.wgpu_msaa_mode = 0;
        self.wgpu_scissor_split = true;
    }

    fn resolved_lesson_key(&self) -> String {
        resolve_lesson_key(&self.lesson_id, self.chapter_idx, self.lesson_idx)
    }

    fn render_toolbar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let is_wgpu = self.is_wgpu_lesson();
        let live_label = if self.hot_reload_enabled {
            let kind = if is_wgpu { "CONCEPT" } else { "LIVE" };
            format!("{kind} · #{}", self.hot_reload_count())
        } else {
            format!("PAUSED · #{}", self.hot_reload_count())
        };

        let left_tools = if is_wgpu {
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_1()
                .child(
                    Button::new("preview-live-toggle")
                        .rounded(px(0.0))
                        .small()
                        .when(self.hot_reload_enabled, |b| b.primary())
                        .when(!self.hot_reload_enabled, |b| b.secondary())
                        .label(live_label)
                        .tooltip(
                            "Sync the concept preview to source; this does not execute shaders",
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.hot_reload_enabled = !this.hot_reload_enabled;
                            if this.hot_reload_enabled {
                                if this.is_wgpu_lesson() {
                                    this.wgpu_props = WgpuLiveProps::from_snapshot(&this.snapshot);
                                } else {
                                    this.live_props = LiveProps::from_snapshot(&this.snapshot);
                                }
                            }
                            this.push_event(
                                "HotReload",
                                if this.hot_reload_enabled {
                                    "Resumed live buffer sync"
                                } else {
                                    "Paused live buffer sync"
                                },
                                cx,
                            );
                        })),
                )
                .child(
                    Button::new("wgpu-wireframe-toggle")
                        .rounded(px(0.0))
                        .small()
                        .when(self.wgpu_wireframe, |b| b.primary())
                        .when(!self.wgpu_wireframe, |b| b.secondary())
                        .icon(IconName::Frame)
                        .label("Wireframe")
                        .tooltip("Toggle wireframe edge overlay")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.wgpu_wireframe = !this.wgpu_wireframe;
                            this.push_event(
                                "Wireframe",
                                format!("Wireframe = {}", this.wgpu_wireframe),
                                cx,
                            );
                        })),
                )
                .child(
                    Button::new("wgpu-axes-toggle")
                        .rounded(px(0.0))
                        .small()
                        .when(self.wgpu_axes, |b| b.primary())
                        .when(!self.wgpu_axes, |b| b.secondary())
                        .icon(IconName::LayoutDashboard)
                        .label("Axes")
                        .tooltip("Toggle XYZ & surface normals gizmo")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.wgpu_axes = !this.wgpu_axes;
                            this.push_event("Axes", format!("Axes gizmo = {}", this.wgpu_axes), cx);
                        })),
                )
                .child(
                    Button::new("wgpu-animate-toggle")
                        .rounded(px(0.0))
                        .small()
                        .when(self.wgpu_animate, |b| b.primary())
                        .when(!self.wgpu_animate, |b| b.secondary())
                        .icon(if self.wgpu_animate {
                            IconName::Pause
                        } else {
                            IconName::Play
                        })
                        .label("Animate")
                        .tooltip("Toggle frame-synced animation loop")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.wgpu_animate = !this.wgpu_animate;
                            this.push_event(
                                "Animate",
                                if this.wgpu_animate {
                                    "Started render animation loop"
                                } else {
                                    "Paused render animation loop"
                                },
                                cx,
                            );
                        })),
                )
                .child(
                    Button::new("wgpu-pipeline-toggle")
                        .rounded(px(0.0))
                        .small()
                        .when(self.wgpu_pipeline_open, |b| b.primary())
                        .when(!self.wgpu_pipeline_open, |b| b.secondary())
                        .icon(IconName::SquareTerminal)
                        .label("Pipeline")
                        .tooltip("Toggle GPU pipeline, stages, and uniform inspector")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.wgpu_pipeline_open = !this.wgpu_pipeline_open;
                            cx.notify();
                        })),
                )
        } else {
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_1()
                .child(
                    Button::new("preview-live-toggle")
                        .rounded(px(0.0))
                        .small()
                        .when(self.hot_reload_enabled, |b| b.primary())
                        .when(!self.hot_reload_enabled, |b| b.secondary())
                        .label(live_label)
                        .tooltip("Toggle teaching preview and guided native restart")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.hot_reload_enabled = !this.hot_reload_enabled;
                            if this.hot_reload_enabled {
                                this.live_props = LiveProps::from_snapshot(&this.snapshot);
                            }
                            this.push_event(
                                "HotReload",
                                if this.hot_reload_enabled {
                                    "Resumed live buffer sync"
                                } else {
                                    "Paused live buffer sync"
                                },
                                cx,
                            );
                        })),
                )
                .child(
                    Button::new("preview-bounds-toggle")
                        .rounded(px(0.0))
                        .small()
                        .when(self.show_bounds, |b| b.primary())
                        .when(!self.show_bounds, |b| b.secondary())
                        .icon(IconName::Frame)
                        .label("Bounds")
                        .tooltip("Toggle layout bounds & spacing badges")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.show_bounds = !this.show_bounds;
                            this.push_event(
                                "Bounds",
                                format!("Bounds overlay = {}", this.show_bounds),
                                cx,
                            );
                        })),
                )
                .child(
                    Button::new("preview-viewport-cycle")
                        .rounded(px(0.0))
                        .secondary()
                        .small()
                        .icon(IconName::LayoutDashboard)
                        .label(self.viewport.label())
                        .tooltip("Switch viewport density (360px / 520px / Full)")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.viewport = this.viewport.next();
                            this.push_event(
                                "Viewport",
                                format!("Density -> {}", this.viewport.label()),
                                cx,
                            );
                        })),
                )
                .child(
                    Button::new("preview-events-toggle")
                        .rounded(px(0.0))
                        .small()
                        .when(self.events_open, |b| b.primary())
                        .when(!self.events_open, |b| b.secondary())
                        .icon(IconName::SquareTerminal)
                        .label(format!("Events ({})", self.event_log.len()))
                        .tooltip("Toggle live GPUI Event & Render Log")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.events_open = !this.events_open;
                            cx.notify();
                        })),
                )
        };

        div()
            .flex_shrink_0()
            .pb_2()
            .border_b_1()
            .border_color(rgb(colors.line))
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_1()
                    .child(left_tools)
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_1()
                            .child(
                                Button::new("preview-reset-state")
                                    .rounded(px(0.0))
                                    .ghost()
                                    .small()
                                    .icon(IconName::RotateCw)
                                    .label("Reset")
                                    .tooltip("Reset interactive preview state")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.reset_widget_state();
                                        this.push_event("Reset", "Reset preview widget state", cx);
                                    })),
                            )
                            .child(
                                Button::new("preview-run-native-app")
                                    .rounded(px(0.0))
                                    .secondary()
                                    .small()
                                    .icon(IconName::Play)
                                    .label("Run App")
                                    .tooltip(if is_wgpu {
                                        "Compile & launch native wgpu window"
                                    } else {
                                        "Compile & launch native GPUI window"
                                    })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.push_event(
                                            "Action",
                                            "Emit PreviewAction::LaunchNativeApp",
                                            cx,
                                        );
                                        cx.emit(PreviewAction::LaunchNativeApp);
                                    })),
                            )
                            .child(
                                Button::new("preview-expand-toggle")
                                    .rounded(px(0.0))
                                    .secondary()
                                    .small()
                                    .icon(if self.docked {
                                        IconName::Maximize
                                    } else {
                                        IconName::Minimize
                                    })
                                    .label(if self.docked { "Expand" } else { "Dock" })
                                    .tooltip(if self.docked {
                                        "Expand preview into modal"
                                    } else {
                                        "Dock preview beside editor"
                                    })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.push_event(
                                            "Action",
                                            "Emit PreviewAction::ToggleExpand",
                                            cx,
                                        );
                                        cx.emit(PreviewAction::ToggleExpand);
                                    })),
                            ),
                    ),
            )
            .when(is_wgpu, |toolbar| {
                toolbar.child(
                    div()
                        .text_xs()
                        .text_color(rgb(colors.muted))
                        .child("Concept preview only. Run App opens the real wgpu window."),
                )
            })
            .child(self.render_status_strip(cx))
    }

    fn render_status_strip(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let is_wgpu = self.is_wgpu_lesson();
        let has_syntax_issues = if is_wgpu {
            self.wgpu_props.has_syntax_issues
        } else {
            self.live_props.has_syntax_issues
        };
        let summary = if is_wgpu {
            self.wgpu_props.status_summary()
        } else {
            self.live_props.status_summary()
        };
        let check_tag = match self.snapshot.check_status {
            PreviewCheckStatus::Passed => Tag::success().outline().small().child("Check: Passed"),
            PreviewCheckStatus::Checking => Tag::warning().outline().small().child("Checking..."),
            PreviewCheckStatus::Failed => Tag::danger().outline().small().child("Check: Failed"),
            PreviewCheckStatus::Idle => Tag::secondary().outline().small().child("Check: Idle"),
        };

        div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .min_w_0()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(colors.accent))
                            .child(format!(
                                "C{:02}L{:02} · {}",
                                self.chapter_idx + 1,
                                self.lesson_idx + 1,
                                self.lesson_title
                            )),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(if has_syntax_issues {
                                rgb(colors.warning)
                            } else {
                                rgb(colors.muted)
                            })
                            .truncate()
                            .child(summary),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(colors.muted))
                            .child(format!("renders: {}", self.render_count)),
                    )
                    .child(
                        div()
                            .id("preview-check-trigger")
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    this.push_event(
                                        "Action",
                                        "Emit PreviewAction::TriggerCheck",
                                        cx,
                                    );
                                    cx.emit(PreviewAction::TriggerCheck);
                                }),
                            )
                            .child(check_tag),
                    ),
            )
    }

    fn render_events_drawer(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        div()
            .flex_shrink_0()
            .h(px(130.0))
            .p_2()
            .rounded_sm()
            .bg(rgb(colors.panel))
            .border_1()
            .border_color(rgb(colors.line))
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pb_1()
                    .border_b_1()
                    .border_color(rgb(colors.line))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(colors.info))
                            .child(format!(
                                "GPUI EVENT & RENDER LOG · renders={}",
                                self.render_count
                            )),
                    )
                    .child(
                        Button::new("preview-events-clear")
                            .rounded(px(0.0))
                            .ghost()
                            .xsmall()
                            .label("Clear")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.event_log.clear();
                                cx.notify();
                            })),
                    ),
            )
            .child(
                div()
                    .id("preview-events-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scrollbar()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .children(self.event_log.iter().rev().map(|ev| {
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_xs()
                            .child(
                                div()
                                    .text_color(rgb(colors.muted))
                                    .child(format!("#{:03}", ev.seq)),
                            )
                            .child(
                                div()
                                    .text_color(rgb(colors.accent))
                                    .child(format!("[{}]", ev.category)),
                            )
                            .child(
                                div()
                                    .text_color(rgb(colors.text))
                                    .truncate()
                                    .child(ev.message.clone()),
                            )
                    })),
            )
    }
}

impl Render for PreviewView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        self.render_count = self.render_count.saturating_add(1);
        let lesson_key = self.resolved_lesson_key();
        let is_wgpu = lesson_key.starts_with('w');
        let stage_body = if is_wgpu {
            self.render_wgpu_scene(&lesson_key, window, cx)
        } else if lesson_key.starts_with("g1") || lesson_key.starts_with("g2") {
            self.render_foundations(&lesson_key, cx)
        } else if lesson_key.starts_with("g3") || lesson_key.starts_with("g4") {
            self.render_components(&lesson_key, window, cx)
        } else {
            self.render_patterns(&lesson_key, window, cx)
        };

        let target_w = if is_wgpu {
            None
        } else {
            self.viewport.target_width()
        };

        div()
            .relative()
            .size_full()
            .min_h_0()
            .min_w_0()
            .p_3()
            .bg(rgb(colors.canvas))
            .border_1()
            .border_color(rgb(colors.line))
            .flex()
            .flex_col()
            .gap_3()
            .child(self.render_toolbar(cx))
            .child(
                div()
                    .id("preview-stage-scroll")
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .overflow_y_scrollbar()
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(
                        div()
                            .when_some(target_w, |el, w| el.w(px(w)).max_w_full())
                            .when(target_w.is_none(), |el| el.w_full())
                            .flex()
                            .flex_col()
                            .gap_2()
                            .when(
                                !is_wgpu
                                    && self.show_bounds
                                    && !self.live_props.spacing.tokens.is_empty(),
                                |el| {
                                    el.child(bounds_badge(
                                        colors,
                                        format!(
                                            "Live tokens: {}",
                                            self.live_props.spacing.tokens.join(" · ")
                                        ),
                                    ))
                                },
                            )
                            .child(stage_body),
                    ),
            )
            .when(!is_wgpu && self.events_open, |el| {
                el.child(self.render_events_drawer(cx))
            })
            .when(is_wgpu && self.wgpu_pipeline_open, |el| {
                el.child(self.render_wgpu_pipeline_drawer(cx))
            })
    }
}

pub(super) fn section_header(
    colors: &chrome::AppPalette,
    title: impl Into<SharedString>,
    meta: impl Into<SharedString>,
    accent: u32,
) -> impl IntoElement {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_2()
        .pb_1()
        .border_b_1()
        .border_color(rgba((accent << 8) | 0x33))
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(accent))
                .child(title.into()),
        )
        .child(
            div()
                .text_xs()
                .text_color(rgb(colors.muted))
                .child(meta.into()),
        )
}

pub(super) fn bounds_badge(
    colors: &chrome::AppPalette,
    text: impl Into<SharedString>,
) -> impl IntoElement {
    div()
        .px_2()
        .py(px(1.0))
        .rounded_sm()
        .bg(rgba((colors.info << 8) | 0x1A))
        .border_1()
        .border_dashed()
        .border_color(rgb(colors.info))
        .text_xs()
        .text_color(rgb(colors.info))
        .child(text.into())
}

fn resolve_lesson_key(lesson_id: &str, chapter_idx: usize, lesson_idx: usize) -> String {
    if lesson_id.len() == 5
        && (lesson_id.starts_with('g') || lesson_id.starts_with('w'))
        && lesson_id.as_bytes()[1].is_ascii_digit()
        && lesson_id.as_bytes()[2] == b'e'
    {
        return lesson_id.to_string();
    }
    let ch = (chapter_idx + 1).clamp(1, 8);
    let ls = (lesson_idx + 1).clamp(1, 4);
    format!("g{ch}e{ls:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_open_triggers_on_chapter_3_plus_or_g3_to_g8_ids() {
        assert!(!PreviewView::should_auto_open_live_preview("g1e01", 0));
        assert!(!PreviewView::should_auto_open_live_preview("g2e04", 1));
        assert!(PreviewView::should_auto_open_live_preview("g3e01", 2));
        assert!(PreviewView::should_auto_open_live_preview("g3e01", 0));
        assert!(PreviewView::should_auto_open_live_preview("g8e04", 7));
        assert!(PreviewView::should_auto_open_live_preview("custom_03", 2));
    }

    #[test]
    fn auto_open_triggers_for_wgpu_chapter_2_plus() {
        assert!(!PreviewView::should_auto_open_live_preview("w1e01", 0));
        assert!(!PreviewView::should_auto_open_live_preview("w1e04", 0));
        assert!(PreviewView::should_auto_open_live_preview("w2e01", 1));
        assert!(PreviewView::should_auto_open_live_preview("w2e01", 0));
        assert!(PreviewView::should_auto_open_live_preview("w8e04", 7));
    }

    #[test]
    fn resolve_lesson_key_falls_back_by_chapter_and_lesson_index() {
        assert_eq!(resolve_lesson_key("g4e02", 0, 0), "g4e02");
        assert_eq!(resolve_lesson_key("w5e03", 0, 0), "w5e03");
        assert_eq!(resolve_lesson_key("custom_lesson", 2, 1), "g3e02");
        assert_eq!(resolve_lesson_key("s1e01", 0, 0), "g1e01");
    }

    #[test]
    fn preview_view_initial_hot_reload_state() {
        let view = PreviewView::new();
        assert!(view.hot_reload_enabled());
        assert_eq!(view.hot_reload_count(), 0);
    }
}
