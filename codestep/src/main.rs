#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

pub(crate) use codestep::{
    courses, curriculum, diff, layout, lore, sandbox, storage, syntax, typing,
};
mod bottom_pane;
mod challenge;
mod data_types_progress;
#[cfg(feature = "desktop-smoke")]
mod desktop_smoke;
mod home;
mod keyboard_notes;
mod lesson_illustration;
mod pacing_progress;
mod preview;
mod project_export;
mod reader;
mod rust_setup;
mod selection;
mod settings;
mod shortcuts;
mod sidebar;
mod terminal;
mod topbar;
mod tutor;
mod vim_edit;
mod workspace_chrome;
mod zoom;

use courses::{
    CourseSummary, bundled_course, delete_installed_course, download_course, fetch_catalog,
    list_installed_courses,
};
use curriculum::*;
use diff::{FileDiffStatus, diff_file_statuses, parse_lesson_file_with_diff};
use gpui::{
    Animation, AnimationExt as _, App, Context, DispatchPhase, Entity, FocusHandle, Focusable as _,
    FontWeight, ImageSource, KeyDownEvent, MouseButton, ScrollEvent, ScrollHandle, SharedString,
    StyleRefinement, Task, TitlebarOptions, Window, WindowBounds, WindowOptions, canvas, deferred,
    div, point, prelude::*, px, rgb, rgba,
};
use gpui_component::alert::Alert;
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::input::{Editor, EditorState};
use gpui_component::scroll::ScrollableElement as _;
use gpui_component::tag::Tag;
use gpui_component::text::{MarkdownExtensions, TextView};
use gpui_component::{IconName, Root, Sizable as _, WindowExt as _, h_resizable, resizable_panel};
use gpui_platform::application;
use layout::{
    EDITOR_MIN_WIDTH, LORE_MIN_WIDTH, LayoutMetrics, MIN_WINDOW_SIZE, PREVIEW_MAX_WIDTH,
    PREVIEW_MIN_WIDTH, ScreenTier, editor_gutter_metrics, initial_window_bounds,
};
use preview::{LivePreviewSnapshot, PreviewAction, PreviewCheckStatus, PreviewView};
use selection::{Cell, CodeSelection};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use storage::{CourseProgress, SavedProgress, load_progress_with_warning, save_progress};
use typing::TypingSession;
use workspace_chrome as chrome;

const CATALOG_REFRESH_INTERVAL: Duration = Duration::from_secs(30 * 60);
const CATALOG_REFRESH_BUSY_RETRY: Duration = Duration::from_secs(30);

fn next_catalog_refresh_wait(
    interval: Duration,
    since_last_attempt: Option<Duration>,
    request_in_flight: bool,
) -> Option<Duration> {
    if let Some(elapsed) = since_last_attempt
        && elapsed < interval
    {
        // A manual refresh can satisfy the scheduled check.
        return Some(interval - elapsed);
    }
    request_in_flight.then_some(CATALOG_REFRESH_BUSY_RETRY)
}

#[derive(Clone, Copy)]
enum CatalogRefresh {
    Foreground,
    Background,
}

impl CatalogRefresh {
    fn begins<T>(self, visible_error: &mut Option<T>) {
        if matches!(self, Self::Foreground) {
            *visible_error = None;
        }
    }

    fn failed<T>(self, visible_error: &mut Option<T>, error: T) {
        if matches!(self, Self::Foreground) {
            // A user operation may have reported a more useful error in the meantime.
            visible_error.get_or_insert(error);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum AppScreen {
    Home,
    Workspace,
}

#[derive(Clone, Copy)]
struct CheckpointRail {
    pulse: Option<usize>,
}

pub(crate) struct CodeStepApp {
    pub(crate) screen: AppScreen,
    settings_open: bool,
    rust_setup: rust_setup::SetupState,
    pub(crate) installed_courses: Vec<CourseBundle>,
    pub(crate) remote_catalog: Vec<CourseSummary>,
    pub(crate) catalog_loading: bool,
    pub(crate) catalog_error: Option<SharedString>,
    progress_warning: Option<SharedString>,
    pub(crate) downloading_slugs: HashSet<String>,
    pub(crate) active_course: Option<CourseBundle>,
    pub(crate) all_progress: SavedProgress,
    pub(crate) focus_handle: FocusHandle,
    focused_once: bool,
    pub(crate) selected_chapter: usize,
    pub(crate) selected_lesson: usize,
    pub(crate) selector_open: bool,
    lesson_browser: topbar::LessonBrowser,
    pub(crate) expanded_chapter: Option<usize>,
    pub(crate) sidebar_open: bool,
    pub(crate) lore_open: bool,
    pub(crate) preview_view: Entity<PreviewView>,
    pub(crate) preview_open: bool,
    pub(crate) preview_docked: bool,
    preview_check_status: PreviewCheckStatus,
    pub(crate) gpui_app_child: Option<sandbox::ManagedAppChild>,
    gpui_app_launching: bool,
    gpui_app_generation: u64,
    gpui_app_cancel: Option<Arc<AtomicBool>>,
    gpui_app_task: Option<Task<()>>,
    gpui_app_monitor_task: Option<Task<()>>,
    hot_reload_task: Option<Task<()>>,
    pending_trigger_run: bool,
    _preview_subscription: gpui::Subscription,
    pub(crate) terminal_open: bool,
    bottom_pane_resize: Option<bottom_pane::PaneResize>,
    pub(crate) terminal_running: bool,
    challenge_running_mode: Option<sandbox::guessing_game::CheckMode>,
    challenge_formatting: bool,
    challenge_feedback_mode: Option<sandbox::guessing_game::CheckMode>,
    run_generation: u64,
    tutor_run: tutor::Run,
    tutor_feedback: tutor::CheckpointFeedback,
    checkpoint_pause: tutor::CheckpointPause,
    checkpoint_focus: FocusHandle,
    book_full: bool,
    workshop: lesson_illustration::Workshop,
    recall_choice: Option<usize>,
    recall_folded: bool,
    reading_page: Option<usize>,
    book_search: reader::Search,
    branch_index: usize,
    trace_step: usize,
    run_task: Option<Task<()>>,
    run_lock: Arc<Mutex<()>>,
    run_cancel: Option<Arc<AtomicBool>>,
    catalog_task: Option<Task<()>>,
    _catalog_refresh_task: Option<Task<()>>,
    last_catalog_attempt: Option<Instant>,
    download_tasks: HashMap<String, Task<()>>,
    course_progress_cache: HashMap<String, (usize, usize)>,
    lesson_matched_cache: HashMap<String, usize>,
    pub(crate) terminal_status: SharedString,
    pub(crate) terminal_output: SharedString,
    pub(crate) terminal_view: Option<Entity<gpui_terminal::TerminalView>>,
    pub(crate) terminal_scroll: ScrollHandle,
    pub(crate) terminal_focus: FocusHandle,
    pub(crate) live_terminal: Option<sandbox::terminal::LessonTerminal>,
    pub(crate) compiler_error_lines: HashSet<usize>,
    pub(crate) compiler_error_map: BTreeMap<String, Vec<usize>>,
    pub(crate) active_typing_file: String,
    pub(crate) file_sessions: BTreeMap<String, TypingSession>,
    saved_files_by_lesson: HashMap<String, BTreeMap<String, String>>,
    lesson_target_lens: HashMap<String, usize>,
    hovered_note: Option<(usize, u32)>,
    pub(crate) collapsed_dirs: HashSet<String>,
    pub(crate) viewing_file: Option<String>,
    readonly_editor: Option<Entity<EditorState>>,
    code_selection: CodeSelection,
    cargo_lock_snapshots: HashMap<String, sandbox::CargoLockSnapshot>,
    challenge: challenge::ChallengeView,
    code_font_px: f32,
    app_zoom_percent: u16,
    zoom_wheel: zoom::Wheel,
    code_font_family: &'static str,
    code_scroll: ScrollHandle,
    pub(crate) pending_scroll_sync: bool,
    pending_terminal_scroll: bool,
    dock: layout::DockPreferences,
}

fn build_lesson_sessions(
    course: &CourseBundle,
    ch_idx: usize,
    l_idx: usize,
    saved_files: Option<&BTreeMap<String, String>>,
    legacy_saved: Option<&str>,
) -> (BTreeMap<String, TypingSession>, String) {
    let lesson = &course.chapters[ch_idx].lessons[l_idx];
    let curr_files = lesson.resolved_files();
    let prev_files = course.previous_lesson_files(ch_idx, l_idx);
    let statuses = diff_file_statuses(&prev_files, &curr_files, lesson.blank_slate);
    let mut sessions = BTreeMap::new();

    for (path, curr_src) in &curr_files {
        let status = statuses.get(path).copied().unwrap_or(FileDiffStatus::Added);
        let is_typable = matches!(status, FileDiffStatus::Added | FileDiffStatus::Modified)
            || path == &lesson.active_file
            || curr_files.len() == 1;
        if !is_typable {
            continue;
        }
        let prev_src = if lesson.blank_slate || prev_files.is_empty() {
            None
        } else {
            prev_files.get(path).map(String::as_str)
        };
        // Diff just to determine what needs typing. Render the current file, not a patch.
        let specs = parse_lesson_file_with_diff(prev_src, curr_src)
            .into_iter()
            .filter(|line| !line.is_removed())
            .collect();
        let mut session = if course.language.eq_ignore_ascii_case("rust") && path.ends_with(".rs") {
            TypingSession::new_guided_rust(specs)
        } else {
            TypingSession::new(specs)
        };
        let saved = saved_files
            .and_then(|files| files.get(path))
            .map(String::as_str)
            .or_else(|| {
                (path == &lesson.active_file)
                    .then_some(legacy_saved)
                    .flatten()
            });
        if let Some(saved) = saved {
            let migrated = migrate_starter_progress(course, lesson, path, saved, &session);
            session.restore(&migrated);
        }
        sessions.insert(path.clone(), session);
    }

    let active_typing_file = if sessions.contains_key(&lesson.active_file) {
        lesson.active_file.clone()
    } else {
        sessions
            .keys()
            .next()
            .cloned()
            .unwrap_or_else(|| lesson.active_file.clone())
    };
    (sessions, active_typing_file)
}

/// Versions through 8 stored one buffer per line of the entire starter
/// program. Version 9 keeps the function and only asks for its print line.
fn migrate_starter_progress<'a>(
    course: &CourseBundle,
    lesson: &LessonData,
    path: &str,
    saved: &'a str,
    session: &TypingSession,
) -> std::borrow::Cow<'a, str> {
    if course.slug != "rust-the-book"
        || course.version < 9
        || !matches!(lesson.id.as_str(), "rb_c1e02" | "rb_s2g00")
        || path != "src/main.rs"
        || !saved.contains('\n')
        || saved.trim_start().starts_with("println!")
    {
        return saved.into();
    }
    let Some(target) = session
        .lines
        .iter()
        .zip(&session.target_lines)
        .find_map(|(line, text)| {
            (line.is_editable() && !text.trim().is_empty()).then_some(text.as_str())
        })
    else {
        return saved.into();
    };
    if saved.trim_end() == "fn main() {\n    println!(\"Hello, world!\");\n}" {
        return target.to_owned().into();
    }
    let previous_print = saved.lines().nth(1).unwrap_or_default();
    target
        .chars()
        .zip(previous_print.chars())
        .take_while(|(new, old)| new == old)
        .map(|(ch, _)| ch)
        .collect::<String>()
        .into()
}

fn serialize_lesson_sessions(
    sessions: &BTreeMap<String, TypingSession>,
) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for (path, session) in sessions {
        let s = session.serialize_progress();
        if !s.is_empty() {
            out.insert(path.clone(), s);
        }
    }
    out
}

fn aggregate_sessions_stats(
    sessions: &BTreeMap<String, TypingSession>,
) -> (usize, usize, usize, usize, usize, bool) {
    let mut typed_total = 0usize;
    let mut target_total = 0usize;
    let mut matched_total = 0usize;
    let mut errors = 0usize;
    let mut all_complete = true;
    let mut any_editable = false;

    for session in sessions.values() {
        let st = session.stats();
        if st.target_chars > 0 {
            any_editable = true;
            if !st.is_complete {
                all_complete = false;
            }
        }
        typed_total += st.typed_chars;
        target_total += st.target_chars;
        matched_total += st.matched_chars;
        errors += st.error_count;
    }

    let accuracy = (typed_total.saturating_sub(errors) * 100)
        .checked_div(typed_total)
        .unwrap_or(100);
    let done = any_editable && all_complete;
    (
        typed_total.min(target_total),
        target_total,
        matched_total,
        errors,
        accuracy,
        done,
    )
}

impl Drop for CodeStepApp {
    fn drop(&mut self) {
        self.stop_gpui_app();
        self.cancel_active_run();
    }
}

impl CodeStepApp {
    fn new(cx: &mut Context<Self>) -> Self {
        let (all_progress, load_warning) = load_progress_with_warning();
        let code_font_family = chrome::workspace_font(cx);
        chrome::apply_learner_theme(cx, code_font_family, all_progress.app_theme());
        let installed_courses = list_installed_courses();
        let app_zoom_percent = zoom::clamp(all_progress.app_zoom_percent.unwrap_or(zoom::DEFAULT));
        let code_font_px = if all_progress.code_font_px >= 10.0 && all_progress.code_font_px <= 32.0
        {
            all_progress.code_font_px
        } else {
            14.0
        };
        let preview_view = cx.new(|_| {
            let mut preview = PreviewView::new();
            preview.apply_app_theme(all_progress.app_theme());
            preview
        });
        let preview_subscription = cx.subscribe(
            &preview_view,
            |this, _, action: &PreviewAction, cx| match action {
                PreviewAction::ToggleExpand => {
                    if this
                        .active_course
                        .as_ref()
                        .is_some_and(|c| c.runner_kind.supports_live_preview())
                    {
                        if this.preview_open {
                            this.preview_open = false;
                            this.preview_docked = true;
                        } else {
                            this.preview_open = true;
                        }
                        this.sync_preview_dock_state(cx);
                        this.sync_live_preview(cx);
                        this.pending_scroll_sync = true;
                        cx.notify();
                    }
                }
                PreviewAction::LaunchNativeApp => {
                    this.launch_native_gpui_app(cx);
                }
                PreviewAction::TriggerCheck => {
                    this.pending_trigger_run = true;
                    cx.notify();
                }
            },
        );
        let course_progress_cache: HashMap<String, (usize, usize)> = installed_courses
            .iter()
            .map(|c| {
                (
                    c.slug.clone(),
                    Self::compute_course_progress(c, &all_progress),
                )
            })
            .collect();

        let mut app = Self {
            screen: AppScreen::Home,
            settings_open: false,
            rust_setup: rust_setup::SetupState::default(),
            installed_courses,
            remote_catalog: Vec::new(),
            catalog_loading: false,
            catalog_error: None,
            progress_warning: load_warning.map(SharedString::from),
            downloading_slugs: HashSet::new(),
            active_course: None,
            all_progress,
            focus_handle: cx.focus_handle(),
            focused_once: false,
            selected_chapter: 0,
            selected_lesson: 0,
            selector_open: false,
            lesson_browser: topbar::LessonBrowser::default(),
            expanded_chapter: Some(0),
            sidebar_open: true,
            lore_open: true,
            preview_view,
            preview_open: false,
            preview_docked: false,
            preview_check_status: PreviewCheckStatus::Idle,
            gpui_app_child: None,
            gpui_app_launching: false,
            gpui_app_generation: 0,
            gpui_app_cancel: None,
            gpui_app_task: None,
            gpui_app_monitor_task: None,
            hot_reload_task: None,
            pending_trigger_run: false,
            _preview_subscription: preview_subscription,
            terminal_open: false,
            bottom_pane_resize: None,
            terminal_running: false,
            challenge_running_mode: None,
            challenge_formatting: false,
            challenge_feedback_mode: None,
            run_generation: 0,
            tutor_run: tutor::Run::Idle,
            tutor_feedback: tutor::CheckpointFeedback::default(),
            checkpoint_pause: tutor::CheckpointPause::default(),
            checkpoint_focus: cx.focus_handle(),
            book_full: false,
            workshop: Default::default(),
            recall_choice: None,
            recall_folded: false,
            reading_page: None,
            book_search: Default::default(),
            branch_index: 0,
            trace_step: 0,
            run_task: None,
            run_lock: Arc::new(Mutex::new(())),
            run_cancel: None,
            catalog_task: None,
            _catalog_refresh_task: None,
            last_catalog_attempt: None,
            download_tasks: HashMap::new(),
            course_progress_cache,
            lesson_matched_cache: HashMap::new(),
            terminal_status: "IDLE".into(),
            terminal_output: "Run the lesson to see its output.".into(),
            terminal_view: None,
            terminal_scroll: ScrollHandle::new(),
            terminal_focus: cx.focus_handle(),
            live_terminal: None,
            compiler_error_lines: HashSet::new(),
            compiler_error_map: BTreeMap::new(),
            active_typing_file: String::new(),
            file_sessions: BTreeMap::new(),
            saved_files_by_lesson: HashMap::new(),
            lesson_target_lens: HashMap::new(),
            hovered_note: None,
            collapsed_dirs: HashSet::new(),
            viewing_file: None,
            readonly_editor: None,
            code_selection: CodeSelection::default(),
            cargo_lock_snapshots: HashMap::new(),
            challenge: challenge::ChallengeView::default(),
            code_font_px,
            app_zoom_percent,
            zoom_wheel: zoom::Wheel::default(),
            code_font_family,
            code_scroll: ScrollHandle::new(),
            pending_scroll_sync: true,
            pending_terminal_scroll: false,
            dock: Default::default(),
        };
        #[cfg(feature = "desktop-smoke")]
        let smoke = storage::desktop_smoke_data_dir().is_some();
        #[cfg(not(feature = "desktop-smoke"))]
        let smoke = false;
        if !smoke {
            app.refresh_catalog(cx);
            app.schedule_catalog_refresh(cx);
        }
        app
    }

    pub(crate) fn gpui_app_active(&self) -> bool {
        self.gpui_app_child.is_some() || self.gpui_app_launching
    }

    fn sync_preview_dock_state(&mut self, cx: &mut Context<Self>) {
        let supports_preview = self
            .active_course
            .as_ref()
            .is_some_and(|c| c.runner_kind.supports_live_preview());
        let docked = supports_preview && self.preview_docked && !self.preview_open;
        self.preview_view
            .update(cx, |v, cx| v.set_docked(docked, cx));
    }

    pub(crate) fn set_preview_modal(
        &mut self,
        open: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.preview_open = open;
        self.sync_preview_dock_state(cx);
        if open {
            self.sync_live_preview(cx);
        } else {
            window.focus(&self.focus_handle, cx);
        }
        cx.notify();
    }

    fn show_notes(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.dock.set_notes(true);
        let metrics = LayoutMetrics::from_viewport(window.viewport_size());
        let (_, notes_fit) =
            self.dock
                .visible(metrics.vp_w, self.app_scale(), metrics.preview_docked_w);
        if self.preview_docked && !notes_fit {
            self.preview_docked = false;
            self.sync_preview_dock_state(cx);
        }
        self.pending_scroll_sync = true;
    }

    pub(crate) fn toggle_docked_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.active_course().runner_kind.supports_live_preview() {
            return;
        }
        if self.preview_open {
            self.preview_open = false;
            self.preview_docked = true;
        } else {
            self.preview_docked = !self.preview_docked;
        }
        self.sync_preview_dock_state(cx);
        if self.preview_docked {
            self.sync_live_preview(cx);
        }
        self.pending_scroll_sync = true;
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    pub(crate) fn sync_live_preview(&mut self, cx: &mut Context<Self>) {
        let Some(course) = self.active_course.as_ref() else {
            return;
        };
        if !course.runner_kind.supports_live_preview() {
            return;
        }
        let lesson = self.current_lesson();
        let chapter_idx = self.selected_chapter;
        let lesson_idx = self.selected_lesson;
        let lesson_id = lesson.id.clone();
        let lesson_title = lesson.title.clone();
        let lesson_subtitle = lesson.subtitle.clone();
        let active_file = self.active_typing_file.clone();
        let authored_files: BTreeMap<String, String> = lesson
            .resolved_files()
            .into_iter()
            .map(|(path, source)| (path, strip_source_annotations(&source)))
            .collect();
        let files = self.assemble_lesson_files();
        let (typed_chars, target_chars, _, error_count, _, _) =
            aggregate_sessions_stats(&self.file_sessions);
        let snapshot = LivePreviewSnapshot {
            lesson_id,
            chapter_idx,
            lesson_idx,
            lesson_title,
            lesson_subtitle,
            active_file,
            files,
            authored_files,
            typed_chars,
            target_chars,
            error_count,
            check_status: self.preview_check_status,
        };
        self.preview_view
            .update(cx, |v, cx| v.sync_live_snapshot(snapshot, cx));
    }

    pub(crate) fn stop_gpui_app(&mut self) {
        if let Some(cancel) = self.gpui_app_cancel.take() {
            cancel.store(true, Ordering::Relaxed);
        }
        self.gpui_app_task = None;
        self.gpui_app_monitor_task = None;
        self.hot_reload_task = None;
        self.gpui_app_launching = false;
        self.gpui_app_generation = self.gpui_app_generation.wrapping_add(1);
        self.gpui_app_child = None;
    }

    pub(crate) fn stop_gpui_app_with_log(&mut self, cx: &mut Context<Self>) {
        self.stop_gpui_app();
        self.terminal_status = "STOPPED".into();
        self.terminal_output = format!("{}\nNative app stopped.\n", self.terminal_output).into();
        self.pending_terminal_scroll = true;
        cx.notify();
    }

    pub(crate) fn launch_native_gpui_app(&mut self, cx: &mut Context<Self>) {
        let Some(course) = self.active_course.clone() else {
            return;
        };
        if !course.runner_kind.supports_live_preview() {
            return;
        }
        self.cancel_active_run();
        self.stop_gpui_app();
        let chapter_idx = self.selected_chapter;
        let lesson_idx = self.selected_lesson;
        let lesson = self.current_lesson();
        let lesson_title = lesson.title.clone();
        let authored_files: BTreeMap<String, String> = lesson
            .resolved_files()
            .into_iter()
            .map(|(path, source)| (path, strip_source_annotations(&source)))
            .collect();
        let (typed_chars, target_chars, _, errors, _, _) =
            aggregate_sessions_stats(&self.file_sessions);
        let no_typing_required = target_chars == 0;
        let previewing = !no_typing_required && Self::preview_empty_lesson(typed_chars);
        let files_to_launch = if previewing {
            authored_files
        } else {
            self.assemble_lesson_files()
        };

        let my_gen = self.gpui_app_generation;
        let cancel = Arc::new(AtomicBool::new(false));
        self.gpui_app_cancel = Some(cancel.clone());
        self.gpui_app_launching = true;
        self.terminal_open = true;
        self.terminal_view = None;
        self.terminal_status = "RUNNING".into();
        let kind_label = match course.runner_kind {
            RunnerKind::RustWgpu => "wgpu",
            RunnerKind::RustGpui => "GPUI",
            _ => "native",
        };
        self.terminal_output =
            format!("> Building and launching native {kind_label} app for \"{lesson_title}\"…\n")
                .into();
        self.pending_terminal_scroll = true;
        let run_lock = self.run_lock.clone();
        let course_slug = course.slug.clone();
        let runner_kind = course.runner_kind;
        let runner_config = course.runner_config.clone();
        let task = cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    let _guard = run_lock.lock().unwrap_or_else(|err| err.into_inner());
                    if cancel.load(Ordering::Relaxed) {
                        return None;
                    }
                    Some(sandbox::launch_native_sandbox_app(
                        &course_slug,
                        runner_kind,
                        &runner_config,
                        &files_to_launch,
                        &lesson_title,
                        cancel,
                    ))
                })
                .await;

            let _ = this.update(cx, |view, cx| {
                let Some(mut res) = result else {
                    if view.gpui_app_generation == my_gen {
                        view.gpui_app_launching = false;
                        view.gpui_app_task = None;
                        view.gpui_app_cancel = None;
                        cx.notify();
                    }
                    return;
                };
                let still_same_lesson = view.screen == AppScreen::Workspace
                    && view
                        .active_course
                        .as_ref()
                        .is_some_and(|c| c.slug == course.slug)
                    && view.selected_chapter == chapter_idx
                    && view.selected_lesson == lesson_idx;
                if view.gpui_app_generation != my_gen || res.cancelled || !still_same_lesson {
                    drop(res.child.take());
                    if view.gpui_app_generation == my_gen {
                        view.gpui_app_launching = false;
                        view.gpui_app_task = None;
                        view.gpui_app_cancel = None;
                        cx.notify();
                    }
                    return;
                }

                view.gpui_app_launching = false;
                view.gpui_app_task = None;
                view.gpui_app_cancel = None;
                view.pending_terminal_scroll |= view.terminal_at_bottom();
                view.terminal_output = res.output.into();
                if res.ok {
                    view.terminal_status = "APP RUNNING".into();
                    view.gpui_app_child = res.child;
                    view.start_gpui_app_monitor(my_gen, cx);
                } else {
                    view.terminal_status = "FAILED".into();
                    view.compiler_error_map = res.error_map.clone();
                    let single_file = view.file_sessions.len() == 1;
                    for (path, session) in &mut view.file_sessions {
                        if let Some(lines) = res.error_map.get(path) {
                            session.set_compiler_error_lines_1based(lines);
                        } else if single_file && !res.error_lines.is_empty() {
                            session.set_compiler_error_lines_1based(&res.error_lines);
                        }
                    }
                    view.sync_active_compiler_errors();
                    if errors == 0 {
                        view.preview_check_status = PreviewCheckStatus::Failed;
                        view.sync_live_preview(cx);
                    }
                }
                cx.notify();
            });
        });
        self.gpui_app_task = Some(task);
        cx.notify();
    }

    fn start_gpui_app_monitor(&mut self, expected_gen: u64, cx: &mut Context<Self>) {
        self.gpui_app_monitor_task = Some(cx.spawn(async move |this, cx| {
            let mut waited_for_diagnostics = false;
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(250))
                    .await;
                let keep_going = this.update(cx, |view, cx| {
                    if view.gpui_app_generation != expected_gen {
                        return false;
                    }
                    let Some(child) = view.gpui_app_child.as_mut() else {
                        return false;
                    };
                    match child.try_wait() {
                        Ok(None) => true,
                        Ok(Some(_)) if !waited_for_diagnostics && !child.stderr_drained() => {
                            // Allow one poll interval for the stderr reader to drain; descendants
                            // can inherit the pipe, so never wait for it indefinitely.
                            waited_for_diagnostics = true;
                            true
                        }
                        result => {
                            let diagnostics = child.stderr();
                            let (status, detail) = match result {
                                Ok(Some(status)) if status.success() => {
                                    ("EXIT 0", "Native app exited.".to_owned())
                                }
                                Ok(Some(status)) => {
                                    ("FAILED", format!("Native app exited with {status}."))
                                }
                                Err(error) => {
                                    ("FAILED", format!("Could not monitor native app: {error}"))
                                }
                                Ok(None) => unreachable!(),
                            };
                            view.gpui_app_child = None;
                            view.gpui_app_monitor_task = None;
                            if !view.terminal_running {
                                view.terminal_status = status.into();
                            }
                            view.terminal_output =
                                format!("{}\n{diagnostics}{detail}\n", view.terminal_output).into();
                            view.pending_terminal_scroll = true;
                            cx.notify();
                            false
                        }
                    }
                });
                if !matches!(keep_going, Ok(true)) {
                    break;
                }
            }
        }));
    }

    fn native_restart_ready(&self, cx: &gpui::App) -> bool {
        let (_, _, errors, _, done) = self.stats();
        self.gpui_app_child.is_some()
            && self
                .active_course
                .as_ref()
                .is_some_and(|c| c.runner_kind.supports_live_preview())
            && self.preview_view.read(cx).hot_reload_enabled()
            && done
            && errors == 0
    }

    fn schedule_native_hot_reload(&mut self, cx: &mut Context<Self>) {
        if !self.native_restart_ready(cx) {
            self.hot_reload_task = None;
            return;
        }
        let expected_gen = self.gpui_app_generation;
        self.hot_reload_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(500))
                .await;
            let _ = this.update(cx, |view, cx| {
                if view.gpui_app_generation == expected_gen && view.native_restart_ready(cx) {
                    view.launch_native_gpui_app(cx);
                }
            });
        }));
    }

    fn on_typing_buffer_changed(&mut self, cx: &mut Context<Self>) {
        self.sync_active_compiler_errors();
        self.preview_check_status = PreviewCheckStatus::Idle;
        self.sync_live_preview(cx);
        self.schedule_native_hot_reload(cx);
        self.request_scroll_sync();
        self.persist_progress();
    }

    fn cancel_active_run(&mut self) {
        if let Some(cancel) = self.run_cancel.take() {
            cancel.store(true, Ordering::Relaxed);
        }
        self.run_task = None;
        self.live_terminal = None;
        self.terminal_view = None;
        self.run_generation = self.run_generation.wrapping_add(1);
        self.tutor_run = tutor::Run::Idle;
        self.terminal_running = false;
        self.challenge_running_mode = None;
        self.challenge_formatting = false;
    }

    fn schedule_catalog_refresh(&mut self, cx: &mut Context<Self>) {
        // Stagger checks across processes instead of polling on the half hour.
        let interval =
            CATALOG_REFRESH_INTERVAL + Duration::from_secs(u64::from(std::process::id() % 121));
        self._catalog_refresh_task = Some(cx.spawn(async move |this, cx| {
            let mut wait = interval;
            loop {
                cx.background_executor().timer(wait).await;
                let Ok(next_wait) = this.update(cx, |view, cx| {
                    if let Some(delay) = next_catalog_refresh_wait(
                        interval,
                        view.last_catalog_attempt.map(|last| last.elapsed()),
                        view.catalog_loading,
                    ) {
                        return delay;
                    }
                    view.refresh_catalog_with_feedback(CatalogRefresh::Background, cx);
                    interval
                }) else {
                    break;
                };
                wait = next_wait;
            }
        }));
    }

    pub(crate) fn refresh_catalog(&mut self, cx: &mut Context<Self>) {
        self.refresh_catalog_with_feedback(CatalogRefresh::Foreground, cx);
    }

    fn refresh_catalog_with_feedback(&mut self, refresh: CatalogRefresh, cx: &mut Context<Self>) {
        if self.catalog_loading {
            return;
        }
        self.catalog_loading = true;
        self.last_catalog_attempt = Some(Instant::now());
        refresh.begins(&mut self.catalog_error);
        cx.notify();

        let task = cx.spawn(async move |this, cx| {
            let res = cx.background_spawn(async move { fetch_catalog() }).await;
            let _ = this.update(cx, |view, cx| {
                view.catalog_loading = false;
                view.catalog_task = None;
                match res {
                    Ok(catalog) => {
                        view.remote_catalog = catalog;
                    }
                    Err(err) => {
                        refresh.failed(&mut view.catalog_error, err.into());
                    }
                }
                cx.notify();
            });
        });
        self.catalog_task = Some(task);
    }

    pub(crate) fn start_course_download(&mut self, slug: String, cx: &mut Context<Self>) {
        if !self.downloading_slugs.insert(slug.clone()) {
            return;
        }
        self.catalog_error = None;
        cx.notify();

        let slug_key = slug.clone();
        let task = cx.spawn(async move |this, cx| {
            let slug_bg = slug.clone();
            let res = cx
                .background_spawn(async move { download_course(&slug_bg) })
                .await;
            let _ = this.update(cx, |view, cx| {
                view.downloading_slugs.remove(&slug);
                view.download_tasks.remove(&slug);
                match res {
                    Ok(bundle) => {
                        let progress = Self::compute_course_progress(&bundle, &view.all_progress);
                        view.course_progress_cache
                            .insert(bundle.slug.clone(), progress);
                        if let Some(existing) = view
                            .installed_courses
                            .iter_mut()
                            .find(|c| c.slug == bundle.slug)
                        {
                            *existing = bundle;
                        } else {
                            view.installed_courses.push(bundle);
                            courses::sort_courses(&mut view.installed_courses);
                        }
                    }
                    Err(err) => {
                        view.catalog_error = Some(err.into());
                    }
                }
                cx.notify();
            });
        });
        self.download_tasks.insert(slug_key, task);
    }

    pub(crate) fn remove_installed_course(&mut self, slug: &str, cx: &mut Context<Self>) {
        if let Err(err) = delete_installed_course(slug) {
            self.catalog_error = Some(err.into());
        } else {
            self.installed_courses.retain(|c| c.slug != slug);
            self.course_progress_cache.remove(slug);
            if let Some(bundle) = bundled_course(slug) {
                self.course_progress_cache.insert(
                    slug.to_owned(),
                    Self::compute_course_progress(&bundle, &self.all_progress),
                );
                self.installed_courses.push(bundle);
                courses::sort_courses(&mut self.installed_courses);
            }
            if self.active_course.as_ref().is_some_and(|c| c.slug == slug) {
                self.stop_gpui_app();
                self.cancel_active_run();
                self.active_course = None;
                self.preview_docked = false;
                self.preview_open = false;
                self.preview_check_status = PreviewCheckStatus::Idle;
                self.screen = AppScreen::Home;
            }
        }
        cx.notify();
    }

    fn compute_course_progress(
        course: &CourseBundle,
        all_progress: &SavedProgress,
    ) -> (usize, usize) {
        let total_lessons = course.total_lessons() + challenge::entries(course).count();
        let saved = all_progress.courses.get(&course.slug);
        let Some(cp) = saved else {
            return (0, total_lessons);
        };
        let cp = pacing_progress::migrate(course, cp);
        let mut completed = 0usize;
        for (ch_idx, chapter) in course.chapters.iter().enumerate() {
            for (l_idx, lesson) in chapter.lessons.iter().enumerate() {
                let saved_files = cp.typed_files_by_lesson.get(&lesson.id);
                let legacy_saved = cp.typed_by_lesson.get(&lesson.id).map(String::as_str);
                if saved_files.is_some() || legacy_saved.is_some_and(|s| !s.is_empty()) {
                    let (sessions, _) =
                        build_lesson_sessions(course, ch_idx, l_idx, saved_files, legacy_saved);
                    let (_, _, _, _, _, done) = aggregate_sessions_stats(&sessions);
                    if done {
                        completed += 1;
                    }
                }
            }
        }
        completed += challenge::entries(course)
            .filter(|entry| {
                cp.challenge_drafts
                    .get(entry.spec.id)
                    .is_some_and(|d| d.passed)
            })
            .count();
        (completed, total_lessons)
    }

    pub(crate) fn course_lesson_progress(&self, course: &CourseBundle) -> (usize, usize) {
        self.course_progress_cache
            .get(&course.slug)
            .copied()
            .unwrap_or_else(|| {
                (
                    0,
                    course.total_lessons() + challenge::entries(course).count(),
                )
            })
    }

    pub(crate) fn open_course(&mut self, slug: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(course) = self
            .installed_courses
            .iter()
            .find(|c| c.slug == slug)
            .cloned()
        else {
            return;
        };
        let Some(first_non_empty) = course.chapters.iter().position(|c| !c.lessons.is_empty())
        else {
            return;
        };

        let saved_course = self
            .all_progress
            .courses
            .get(&course.slug)
            .cloned()
            .unwrap_or_default();
        if self.all_progress.courses.contains_key(&course.slug)
            && let Some(version) = pacing_progress::backup_version(&course, &saved_course)
            && let Err(err) = storage::backup_progress_before_rust_book_upgrade(version)
        {
            self.catalog_error = Some(
                format!("Cannot upgrade the Rust Book without a progress backup: {err}").into(),
            );
            cx.notify();
            return;
        }
        let saved_course = if self.all_progress.courses.contains_key(&course.slug)
            && codestep::gpui_progress::needs_upgrade(&course, &saved_course)
        {
            if let Err(err) = storage::backup_progress_before_gpui_upgrade() {
                self.catalog_error = Some(
                    format!("Cannot update GPUI Fundamentals without a progress backup: {err}")
                        .into(),
                );
                cx.notify();
                return;
            }
            std::borrow::Cow::Owned(codestep::gpui_progress::migrate(&course, &saved_course))
        } else {
            pacing_progress::migrate(&course, &saved_course)
        };

        let candidate_chapter = saved_course
            .selected_chapter
            .min(course.chapters.len().saturating_sub(1));
        let selected_chapter = if course.chapters[candidate_chapter].lessons.is_empty() {
            first_non_empty
        } else {
            candidate_chapter
        };
        let selected_lesson = saved_course.selected_lesson.min(
            course.chapters[selected_chapter]
                .lessons
                .len()
                .saturating_sub(1),
        );

        let mut lesson_target_lens = HashMap::new();
        let mut lesson_matched_cache = HashMap::new();
        let mut saved_files_by_lesson: HashMap<String, BTreeMap<String, String>> = HashMap::new();
        let mut active_sessions = BTreeMap::new();
        let mut active_typing_file = String::new();

        for (ch_idx, chapter) in course.chapters.iter().enumerate() {
            for (l_idx, lesson) in chapter.lessons.iter().enumerate() {
                let saved_files = saved_course.typed_files_by_lesson.get(&lesson.id);
                let legacy_saved = saved_course
                    .typed_by_lesson
                    .get(&lesson.id)
                    .map(String::as_str);
                let (sessions, default_file) =
                    build_lesson_sessions(&course, ch_idx, l_idx, saved_files, legacy_saved);
                let (_, total_target, total_matched, _, _, _) = aggregate_sessions_stats(&sessions);
                lesson_target_lens.insert(lesson.id.clone(), total_target);
                if total_matched > 0 {
                    lesson_matched_cache.insert(lesson.id.clone(), total_matched);
                }
                let serialized = serialize_lesson_sessions(&sessions);
                if !serialized.is_empty() {
                    saved_files_by_lesson.insert(lesson.id.clone(), serialized);
                }
                if ch_idx == selected_chapter && l_idx == selected_lesson {
                    active_sessions = sessions;
                    active_typing_file = default_file;
                }
            }
        }

        self.stop_gpui_app();
        self.cancel_active_run();
        self.all_progress.last_course = Some(course.slug.clone());
        let resume_challenge = saved_course.selected_challenge.as_deref().and_then(|id| {
            challenge::entries(&course)
                .chain(challenge::workshop_boss(&course))
                .find(|e| e.spec.id == id)
        });
        self.challenge.close();
        self.challenge
            .drafts
            .clone_from(&saved_course.challenge_drafts);
        let supports_preview = course.runner_kind.supports_live_preview();
        self.active_course = Some(course);
        self.tutor_feedback.reset();
        self.checkpoint_pause.reset();
        self.book_full = false;
        self.workshop = Default::default();
        self.recall_choice = None;
        self.recall_folded = false;
        self.branch_index = 0;
        self.trace_step = 0;
        self.reading_page = None;
        self.book_search = Default::default();
        self.screen = AppScreen::Workspace;
        self.selected_chapter = selected_chapter;
        self.selected_lesson = selected_lesson;
        self.expanded_chapter = Some(selected_chapter);
        self.selector_open = false;
        self.preview_open = false;
        self.preview_check_status = PreviewCheckStatus::Idle;
        self.terminal_open = false;
        self.terminal_status = "IDLE".into();
        self.terminal_output = "Run the lesson to see its output.".into();
        self.compiler_error_lines.clear();
        self.compiler_error_map.clear();
        self.file_sessions = active_sessions;
        self.active_typing_file = active_typing_file;
        self.saved_files_by_lesson = saved_files_by_lesson;
        self.lesson_target_lens = lesson_target_lens;
        self.lesson_matched_cache = lesson_matched_cache;
        self.clear_note_hover();
        self.collapsed_dirs.clear();
        self.viewing_file = None;
        self.readonly_editor = None;
        self.code_scroll.set_offset(point(px(0.0), px(0.0)));
        self.pending_scroll_sync = true;
        let lesson = self.current_lesson().clone();
        if self.active_course().slug == "rust-the-book"
            && self.all_progress.workshop.discoveries.contains(&lesson.id)
        {
            self.workshop.restore(&lesson.id);
        }
        self.preview_docked = supports_preview
            && PreviewView::should_auto_open_live_preview(&lesson.id, selected_chapter);
        self.preview_view.update(cx, |v, cx| {
            v.set_lesson(
                selected_chapter,
                selected_lesson,
                lesson.id,
                lesson.title,
                lesson.subtitle,
                cx,
            );
            v.set_docked(self.preview_docked, cx);
        });
        self.sync_live_preview(cx);
        if let Some(entry) = resume_challenge {
            self.open_challenge_entry(entry, window, cx);
        } else {
            self.persist_progress();
            window.focus(&self.focus_handle, cx);
            cx.notify();
        }
    }

    pub(crate) fn return_to_home(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.code_selection.clear();
        self.persist_progress();
        self.challenge.close();
        self.selector_open = false;
        self.preview_open = false;
        self.preview_docked = false;
        self.preview_check_status = PreviewCheckStatus::Idle;
        self.clear_note_hover();
        self.viewing_file = None;
        self.readonly_editor = None;
        self.stop_gpui_app();
        self.cancel_active_run();
        self.terminal_status = "IDLE".into();
        self.screen = AppScreen::Home;
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    pub(crate) fn active_course(&self) -> &CourseBundle {
        self.active_course
            .as_ref()
            .expect("workspace accessed without an active course")
    }

    pub(crate) fn active_session(&self) -> Option<&TypingSession> {
        self.file_sessions.get(&self.active_typing_file)
    }

    pub(crate) fn active_session_mut(&mut self) -> Option<&mut TypingSession> {
        self.file_sessions.get_mut(&self.active_typing_file)
    }

    fn clear_note_hover(&mut self) {
        self.hovered_note = None;
    }

    fn edit_with_lesson_notes(&mut self, edit: impl FnOnce(&mut TypingSession)) {
        if let Some(session) = self.active_session_mut() {
            edit(session);
        }
        self.clear_note_hover();
    }

    fn sync_active_compiler_errors(&mut self) {
        self.compiler_error_lines = self
            .active_session()
            .map(|s| s.compiler_error_lines.clone())
            .unwrap_or_default();
    }

    pub(crate) fn render_progress_warning(&self, id: &'static str) -> Option<Alert> {
        self.progress_warning
            .clone()
            .map(|warning| Alert::warning(id, warning).small())
    }

    fn persist_progress(&mut self) {
        if let Some(course) = self.active_course.clone() {
            let active_lesson_id = self.current_lesson().id.clone();
            let active_serialized = serialize_lesson_sessions(&self.file_sessions);
            if active_serialized.is_empty() {
                self.saved_files_by_lesson.remove(&active_lesson_id);
            } else {
                self.saved_files_by_lesson
                    .insert(active_lesson_id.clone(), active_serialized);
            }
            let (_, _, active_matched, _, _, _) = aggregate_sessions_stats(&self.file_sessions);
            self.lesson_matched_cache
                .insert(active_lesson_id.clone(), active_matched);

            let mut typed_map: HashMap<String, String> = HashMap::new();
            let mut typed_files_map: HashMap<String, BTreeMap<String, String>> = HashMap::new();
            for chapter in &course.chapters {
                for lesson in &chapter.lessons {
                    if let Some(files) = self.saved_files_by_lesson.get(&lesson.id)
                        && !files.is_empty()
                    {
                        typed_files_map.insert(lesson.id.clone(), files.clone());
                        if let Some(primary) = files.get(&lesson.active_file)
                            && !primary.is_empty()
                        {
                            typed_map.insert(lesson.id.clone(), primary.clone());
                        }
                    }
                }
            }

            let completed = course
                .chapters
                .iter()
                .flat_map(|c| c.lessons.iter())
                .filter(|lesson| {
                    let total = self
                        .lesson_target_lens
                        .get(&lesson.id)
                        .copied()
                        .unwrap_or(0);
                    let matched = self
                        .lesson_matched_cache
                        .get(&lesson.id)
                        .copied()
                        .unwrap_or(0);
                    total > 0 && matched >= total
                })
                .count();
            let challenges = challenge::entries(&course).collect::<Vec<_>>();
            let passed = challenges
                .iter()
                .filter(|e| {
                    self.challenge
                        .drafts
                        .get(e.spec.id)
                        .is_some_and(|d| d.passed)
                })
                .count();
            self.course_progress_cache.insert(
                course.slug.clone(),
                (
                    completed + passed,
                    course.total_lessons() + challenges.len(),
                ),
            );

            self.all_progress.last_course = Some(course.slug.clone());
            self.all_progress.courses.insert(
                course.slug,
                CourseProgress {
                    selected_chapter: self.selected_chapter,
                    selected_lesson: self.selected_lesson,
                    bundle_version: Some(course.version),
                    selected_challenge: self.challenge.active.map(|entry| entry.spec.id.to_owned()),
                    challenge_drafts: self.challenge.drafts.clone(),
                    typed_by_lesson: typed_map,
                    typed_files_by_lesson: typed_files_map,
                },
            );
        }

        self.all_progress.code_font_px = self.code_font_px;
        self.all_progress.app_zoom_percent = Some(self.app_zoom_percent);
        match save_progress(&self.all_progress) {
            Ok(()) => self.progress_warning = None,
            Err(err) => {
                self.progress_warning = Some(format!("Progress save failed: {err}").into());
            }
        }
    }

    /// Neovim-style `scrolloff = 5` (vertical) and `6` chars (horizontal):
    /// always keep the active cursor in view with breathing room on all sides.
    /// Returns `true` if the scroll offset changed.
    fn sync_scrolloff(&self) -> bool {
        if self.viewing_file.is_some() {
            return false;
        }
        let Some(session) = self.active_session() else {
            return false;
        };
        const SCROLLOFF_LINES: f32 = 5.0;
        const SCROLLOFF_COLS: f32 = 6.0;
        let line_idx = session.cursor_line;
        let viewport = self.code_scroll.bounds();
        let viewport_h = f32::from(viewport.size.height);
        let viewport_w = f32::from(viewport.size.width);
        if viewport_h <= 0.0 || viewport_w <= 0.0 {
            return false;
        }

        let line_h = (self.code_font_px * 1.85).max(20.0) * self.app_scale();
        let cur_offset = self.code_scroll.offset();
        let cur_scroll_y = -f32::from(cur_offset.y);
        let cur_scroll_x = -f32::from(cur_offset.x);
        let max_offset = self.code_scroll.max_offset();
        let max_scroll_y = f32::from(max_offset.y).max(0.0);
        let max_scroll_x = f32::from(max_offset.x).max(0.0);

        let (line_top, line_bottom) = if let Some(b) = self.code_scroll.bounds_for_item(line_idx) {
            let top = f32::from(b.origin.y - viewport.origin.y);
            let bottom = top + f32::from(b.size.height);
            (top, bottom)
        } else {
            let top = line_idx as f32 * line_h;
            (top, top + line_h)
        };

        let margin_y = (SCROLLOFF_LINES * line_h).min(viewport_h * 0.45);
        let mut next_scroll_y = cur_scroll_y;
        if line_bottom > cur_scroll_y + viewport_h - margin_y {
            next_scroll_y = line_bottom - (viewport_h - margin_y);
        } else if line_top < cur_scroll_y + margin_y {
            next_scroll_y = line_top - margin_y;
        }
        next_scroll_y = next_scroll_y.clamp(0.0, max_scroll_y);

        // Horizontal scroll follow so zooming or long lines never hide the cursor.
        let char_w = self.scaled_code_font() * 0.6;
        let (_, _, gutter_w) = editor_gutter_metrics(self.code_font_px);
        let gutter_w = gutter_w * self.app_scale();
        let cursor_x = gutter_w + session.cursor_col as f32 * char_w;
        let margin_x = (SCROLLOFF_COLS * char_w).min(viewport_w * 0.35);
        let mut next_scroll_x = cur_scroll_x;
        if cursor_x + char_w > cur_scroll_x + viewport_w - margin_x {
            next_scroll_x = cursor_x + char_w - (viewport_w - margin_x);
        } else if cursor_x < cur_scroll_x + margin_x {
            next_scroll_x = cursor_x - margin_x;
        }
        next_scroll_x = next_scroll_x.clamp(0.0, max_scroll_x);

        if (next_scroll_y - cur_scroll_y).abs() > 0.5 || (next_scroll_x - cur_scroll_x).abs() > 0.5
        {
            self.code_scroll
                .set_offset(point(px(-next_scroll_x), px(-next_scroll_y)));
            true
        } else {
            false
        }
    }

    pub(crate) fn open_project_file(
        &mut self,
        path: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.code_selection.clear();
        let cargo_file = matches!(path, "Cargo.toml" | "Cargo.lock")
            && self.active_course().runner_kind != RunnerKind::None;
        if !cargo_file && self.file_sessions.contains_key(path) {
            self.active_typing_file = path.to_string();
            self.viewing_file = None;
            self.readonly_editor = None;
            self.sync_active_compiler_errors();
            self.code_scroll.set_offset(point(px(0.0), px(0.0)));
            self.pending_scroll_sync = true;
            window.focus(&self.focus_handle, cx);
        } else {
            let source = self.readonly_file_source(path);
            let lang = if path.ends_with(".toml") || path == "Cargo.lock" {
                "toml"
            } else if path.ends_with(".rs") {
                "rust"
            } else {
                "text"
            };
            let ed = codestep::editor_kit::new_code_editor(lang, "", window, cx);
            ed.update(cx, |state, cx| {
                state.set_value(source, window, cx);
            });
            let editor_focus = ed.read(cx).focus_handle(cx);
            self.readonly_editor = Some(ed);
            self.viewing_file = Some(path.to_string());
            self.code_scroll.set_offset(point(px(0.0), px(0.0)));
            window.focus(&editor_focus, cx);
        }
        self.clear_note_hover();
        self.sync_live_preview(cx);
        cx.notify();
    }

    pub(crate) fn cargo_lock_source(&self) -> Option<&str> {
        let course = self.active_course();
        let manifest =
            sandbox::effective_cargo_toml(&course.slug, course.runner_kind, &course.runner_config)?;
        self.cargo_lock_snapshots
            .get(&course.slug)?
            .for_manifest(&manifest)
    }

    fn readonly_file_source(&self, path: &str) -> String {
        let course = self.active_course();
        if course.runner_kind != RunnerKind::None {
            if path == "Cargo.toml"
                && let Some(manifest) = sandbox::effective_cargo_toml(
                    &course.slug,
                    course.runner_kind,
                    &course.runner_config,
                )
            {
                return manifest;
            }
            if path == "Cargo.lock" {
                return self.cargo_lock_source().unwrap_or_default().to_string();
            }
        }
        let lesson = self.current_lesson();
        let resolved = lesson.resolved_files();
        let raw_source: String = if let Some(src) = resolved.get(path) {
            src.clone()
        } else if let Some(extra) = course.runner_config.extra_files.get(path) {
            extra.clone()
        } else if path == "Cargo.toml"
            && let Some(toml) = &course.runner_config.cargo_toml
        {
            toml.clone()
        } else {
            let mut found = None;
            'outer: for (c_idx, chapter) in course.chapters.iter().enumerate() {
                for (l_idx, l) in chapter.lessons.iter().enumerate() {
                    if let Some(src) = l.resolved_files().get(path) {
                        found = Some(src.clone());
                    }
                    if c_idx == self.selected_chapter && l_idx == self.selected_lesson {
                        break 'outer;
                    }
                }
            }
            found.unwrap_or_else(|| {
                format!(
                    "// {path}\n// Part of the {} workspace.\n",
                    course.project_root_name()
                )
            })
        };

        codestep::syntax::strip_source_annotations(&raw_source)
    }

    fn request_scroll_sync(&mut self) {
        self.pending_scroll_sync = true;
        self.sync_scrolloff();
    }

    pub(crate) fn app_scale(&self) -> f32 {
        f32::from(self.app_zoom_percent) / 100.0
    }

    fn scaled_code_font(&self) -> f32 {
        self.code_font_px * self.app_scale()
    }

    fn change_app_zoom(&mut self, change: zoom::Change, cx: &mut Context<Self>) {
        let next = zoom::apply(self.app_zoom_percent, change);
        if next != self.app_zoom_percent {
            self.app_zoom_percent = next;
            self.pending_scroll_sync = true;
            self.persist_progress();
            cx.notify();
        }
    }

    fn zoom_in(&mut self, cx: &mut Context<Self>) {
        self.code_font_px = (self.code_font_px + 2.0).min(32.0);
        self.request_scroll_sync();
        self.persist_progress();
        cx.notify();
    }

    fn zoom_out(&mut self, cx: &mut Context<Self>) {
        self.code_font_px = (self.code_font_px - 2.0).max(10.0);
        self.request_scroll_sync();
        self.persist_progress();
        cx.notify();
    }

    fn zoom_reset(&mut self, cx: &mut Context<Self>) {
        self.code_font_px = 14.0;
        self.request_scroll_sync();
        self.persist_progress();
        cx.notify();
    }

    pub(crate) fn current_chapter(&self) -> &ChapterData {
        &self.active_course().chapters[self.selected_chapter]
    }

    pub(crate) fn current_lesson(&self) -> &LessonData {
        &self.current_chapter().lessons[self.selected_lesson]
    }

    pub(crate) fn next_lesson_target(&self) -> Option<(usize, usize, &'static str)> {
        let course = self.active_course();
        let cur_chapter = self.current_chapter();
        if self.selected_lesson + 1 < cur_chapter.lessons.len() {
            Some((
                self.selected_chapter,
                self.selected_lesson + 1,
                "Next Lesson",
            ))
        } else {
            ((self.selected_chapter + 1)..course.chapters.len())
                .find(|&c| !course.chapters[c].lessons.is_empty())
                .map(|c| (c, 0, "Next Chapter"))
        }
    }

    fn prev_lesson_target(&self) -> Option<(usize, usize)> {
        let course = self.active_course();
        if self.selected_lesson > 0 {
            Some((self.selected_chapter, self.selected_lesson - 1))
        } else {
            (0..self.selected_chapter)
                .rev()
                .find(|&c| !course.chapters[c].lessons.is_empty())
                .map(|c| (c, course.chapters[c].lessons.len() - 1))
        }
    }

    pub(crate) fn lesson_completion_pct(&self, lesson: &LessonData) -> usize {
        let total = self
            .lesson_target_lens
            .get(&lesson.id)
            .copied()
            .unwrap_or(0);
        if total == 0 {
            return 0;
        }
        let matched = if lesson.id == self.current_lesson().id {
            let (_, _, matched, _, _, _) = aggregate_sessions_stats(&self.file_sessions);
            matched
        } else {
            self.lesson_matched_cache
                .get(&lesson.id)
                .copied()
                .unwrap_or(0)
        };
        ((matched.min(total) * 100) / total).min(100)
    }

    pub(crate) fn select_lesson(
        &mut self,
        chapter_idx: usize,
        lesson_idx: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(course) = self.active_course.clone() else {
            return;
        };
        let Some(next_lesson) = course
            .chapters
            .get(chapter_idx)
            .and_then(|ch| ch.lessons.get(lesson_idx))
        else {
            return;
        };

        let prev_id = self.current_lesson().id.clone();
        let (_, _, prev_matched, _, _, _) = aggregate_sessions_stats(&self.file_sessions);
        self.lesson_matched_cache
            .insert(prev_id.clone(), prev_matched);
        let prev_serialized = serialize_lesson_sessions(&self.file_sessions);
        if prev_serialized.is_empty() {
            self.saved_files_by_lesson.remove(&prev_id);
        } else {
            self.saved_files_by_lesson.insert(prev_id, prev_serialized);
        }

        self.code_selection.clear();
        self.challenge.close();
        self.selected_chapter = chapter_idx;
        self.tutor_feedback.reset();
        self.checkpoint_pause.reset();
        self.book_full = false;
        self.workshop = Default::default();
        self.recall_choice = None;
        self.recall_folded = false;
        self.branch_index = 0;
        self.trace_step = 0;
        self.reading_page = None;
        self.book_search = Default::default();
        self.selected_lesson = lesson_idx;
        self.expanded_chapter = Some(chapter_idx);
        self.selector_open = false;

        let saved_files = self.saved_files_by_lesson.get(&next_lesson.id);
        let (sessions, active_typing_file) =
            build_lesson_sessions(&course, chapter_idx, lesson_idx, saved_files, None);
        self.file_sessions = sessions;
        self.active_typing_file = active_typing_file;
        self.compiler_error_lines.clear();
        self.compiler_error_map.clear();

        self.clear_note_hover();
        self.viewing_file = None;
        self.readonly_editor = None;
        self.preview_open = false;
        self.preview_check_status = PreviewCheckStatus::Idle;
        self.stop_gpui_app();
        self.cancel_active_run();
        self.terminal_status = "IDLE".into();
        self.terminal_output = "Run the lesson to see its output.".into();
        self.pending_terminal_scroll = true;
        self.code_scroll.set_offset(point(px(0.0), px(0.0)));
        self.pending_scroll_sync = true;
        let supports_preview = course.runner_kind.supports_live_preview();
        let next_lesson_id = next_lesson.id.clone();
        let next_lesson_title = next_lesson.title.clone();
        let next_lesson_subtitle = next_lesson.subtitle.clone();
        if self.active_course().slug == "rust-the-book"
            && self
                .all_progress
                .workshop
                .discoveries
                .contains(&next_lesson_id)
        {
            self.workshop.restore(&next_lesson_id);
        }
        self.preview_docked = supports_preview
            && PreviewView::should_auto_open_live_preview(&next_lesson_id, chapter_idx);
        self.preview_view.update(cx, |v, cx| {
            v.set_lesson(
                chapter_idx,
                lesson_idx,
                next_lesson_id,
                next_lesson_title,
                next_lesson_subtitle,
                cx,
            );
            v.set_docked(self.preview_docked, cx);
        });
        self.sync_live_preview(cx);
        self.persist_progress();
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    fn files_contain_main(files: &BTreeMap<String, String>) -> bool {
        files.values().any(|source| source.contains("fn main()"))
    }

    fn preview_empty_lesson(typed_chars: usize) -> bool {
        typed_chars == 0
    }

    fn assemble_lesson_files(&self) -> BTreeMap<String, String> {
        let mut files = BTreeMap::new();
        for (path, raw_src) in self.current_lesson().resolved_files() {
            files.insert(path, strip_source_annotations(&raw_src));
        }
        for (path, session) in &self.file_sessions {
            files.insert(path.clone(), session.assemble_source());
        }
        files
    }

    pub(crate) fn trigger_run(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let course = self.active_course();
        let course_slug = course.slug.clone();
        let runner_kind = course.runner_kind;
        let runner_config = course.runner_config.clone();
        let project_name = course.project_root_name().to_string();
        let bin_name = runner_config
            .bin_name
            .clone()
            .unwrap_or_else(|| project_name.clone());

        let lesson = self.current_lesson();
        let chapter_idx = self.selected_chapter;
        let lesson_idx = self.selected_lesson;
        let lesson_id = lesson.id.clone();
        let lesson_title = lesson.title.clone();
        let lesson_subtitle = lesson.subtitle.clone();

        // Run the authored program when the learner has not typed anything yet. Running the
        // empty typing buffers would compile an empty crate (`cargo check --lib`) and greet a
        // first-time learner with "no library targets found".
        let authored_files: BTreeMap<String, String> = lesson
            .resolved_files()
            .into_iter()
            .map(|(path, source)| (path, strip_source_annotations(&source)))
            .collect();
        let (typed_chars, target_chars, _, errors, _, done) =
            aggregate_sessions_stats(&self.file_sessions);
        let guide = self.tutor_guidance(done);
        let no_typing_required = target_chars == 0 && guide.is_some();
        let previewing = !no_typing_required && Self::preview_empty_lesson(typed_chars);
        let is_bin = Self::files_contain_main(&authored_files);
        let files_to_compile = if previewing {
            authored_files
        } else {
            self.assemble_lesson_files()
        };
        let preview_note = if previewing {
            "note: lesson preview — running the authored program until you type a line.\n"
        } else {
            ""
        };

        self.cancel_active_run();
        self.terminal_open = true;
        self.terminal_running = true;
        let learner_run =
            !previewing && (done || no_typing_required) && errors == 0 && guide.is_some();
        if learner_run {
            self.tutor_run = tutor::Run::Running;
        }
        let my_gen = self.run_generation;
        let cancel = Arc::new(AtomicBool::new(false));
        self.run_cancel = Some(cancel.clone());
        self.terminal_status = "RUNNING".into();
        self.selector_open = false;
        self.preview_open = false;
        self.preview_check_status = PreviewCheckStatus::Checking;
        self.sync_preview_dock_state(cx);
        self.sync_live_preview(cx);
        self.compiler_error_lines.clear();
        self.compiler_error_map.clear();
        for session in self.file_sessions.values_mut() {
            session.compiler_error_lines.clear();
        }

        let cmd_label = match (runner_kind, is_bin) {
            (RunnerKind::None, _) => format!("codestep verify {lesson_id}"),
            (RunnerKind::RustCli, true) => format!("cargo run --bin {bin_name}"),
            (_, true) => format!("cargo check --bin {bin_name}"),
            (_, false) => "cargo check --lib".to_string(),
        };
        let prefix = format!("> {cmd_label}\n{preview_note}");
        let live_terminal = if runner_kind == RunnerKind::RustCli && is_bin {
            let terminal = self.open_terminal_view(&prefix, window, cx);
            Some(terminal)
        } else {
            self.terminal_view = None;
            None
        };
        self.live_terminal = live_terminal.clone();
        self.terminal_output = format!("{prefix}Starting Cargo…").into();
        self.pending_scroll_sync = true;
        self.pending_terminal_scroll = true;
        if let Some(terminal) = live_terminal.clone() {
            // Keep a plain transcript for the Copy button and compiler error
            // links. The embedded view independently paints the live grid.
            cx.spawn(async move |this, cx| {
                let mut revision = 0;
                loop {
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(120))
                        .await;
                    let snapshot = terminal.snapshot_since(revision);
                    let active = this.update(cx, |view, cx| {
                        if view.run_generation != my_gen || !view.terminal_running {
                            return false;
                        }
                        if let Some((new_revision, text)) = snapshot {
                            revision = new_revision;
                            view.terminal_output = format!("{prefix}{text}").into();
                            cx.notify();
                        }
                        true
                    });
                    if !matches!(active, Ok(true)) {
                        break;
                    }
                }
            })
            .detach();
        } else {
            window.focus(&self.focus_handle, cx);
        }
        cx.notify();

        let course_slug_check = course_slug.clone();
        let run_lock = self.run_lock.clone();
        let task = cx.spawn(async move |this, cx| {
            let lesson_title_bg = lesson_title.clone();
            let Some((result, cargo_lock)) = cx
                .background_spawn(async move {
                    // A restart must let the cancelled worker release the shared
                    // Cargo project before writing the next run's source files.
                    let _guard = run_lock.lock().unwrap_or_else(|err| err.into_inner());
                    if cancel.load(Ordering::Relaxed) {
                        return None;
                    }
                    let result = if let Some(terminal) = live_terminal.as_ref() {
                        sandbox::run_course_interactive(
                            &course_slug, &runner_config, &files_to_compile, &lesson_title_bg,
                            cancel, terminal,
                        )
                    } else {
                        sandbox::run_course_check_files(
                            &course_slug, runner_kind, &runner_config, &files_to_compile, is_bin,
                            &lesson_title_bg, cancel,
                        )
                    };
                    let cargo_lock = if result.ok {
                        sandbox::capture_cargo_lock(&course_slug, runner_kind, &runner_config)
                    } else {
                        None
                    };
                    Some((result, cargo_lock))
                })
                .await
            else {
                return;
            };

            let _ = this.update(cx, |view, cx| {
                if view.run_generation != my_gen || result.cancelled {
                    return;
                }
                view.run_task = None;
                view.run_cancel = None;
                view.live_terminal = None;
                if !result.ok {
                    // Failed builds use the transcript so rustc file/line
                    // links remain clickable and setup errors are visible.
                    view.terminal_view = None;
                }
                view.pending_terminal_scroll |= view.terminal_at_bottom();
                view.terminal_running = false;
                let still_same_lesson = view.screen == AppScreen::Workspace
                    && view
                        .active_course
                        .as_ref()
                        .is_some_and(|c| c.slug == course_slug_check)
                    && view.selected_chapter == chapter_idx
                    && view.selected_lesson == lesson_idx;
                if !still_same_lesson {
                    view.terminal_status = "IDLE".into();
                    cx.notify();
                    return;
                }

                if let Some(cargo_lock) = cargo_lock {
                    view.cargo_lock_snapshots
                        .insert(course_slug_check.clone(), cargo_lock);
                }
                view.compiler_error_map = result.error_map.clone();
                let single_file = view.file_sessions.len() == 1;
                for (path, session) in &mut view.file_sessions {
                    if let Some(lines) = result.error_map.get(path) {
                        session.set_compiler_error_lines_1based(lines);
                    } else if single_file && !result.error_lines.is_empty() {
                        session.set_compiler_error_lines_1based(&result.error_lines);
                    } else {
                        session.compiler_error_lines.clear();
                    }
                }
                view.sync_active_compiler_errors();

                let (_, _, errors, _, done) = view.stats();
                view.tutor_run = if learner_run
                    && result.ok
                    && tutor::saw_expected_output(&lesson_id, &result.output)
                {
                    tutor::Run::Passed
                } else {
                    tutor::Run::Idle
                };
                let output = if preview_note.is_empty() {
                    result.output
                } else {
                    format!("{preview_note}{}", result.output)
                };
                if result.ok && (done || no_typing_required) && errors == 0 && !previewing {
                    view.terminal_status = "EXIT 0".into();
                    view.terminal_output = output.into();
                    view.preview_check_status = PreviewCheckStatus::Passed;
                    if runner_kind.supports_live_preview() {
                        view.preview_view.update(cx, |v, cx| {
                            v.set_lesson(
                                chapter_idx,
                                lesson_idx,
                                lesson_id,
                                lesson_title,
                                lesson_subtitle,
                                cx,
                            )
                        });
                        if !view.preview_docked {
                            view.preview_open = true;
                        }
                        view.sync_preview_dock_state(cx);
                        view.sync_live_preview(cx);
                    }
                } else if result.ok {
                    view.terminal_status = if previewing {
                        "PREVIEW OK".into()
                    } else {
                        "EXIT 0".into()
                    };
                    view.preview_check_status = PreviewCheckStatus::Passed;
                    view.sync_live_preview(cx);
                    view.terminal_output = format!(
                        "{output}note: check passed — finish the remaining lesson lines to complete this lesson.\n"
                    )
                    .into();
                } else {
                    view.terminal_status = "FAILED".into();
                    view.preview_check_status = PreviewCheckStatus::Failed;
                    view.sync_live_preview(cx);
                    view.terminal_output = output.into();
                }
                cx.notify();
            });
        });
        self.run_task = Some(task);
    }

    pub(crate) fn move_cursor(&mut self, line_idx: usize, col: usize) {
        let Some(session) = self.active_session_mut() else {
            return;
        };
        if line_idx >= session.lines.len() || !session.lines[line_idx].is_editable() {
            return;
        }
        session.move_cursor(line_idx, col);
        self.request_scroll_sync();
    }

    pub(crate) fn jump_to_file_line_col(
        &mut self,
        raw_path: &str,
        line_1based: usize,
        col_1based: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let normalized = raw_path.trim().replace('\\', "/");
        let stripped = normalized.strip_prefix("./").unwrap_or(&normalized);

        let matched_session_path = if self.file_sessions.contains_key(stripped) {
            Some(stripped.to_string())
        } else {
            self.file_sessions
                .keys()
                .find(|k| stripped.ends_with(&format!("/{k}")))
                .cloned()
        };

        if let Some(target_path) = matched_session_path {
            if self.active_typing_file != target_path || self.viewing_file.is_some() {
                self.open_project_file(&target_path, window, cx);
            }
            let display_idx = self
                .active_session()
                .and_then(|s| s.display_index_for_compiled_line(line_1based));
            if let Some(target_line) = display_idx {
                self.move_cursor(target_line, col_1based.saturating_sub(1));
            }
            window.focus(&self.focus_handle, cx);
            return;
        }

        let resolved_files = self.current_lesson().resolved_files();
        let matched_readonly_path = if resolved_files.contains_key(stripped)
            || self
                .active_course()
                .runner_config
                .extra_files
                .contains_key(stripped)
        {
            Some(stripped.to_string())
        } else {
            resolved_files
                .keys()
                .chain(self.active_course().runner_config.extra_files.keys())
                .find(|k| stripped.ends_with(&format!("/{k}")))
                .cloned()
        };

        if let Some(readonly_path) = matched_readonly_path {
            self.open_project_file(&readonly_path, window, cx);
            return;
        }

        // Legacy single-file lesson routed to src/main.rs or src/lib.rs in the sandbox.
        if self.file_sessions.len() == 1
            && (stripped == "src/main.rs"
                || stripped == "src/lib.rs"
                || stripped.ends_with("/src/main.rs")
                || stripped.ends_with("/src/lib.rs"))
        {
            self.viewing_file = None;
            self.readonly_editor = None;
            let display_idx = self
                .active_session()
                .and_then(|s| s.display_index_for_compiled_line(line_1based));
            if let Some(target_line) = display_idx {
                self.move_cursor(target_line, col_1based.saturating_sub(1));
            }
            window.focus(&self.focus_handle, cx);
        }
    }

    /// The app-wide Tab action runs before raw key handlers. Claim bare Tab
    /// only when the guided editor or a live terminal actually owns focus.
    fn route_workspace_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.settings_open
            || self.screen != AppScreen::Workspace
            || self.challenge_is_open()
            || self.preview_open
            || self.selector_open
        {
            return false;
        }
        if self.terminal_open
            && self.terminal_focus.is_focused(window)
            && let Some(terminal) = &self.live_terminal
        {
            terminal.write(vec![b'\t']);
            self.pending_terminal_scroll = true;
            cx.notify();
            return true;
        }
        if self.viewing_file.is_some()
            || !self.focus_handle.is_focused(window)
            || self.active_session().is_none_or(|session| {
                session
                    .lines
                    .get(session.cursor_line)
                    .is_none_or(|line| !line.is_editable())
            })
        {
            return false;
        }

        self.code_selection.clear();
        self.edit_with_lesson_notes(TypingSession::handle_tab);
        self.on_typing_buffer_changed(cx);
        cx.notify();
        true
    }

    fn handle_lesson_navigation(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let forward = match shortcuts::lesson_navigation(&event.keystroke) {
            Some(shortcuts::LessonNavigation::Previous) => false,
            Some(shortcuts::LessonNavigation::Next) => true,
            None => return false,
        };
        self.navigate_practice(forward, window, cx);
        true
    }

    pub(crate) fn next_practice_label(&self) -> Option<&'static str> {
        if !self.challenge_is_open()
            && self
                .challenge_after(self.selected_chapter, self.selected_lesson)
                .is_some()
        {
            Some("Next Challenge")
        } else {
            self.next_lesson_target().map(|(_, _, label)| label)
        }
    }

    pub(crate) fn navigate_practice(
        &mut self,
        forward: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if forward {
            if !self.challenge_is_open()
                && let Some(entry) =
                    self.challenge_after(self.selected_chapter, self.selected_lesson)
            {
                self.open_challenge_entry(entry, window, cx);
                return;
            }
            if let Some((chapter, lesson, _)) = self.next_lesson_target() {
                self.select_lesson(chapter, lesson, window, cx);
            }
        } else if self.challenge_is_open() {
            self.select_lesson(self.selected_chapter, self.selected_lesson, window, cx);
        } else if let Some((chapter, lesson)) = self.prev_lesson_target() {
            if let Some(entry) = self.challenge_after(chapter, lesson) {
                self.open_challenge_entry(entry, window, cx);
            } else {
                self.select_lesson(chapter, lesson, window, cx);
            }
        }
    }

    fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.searching_book() && !self.focus_handle.is_focused(window) {
            if event.keystroke.key == "escape" {
                self.close_index(window, cx);
            }
            return;
        }
        if self.selector_open && event.keystroke.key != "escape" {
            return;
        }
        if self.handle_lesson_navigation(event, window, cx) {
            return;
        }
        if !event.is_held
            && self.focus_handle.is_focused(window)
            && !self.preview_open
            && self.viewing_file.is_none()
            && !self.settings_open
            && self.recall_key(&event.keystroke, cx)
        {
            cx.stop_propagation();
            return;
        }
        let mods = &event.keystroke.modifiers;
        if (mods.control || mods.platform)
            && !mods.alt
            && !mods.shift
            && event.keystroke.key == "c"
            && self.focus_handle.is_focused(window)
            && !self.preview_open
            && !self.selector_open
            && self.viewing_file.is_none()
            && let Some(text) = self
                .active_session()
                .and_then(|session| self.code_selection.text(session))
        {
            cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
            cx.stop_propagation();
            return;
        }
        if (mods.control || mods.platform) && !mods.alt {
            match event.keystroke.key.as_str() {
                "`" | "~" => {
                    self.terminal_open = !self.terminal_open;
                    self.pending_scroll_sync = true;
                    cx.notify();
                    return;
                }
                _ => {}
            }
        }
        if mods.control && !mods.alt && !mods.platform && event.keystroke.key.as_str() == "w" {
            if self.preview_open || self.viewing_file.is_some() {
                return;
            }
            self.code_selection.clear();
            if let Some(session) = self.active_session_mut() {
                session.handle_ctrl_w();
            }
            self.clear_note_hover();
            self.on_typing_buffer_changed(cx);
            cx.notify();
            return;
        }
        if mods.control || mods.platform || mods.alt {
            return;
        }

        if event.keystroke.key == "f2"
            && !self.preview_open
            && self.viewing_file.is_none()
            && self.focus_handle.is_focused(window)
        {
            self.open_keyboard_notes(window, cx);
            cx.stop_propagation();
            return;
        }
        if event.keystroke.key.as_str() == "escape" {
            if self.preview_open {
                self.set_preview_modal(false, window, cx);
            } else if self.selector_open {
                self.selector_open = false;
                window.focus(&self.focus_handle, cx);
                cx.notify();
            } else if self.viewing_file.is_some() {
                self.viewing_file = None;
                self.readonly_editor = None;
                self.pending_scroll_sync = true;
                window.focus(&self.focus_handle, cx);
                cx.notify();
            } else if self.code_selection.clear() {
                cx.notify();
            }
            return;
        }

        if self.preview_open || self.viewing_file.is_some() {
            return;
        }

        if self.code_selection.clear() {
            cx.notify();
        }
        match event.keystroke.key.as_str() {
            "left" => {
                if let Some(session) = self.active_session_mut() {
                    session.move_left();
                }
                self.request_scroll_sync();
                cx.notify();
                return;
            }
            "right" => {
                if let Some(session) = self.active_session_mut() {
                    session.move_right();
                }
                self.request_scroll_sync();
                cx.notify();
                return;
            }
            "up" => {
                if let Some(session) = self.active_session_mut() {
                    session.move_up();
                }
                self.request_scroll_sync();
                cx.notify();
                return;
            }
            "down" => {
                if let Some(session) = self.active_session_mut() {
                    session.move_down();
                }
                self.request_scroll_sync();
                cx.notify();
                return;
            }
            "home" => {
                if let Some(session) = self.active_session_mut() {
                    session.move_home();
                }
                self.request_scroll_sync();
                cx.notify();
                return;
            }
            "end" => {
                if let Some(session) = self.active_session_mut() {
                    session.move_end();
                }
                self.request_scroll_sync();
                cx.notify();
                return;
            }
            "backspace" => {
                if let Some(session) = self.active_session_mut() {
                    session.handle_backspace();
                }
                self.clear_note_hover();
                self.on_typing_buffer_changed(cx);
                cx.notify();
                return;
            }
            "delete" => {
                if let Some(session) = self.active_session_mut() {
                    session.handle_delete();
                }
                self.clear_note_hover();
                self.on_typing_buffer_changed(cx);
                cx.notify();
                return;
            }
            "enter" => {
                if let Some(session) = self.active_session_mut() {
                    session.handle_enter();
                }
                self.clear_note_hover();
                self.on_typing_buffer_changed(cx);
                cx.notify();
                return;
            }
            _ => {}
        }

        if let Some(ch_str) = event.keystroke.key_char.as_deref() {
            self.edit_with_lesson_notes(|session| {
                for ch in ch_str.chars().filter(|ch| !ch.is_control()) {
                    session.handle_char(ch);
                }
            });
            self.on_typing_buffer_changed(cx);
            cx.notify();
        } else if event.keystroke.key.as_str() == "space" {
            self.edit_with_lesson_notes(|session| session.handle_char(' '));
            self.on_typing_buffer_changed(cx);
            cx.notify();
        }
    }

    pub(crate) fn stats(&self) -> (usize, usize, usize, usize, bool) {
        let (typed, total, _matched, errors, accuracy, done) =
            aggregate_sessions_stats(&self.file_sessions);
        (typed, total, errors, accuracy, done)
    }

    fn render_docked_preview(&self) -> impl IntoElement {
        div()
            .id("docked-live-preview")
            .size_full()
            .min_w_0()
            .min_h_0()
            .bg(rgb(self.app_palette().panel))
            .border_1()
            .border_color(rgb(self.app_palette().line))
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(self.preview_view.clone())
    }

    fn render_preview_overlay(
        &self,
        metrics: &LayoutMetrics,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let app_colors = self.app_palette();
        let course_title = self.active_course().title.clone();
        let lesson = self.current_lesson();
        let backdrop_pad = if metrics.tier == ScreenTier::Compact {
            px(12.0)
        } else {
            px(24.0)
        };
        let card_pad = if metrics.tier == ScreenTier::Compact {
            px(12.0)
        } else {
            px(16.0)
        };

        div().absolute().inset_0().child(
            deferred(
                div()
                    .id("preview-backdrop")
                    .occlude()
                    .size_full()
                    .bg(rgba(0x05070bcc))
                    .flex()
                    .items_center()
                    .justify_center()
                    .p(backdrop_pad)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, window, cx| {
                            this.set_preview_modal(false, window, cx);
                        }),
                    )
                    .child(
                        div()
                            .id("preview-modal-card")
                            .occlude()
                            .w(px(metrics.preview_modal_w))
                            .h(px(metrics.preview_modal_h))
                            .p(card_pad)
                            .bg(rgb(app_colors.canvas))
                            .border_1()
                            .border_color(rgb(app_colors.line))
                            .shadow_lg()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|_, _, _, cx| {
                                    cx.stop_propagation();
                                }),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .pb_2()
                                    .border_b_1()
                                    .border_color(rgb(app_colors.line))
                                    .flex_shrink_0()
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .min_w_0()
                                            .flex_1()
                                            .gap_2()
                                            .child(
                                                Tag::success().outline().small().child("RUNNING"),
                                            )
                                            .child(
                                                div()
                                                    .min_w_0()
                                                    .truncate()
                                                    .text_sm()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(rgb(app_colors.text))
                                                    .child(format!(
                                                        "{} · {} ({})",
                                                        course_title,
                                                        lesson.title,
                                                        lesson.active_file
                                                    )),
                                            ),
                                    )
                                    .child(
                                        Button::new("preview-close-btn")
                                            .rounded(px(0.0))
                                            .secondary()
                                            .small()
                                            .icon(IconName::Close)
                                            .label("Close")
                                            .tooltip("Close preview (Esc)")
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.set_preview_modal(false, window, cx);
                                            })),
                                    ),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_h_0()
                                    .min_w_0()
                                    .child(self.preview_view.clone()),
                            ),
                    ),
            )
            .with_priority(10),
        )
    }

    fn start_code_selection(
        &mut self,
        cell: Cell,
        caret: Option<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.code_selection.begin(cell);
        self.clear_note_hover();
        if let Some(col) = caret {
            self.move_cursor(cell.0, col);
        }
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    fn drag_code_selection(
        &mut self,
        cell: Cell,
        event: &gpui::MouseMoveEvent,
        cx: &mut Context<Self>,
    ) {
        if !event.dragging() {
            self.code_selection.end();
        } else if self.code_selection.update(cell) {
            cx.notify();
        }
        cx.stop_propagation();
    }

    fn code_cell_mouse(
        &self,
        el: gpui::Div,
        cell: Cell,
        editable: bool,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        el.cursor_text()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    this.start_code_selection(cell, editable.then_some(cell.1), window, cx);
                }),
            )
            .when(self.code_selection.dragging(), |el| {
                el.on_mouse_move(cx.listener(move |this, event, _, cx| {
                    this.drag_code_selection(cell, event, cx);
                }))
            })
    }

    fn render_line(
        &self,
        session: &TypingSession,
        line_idx: usize,
        line: &LineSpec,
        rail: Option<CheckpointRail>,
        metrics: &LayoutMetrics,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let palette = chrome::editor_palette(self.all_progress.app_theme());
        let is_editable = line.is_editable();
        let is_removed = line.kind == codestep::syntax::LineKind::Removed;
        let is_active_line = is_editable && line_idx == session.cursor_line;
        let actual_chars: Vec<char> = if !is_editable {
            Vec::new()
        } else {
            session
                .line_buffers
                .get(line_idx)
                .map_or_else(Vec::new, |s| s.chars().collect())
        };
        let target_chars: Vec<char> = if !is_editable {
            Vec::new()
        } else {
            session
                .target_lines
                .get(line_idx)
                .map_or_else(Vec::new, |s| s.chars().collect())
        };
        let has_typing_err = session.line_has_typing_error(line_idx);
        let has_compiler_err = self.compiler_error_lines.contains(&line_idx)
            && session.compiler_error_lines.contains(&line_idx);
        let line_has_error = has_typing_err || has_compiler_err;

        let active_skip_end_span = if is_active_line {
            session
                .active_skip_run()
                .map(|(_, _, end_span_idx, _)| end_span_idx)
        } else {
            None
        };

        let mut span_elements = Vec::new();
        let mut col = 0usize;
        let mut span_idx = 0usize;

        while span_idx < line.spans.len() {
            let first_span = &line.spans[span_idx];
            let group_info = first_span
                .note_group
                .and_then(|gid| first_span.note.as_ref().map(|n| (gid, n.clone())));
            let group_end = if let Some((gid, _)) = &group_info {
                let mut end = span_idx + 1;
                while end < line.spans.len() && line.spans[end].note_group == Some(*gid) {
                    end += 1;
                }
                end
            } else {
                span_idx + 1
            };

            let mut char_elements = Vec::new();

            for (offset, span) in line.spans[span_idx..group_end].iter().enumerate() {
                let cur_idx = span_idx + offset;

                for target_ch in span.text.chars() {
                    let c = col;
                    col += 1;
                    let cell = Cell(line_idx, c);
                    let selected = !is_removed
                        && (!is_editable || c < actual_chars.len())
                        && self.code_selection.includes(cell);
                    if !is_editable {
                        let ch_el = div()
                            .border_b_2()
                            .border_color(rgba(0x00000000))
                            .text_color(rgb(palette.syntax_color(span)))
                            .when(group_info.is_some(), |el| el.cursor_pointer())
                            .child(target_ch.to_string());
                        let ch_el = if is_removed {
                            ch_el
                        } else {
                            self.code_cell_mouse(
                                ch_el.when(selected, |el| el.bg(rgba(palette.selection))),
                                cell,
                                false,
                                cx,
                            )
                        };
                        char_elements
                            .push(ch_el.when(group_info.is_some(), |el| el.cursor_pointer()));
                        continue;
                    }

                    let is_cursor = is_active_line && c == session.cursor_col;
                    let (display_ch, text_color, is_err) =
                        if let Some(&actual_ch) = actual_chars.get(c) {
                            if actual_ch == target_ch {
                                (actual_ch, palette.syntax_color(span), false)
                            } else {
                                // Show what the learner ACTUALLY typed; render wrong spaces as `·` so they are never invisible.
                                let visible = if actual_ch == ' ' { '·' } else { actual_ch };
                                (visible, palette.error, true)
                            }
                        } else {
                            (target_ch, palette.ghost, false)
                        };

                    let mut ch_el = div()
                        .border_b_2()
                        .border_color(if is_err {
                            rgb(palette.error)
                        } else {
                            rgba(0x00000000)
                        })
                        .when(is_err, |el| el.bg(rgba((palette.error << 8) | 0x33)))
                        .text_color(rgb(text_color))
                        .child(display_ch.to_string());

                    if is_cursor {
                        ch_el = ch_el
                            .bg(rgba(palette.caret_fill))
                            .border_color(rgb(palette.accent));
                    }

                    char_elements.push(
                        self.code_cell_mouse(
                            ch_el.when(selected, |el| el.bg(rgba(palette.selection))),
                            cell,
                            true,
                            cx,
                        )
                        .when(group_info.is_some(), |el| el.cursor_pointer()),
                    );
                }

                if active_skip_end_span == Some(cur_idx) {
                    char_elements.push(
                        div()
                            .ml_1()
                            .px_1()
                            .bg(rgba(palette.caret_fill))
                            .border_b_2()
                            .border_color(rgb(palette.warning))
                            .text_color(rgb(palette.warning))
                            .text_xs()
                            .child("⇥"),
                    );
                }
            }

            if let Some((note_group, note)) = group_info {
                let group_id: SharedString = format!("tok-{line_idx}-{note_group}").into();
                // Notes are not diagnostics. Keep their visual cues separate
                // from error and warning colors, even for imported courses.
                let accent = palette.accent;
                let key = (line_idx, note_group);
                let is_hovered = !self.code_selection.dragging() && self.hovered_note == Some(key);
                let token_el = div()
                    .id(group_id)
                    .relative()
                    .cursor_pointer()
                    .flex()
                    .flex_row()
                    .border_b_1()
                    .border_color(rgba(if is_hovered {
                        (accent << 8) | 0xa8
                    } else {
                        (palette.gutter << 8) | 0x86
                    }))
                    .when(is_hovered, |el| el.bg(rgba((accent << 8) | 0x0d)))
                    .on_hover(cx.listener(move |this, hovered: &bool, _window, cx| {
                        if *hovered && !this.code_selection.dragging() {
                            this.hovered_note = Some(key);
                            cx.notify();
                        } else if this.hovered_note == Some(key) {
                            this.clear_note_hover();
                            cx.notify();
                        }
                    }))
                    .children(char_elements)
                    .when(is_hovered, |el| {
                        el.child(self.render_note_popover(line_idx, note_group, &note, metrics, cx))
                    });

                span_elements.push(token_el.into_any_element());
            } else {
                let plain_el = div()
                    .flex()
                    .flex_row()
                    .border_b_1()
                    .border_color(rgba(0x00000000))
                    .children(char_elements);
                span_elements.push(plain_el.into_any_element());
            }

            span_idx = group_end;
        }

        // Render any extra characters typed past the end of the target line in visible red!
        if is_editable && actual_chars.len() > target_chars.len() {
            for (extra_offset, &extra_ch) in actual_chars[target_chars.len()..].iter().enumerate() {
                let c = target_chars.len() + extra_offset;
                let is_cursor = is_active_line && c == session.cursor_col;
                let visible = if extra_ch == ' ' { '·' } else { extra_ch };
                let mut el = div()
                    .border_b_2()
                    .border_color(rgb(palette.error))
                    .bg(rgba((palette.error << 8) | 0x33))
                    .text_color(rgb(palette.error))
                    .child(visible.to_string());
                if is_cursor {
                    el = el
                        .bg(rgba(palette.caret_fill))
                        .border_color(rgb(palette.accent));
                }
                let cell = Cell(line_idx, c);
                let el = el.when(self.code_selection.includes(cell), |el| {
                    el.bg(rgba(palette.selection))
                });
                span_elements.push(self.code_cell_mouse(el, cell, true, cx).into_any_element());
            }
        }

        // Render end-of-line caret when cursor sits at the end of the line.
        if is_active_line && session.cursor_col >= target_chars.len().max(actual_chars.len()) {
            span_elements.push(
                div()
                    .bg(rgba(palette.caret_fill))
                    .border_b_2()
                    .border_color(rgb(palette.accent))
                    .child(" ")
                    .into_any_element(),
            );
        }

        if let Some(comment) = session.comment_suffix(line_idx) {
            span_elements.push(
                div()
                    .pl_2()
                    .text_color(rgb(palette.comment))
                    .child(comment.trim_start().to_owned())
                    .into_any_element(),
            );
        }

        let line_num_label = format!("{:02}", line_idx + 1);
        let line_num_color = if line_has_error {
            palette.error
        } else if is_active_line {
            palette.accent
        } else {
            palette.gutter
        };

        let line_height = (self.code_font_px * 1.85).max(20.0) * self.app_scale();
        let line_num_px = (self.code_font_px - 2.0).max(10.0) * self.app_scale();
        let (err_col_w, line_num_w, _) = editor_gutter_metrics(self.code_font_px);
        let line_id: SharedString = format!("code-line-{line_idx}").into();

        div()
            .id(line_id)
            .relative()
            .flex()
            .flex_row()
            .items_start()
            .min_h(px(line_height))
            .px_1p5()
            .border_l_2()
            .border_color(rgba(0x00000000))
            .when(line_has_error, |el| {
                el.bg(rgba((palette.error << 8) | 0x14))
            })
            .when(is_active_line && !line_has_error, |el| {
                el.bg(rgba(palette.active_line))
            })
            .when(!is_removed, |el| {
                let end_col = session
                    .line_buffers
                    .get(line_idx)
                    .map_or(0, |s| s.chars().count());
                let cell = Cell(line_idx, end_col);
                el.on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, window, cx| {
                        this.start_code_selection(cell, is_editable.then_some(end_col), window, cx);
                    }),
                )
                .when(self.code_selection.dragging(), |el| {
                    el.on_mouse_move(cx.listener(move |this, event, _, cx| {
                        this.drag_code_selection(cell, event, cx);
                    }))
                })
            })
            .gap_2()
            .when_some(rail, |row, rail| {
                let inset = px((2.0 * self.app_scale()).max(1.0));
                let marker = div()
                    .id("lesson-gutter-marker")
                    .absolute()
                    .left(px(self.app_scale()))
                    .top(inset)
                    .bottom(inset)
                    .w(px((2.0 * self.app_scale()).max(1.0)))
                    .bg(rgba((palette.accent << 8) | 0xa0));
                let marker = if let Some(sequence) = rail.pulse {
                    marker
                        .with_animation(
                            ("checkpoint-rail-pulse", sequence),
                            Animation::new(Duration::from_millis(700)),
                            move |marker, phase| {
                                let alpha = 160 + (95.0 * (1.0 - phase).powi(2)) as u32;
                                marker.bg(rgba((palette.accent << 8) | alpha))
                            },
                        )
                        .into_any_element()
                } else {
                    marker.into_any_element()
                };
                row.child(marker)
            })
            .child(
                div()
                    .w(px(err_col_w * self.app_scale()))
                    .flex_shrink_0()
                    .pt_0p5()
                    .text_size(px(line_num_px))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(palette.error))
                    .child(if line_has_error { "✕" } else { "" }),
            )
            .child(
                div()
                    .w(px(line_num_w * self.app_scale()))
                    .flex_shrink_0()
                    .pt_0p5()
                    .text_size(px(line_num_px))
                    .text_color(rgb(line_num_color))
                    .child(line_num_label),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .whitespace_nowrap()
                    .items_center()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(self.scaled_code_font()))
                    .children(span_elements),
            )
    }

    fn render_lesson_status(
        &self,
        total: usize,
        matched: usize,
        errors: usize,
        is_readonly: bool,
        compact: bool,
    ) -> impl IntoElement {
        let app_colors = self.app_palette();
        let pct = matched
            .saturating_mul(100)
            .checked_div(total)
            .unwrap_or(0)
            .min(100);
        let line_pos = (!is_readonly && !compact)
            .then(|| {
                self.active_session()
                    .map(|s| format!("Ln {}, Col {}", s.cursor_line + 1, s.cursor_col + 1))
            })
            .flatten();
        let build_errors = !self.compiler_error_map.is_empty();
        div()
            .flex()
            .items_center()
            .flex_wrap()
            .gap_x_3()
            .gap_y_1()
            .text_xs()
            .text_color(rgb(app_colors.muted))
            .when(
                compact && total > 0 && errors == 0 && !build_errors,
                |row| row.child(format!("{pct}%")),
            )
            .when(!compact && total > 0, |row| {
                row.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(div().w(px(64.0)).h(px(4.0)).bg(rgb(app_colors.line)).child(
                            div().h_full().w(px(64.0 * pct as f32 / 100.0)).bg(rgb(
                                if pct == 100 {
                                    app_colors.success
                                } else {
                                    app_colors.accent
                                },
                            )),
                        ))
                        .child(format!("{pct}% matched")),
                )
            })
            .when(compact && (errors > 0 || build_errors), |row| {
                row.child(
                    div()
                        .text_color(rgb(app_colors.error))
                        .child(if build_errors {
                            "Build error".to_owned()
                        } else {
                            format!("{errors} err")
                        }),
                )
            })
            .when(!compact && errors > 0, |row| {
                row.child(div().text_color(rgb(app_colors.error)).child(format!(
                    "{errors} typing {}",
                    if errors == 1 { "error" } else { "errors" }
                )))
            })
            .when(!compact && build_errors, |row| {
                row.child(
                    div()
                        .text_color(rgb(app_colors.error))
                        .child("Build errors"),
                )
            })
            .when(is_readonly, |row| row.child("Read-only"))
            .when_some(line_pos, |row, pos| row.child(pos))
            .child(
                Button::new("shortcut-guide-btn")
                    .rounded(px(0.0))
                    .ghost()
                    .xsmall()
                    .label("?")
                    .accessibility_label("Keyboard shortcuts")
                    .tooltip(shortcuts::GUIDE_HINT)
                    .on_click(|_, window, cx| shortcuts::show_guide(window, cx)),
            )
    }

    fn note_markdown(&self, id: impl Into<gpui::ElementId>, text: &str, accent: u32) -> TextView {
        TextView::markdown(id, text.to_owned())
            .w_full()
            .whitespace_normal()
            .selectable(false)
            .scrollable(false)
            .markdown_extensions(MarkdownExtensions::default().raw_html(false))
            // Inline lesson notes are text, not a surface for fetching course-authored images.
            .image_source(|_| ImageSource::Custom(Arc::new(|_, _| None)))
            .inline_code_style(
                StyleRefinement::default()
                    .font_family(self.code_font_family)
                    .text_color(rgb(accent))
                    .bg(rgba((accent << 8) | 0x20))
                    .px(px(2.0)),
            )
    }

    fn tutor_guidance(&self, code_complete: bool) -> Option<tutor::Guidance> {
        let lesson = self.current_lesson();
        tutor::guidance(
            &self.active_course().slug,
            self.selected_chapter,
            &lesson.id,
            &lesson.active_file,
            &self.file_sessions,
            code_complete,
            self.tutor_run,
        )
    }

    fn toggle_checkpoint_popups(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let enabled = !self.all_progress.checkpoint_popups_enabled();
        // Record the current step before enabling, including when inspecting a
        // read-only file (where automatic checkpoint observation is suspended).
        if enabled {
            let (_, _, _, _, _, done) = aggregate_sessions_stats(&self.file_sessions);
            if let Some(guide) = self.tutor_guidance(done) {
                self.checkpoint_pause
                    .observe(guide.step, guide.complete, false);
            }
        }
        self.all_progress.checkpoint_popups = Some(enabled);
        if !enabled {
            self.dismiss_checkpoint_pause(window, cx);
        }
        self.persist_progress();
        cx.notify();
    }

    fn dismiss_checkpoint_pause(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.checkpoint_pause.dismiss() {
            window.focus(&self.focus_handle, cx);
            cx.notify();
        }
    }

    fn handle_checkpoint_pause_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.checkpoint_pause.active().is_none() {
            return false;
        }
        if !event.is_held && self.handle_workshop_key(&event.keystroke, cx) {
            cx.stop_propagation();
            return true;
        }
        if !event.is_held && self.handle_lesson_navigation(event, window, cx) {
            cx.stop_propagation();
            return true;
        }
        let mods = &event.keystroke.modifiers;
        if !event.is_held
            && !mods.control
            && !mods.platform
            && !mods.alt
            && event.keystroke.key == "escape"
        {
            self.dismiss_checkpoint_pause(window, cx);
        }
        cx.stop_propagation();
        true
    }

    fn render_checkpoint_pause(
        &self,
        guidance: &tutor::Guidance,
        sequence: usize,
        metrics: &LayoutMetrics,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let app_colors = self.app_palette();
        let max_height = (window.viewport_size().height - px(36.0)).max(px(140.0));
        let card = div()
            .id("checkpoint-reading-card")
            .occlude()
            .w_full()
            .max_w(px(540.0 * self.app_scale()))
            .max_h(max_height)
            .min_w_0()
            .flex()
            .flex_col()
            .gap_3()
            .p(px(metrics.root_pad.max(12.0)))
            .bg(rgb(app_colors.panel))
            .border_1()
            .border_color(rgb(app_colors.accent))
            .child(
                div()
                    .flex_shrink_0()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(app_colors.accent))
                    .child(format!("CHECKPOINT {}/{}", guidance.step, guidance.total)),
            )
            .child(
                div()
                    .id("checkpoint-reading-note")
                    .min_h_0()
                    .min_w_0()
                    .overflow_y_scrollbar()
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::SEMIBOLD)
                            .mb_2()
                            .child(guidance.cue.clone()),
                    )
                    .when_some(guidance.illustration, |note, kind| {
                        note.child(self.render_lesson_illustration(
                            kind,
                            lesson_illustration::Surface::Popup,
                            window,
                            cx,
                        ))
                    })
                    .when(
                        guidance.illustration.is_none() || self.workshop.revealed(),
                        |note| {
                            note.child(crate::lore::render_lore_with_style(
                                "checkpoint-reading-markdown",
                                &guidance.note,
                                false,
                                crate::lore::LoreStyle {
                                    text: app_colors.text,
                                    muted: app_colors.muted,
                                    dim: app_colors.muted,
                                    code: app_colors.info,
                                    quote: app_colors.accent,
                                    warm: app_colors.warning,
                                    mono: self.code_font_family,
                                    radius: 0.0,
                                },
                            ))
                        },
                    ),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(app_colors.muted))
                            .child("Esc to dismiss"),
                    )
                    .child(
                        Button::new("checkpoint-continue")
                            .primary()
                            .small()
                            .rounded(px(0.0))
                            .label("Continue")
                            .tooltip("Continue typing (Esc)")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.dismiss_checkpoint_pause(window, cx);
                            })),
                    ),
            )
            .with_animation(
                ("checkpoint-center-in", sequence),
                Animation::new(Duration::from_millis(200)),
                |card, phase| {
                    card.mt(px(12.0 * (1.0 - phase)))
                        .opacity(0.65 + 0.35 * phase)
                },
            );
        div().absolute().inset_0().child(
            deferred(
                div()
                    .id("checkpoint-reading-backdrop")
                    .occlude()
                    .track_focus(&self.checkpoint_focus)
                    .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                        this.handle_checkpoint_pause_key(event, window, cx);
                    }))
                    .size_full()
                    .p_4()
                    .bg(rgba(0x080911ab))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(card),
            )
            .with_priority(11),
        )
    }

    fn render_note_popover(
        &self,
        line_idx: usize,
        note_group: u32,
        note: &TokenNote,
        metrics: &LayoutMetrics,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let app_colors = self.app_palette();
        let accent = app_colors.accent;
        let open_below = line_idx < 3;
        let card_id: SharedString = format!("note-{line_idx}-{note_group}").into();
        let card = div()
            .id(card_id)
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|_, _, _, cx| {
                    cx.stop_propagation();
                }),
            )
            .w(px(metrics.tooltip_w))
            .max_w(px(metrics.tooltip_w))
            .whitespace_normal()
            .p_2p5()
            .bg(rgb(app_colors.hover))
            .border_1()
            .border_color(rgba((accent << 8) | 0x55))
            .shadow_lg()
            .flex()
            .flex_col()
            .gap_1p5()
            .when_some(note.title.as_ref(), |el, title| {
                el.child(
                    self.note_markdown("popover-note-title", title, accent)
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(app_colors.text)),
                )
            })
            .child(
                self.note_markdown("popover-note-markdown", &note.body, accent)
                    .text_xs()
                    .text_color(rgb(app_colors.muted)),
            );

        div()
            .absolute()
            .left_0()
            .when(open_below, |el| el.top_full().mt_1p5())
            .when(!open_below, |el| el.bottom_full().mb_1p5())
            .child(deferred(card).with_priority(3))
    }
}

impl Render for CodeStepApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut metrics = LayoutMetrics::from_viewport(window.viewport_size());
        let scale = self.app_scale();
        metrics.rem_px *= scale;
        metrics.root_pad *= scale;
        metrics.root_gap *= scale;
        metrics.panel_gap *= scale;
        metrics.code_card_pad *= scale;
        if (f32::from(window.rem_size()) - metrics.rem_px).abs() > 0.01 {
            window.set_rem_size(px(metrics.rem_px));
        }

        if !self.focused_once {
            self.focused_once = true;
            window.focus(&self.focus_handle, cx);
            if let Ok(slug) = std::env::var("CODESTEP_OPEN_COURSE")
                && self.installed_courses.iter().any(|c| c.slug == slug)
            {
                self.open_course(&slug, window, cx);
            }
        }

        let weak_view = cx.entity().downgrade();
        // Listen in capture before the terminal and scrollable panes consume the wheel.
        // The first child paints beneath every screen and never takes a hitbox or focus.
        let zoom_listener = canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                window.on_mouse_event(move |event: &ScrollEvent, phase, _, cx| {
                    if phase != DispatchPhase::Capture {
                        return;
                    }
                    if weak_view
                        .update(cx, |view, cx| {
                            if let Some(change) = view.zoom_wheel.route(event) {
                                if let Some(change) = change {
                                    view.change_app_zoom(change, cx);
                                }
                                true
                            } else {
                                false
                            }
                        })
                        .unwrap_or(false)
                    {
                        cx.stop_propagation();
                    }
                });
            },
        )
        .absolute()
        .size_full();

        let screen = if self.settings_open {
            self.render_settings(&metrics, cx).into_any_element()
        } else if self.screen == AppScreen::Home || self.active_course.is_none() {
            self.render_home(&metrics, cx).into_any_element()
        } else if self.challenge_is_open() {
            self.render_challenge(&metrics, window, cx)
                .into_any_element()
        } else {
            self.render_workspace(&metrics, window, cx)
                .into_any_element()
        };
        div()
            .relative()
            .size_full()
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if this.settings_open
                    || this.selector_open
                    || !this.challenge_is_open()
                    || window.has_active_dialog(cx)
                {
                    return;
                }
                if let Some(mode) = shortcuts::challenge_action(&event.keystroke) {
                    cx.stop_propagation();
                    if !event.is_held {
                        this.start_challenge_check(mode, window, cx);
                    }
                }
            }))
            .child(zoom_listener)
            .child(screen)
    }
}

impl CodeStepApp {
    fn app_palette(&self) -> &'static chrome::AppPalette {
        chrome::app_palette(self.all_progress.app_theme())
    }

    fn render_workspace(
        &mut self,
        metrics: &LayoutMetrics,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let app_colors = self.app_palette();
        let preview_width = if self.preview_docked && !self.preview_open {
            metrics.preview_docked_w
        } else {
            0.
        };
        (self.sidebar_open, self.lore_open) =
            self.dock
                .visible(metrics.vp_w, self.app_scale(), preview_width);
        let preview_collapses_files = preview_width > 0.
            && (metrics.vp_w - preview_width) / self.app_scale().max(1.)
                < layout::LORE_AUTOCOLLAPSE_WIDTH;

        if self.pending_trigger_run {
            self.pending_trigger_run = false;
            self.trigger_run(window, cx);
        }

        if self.pending_scroll_sync {
            self.pending_scroll_sync = false;
            cx.on_next_frame(window, |this, _window, cx| {
                if this.sync_scrolloff() {
                    cx.notify();
                }
            });
        }
        if self.terminal_open && self.pending_terminal_scroll {
            self.pending_terminal_scroll = false;
            self.terminal_scroll.scroll_to_bottom();
        }
        if (!self.terminal_open || self.terminal_view.is_none())
            && self.terminal_focus.is_focused(window)
        {
            window.focus(&self.focus_handle, cx);
        }

        self.sync_terminal_zoom(window, cx);
        let project_root = self.active_course().project_root_name().to_string();
        let lesson_number = self.current_lesson().number.clone();
        let active_typing_file = self.active_typing_file.clone();
        let (_, total, matched, errors, _, done) = aggregate_sessions_stats(&self.file_sessions);
        let is_readonly = self.viewing_file.is_some();
        let displayed_file = self
            .viewing_file
            .clone()
            .unwrap_or_else(|| active_typing_file.clone());
        let tutor = self.tutor_guidance(done);
        let tutor_pulse = self.tutor_feedback.observe(tutor.as_ref());
        if !is_readonly
            && !self.preview_open
            && let Some(guide) = tutor.as_ref()
            && self.checkpoint_pause.observe(
                guide.step,
                guide.complete,
                self.all_progress.checkpoint_popups_enabled(),
            )
        {
            self.clear_note_hover();
            cx.on_next_frame(window, |this, window, cx| {
                if this.checkpoint_pause.active().is_some() {
                    window.focus(&this.checkpoint_focus, cx);
                }
            });
        }
        let checkpoint_pause = self.checkpoint_pause.active();
        let panel_pulse = tutor.as_ref().and_then(|guide| {
            self.checkpoint_pause
                .panel_pulse(guide.step, guide.complete, tutor_pulse)
        });
        let checkpoint_lines = tutor
            .as_ref()
            .and_then(|guidance| guidance.region.as_ref())
            .and_then(|region| region.lines_in(&displayed_file));
        let mut line_elements = Vec::new();
        if !is_readonly && let Some(session) = self.active_session() {
            for (line_idx, line) in session.lines.iter().enumerate() {
                let rail = checkpoint_lines
                    .is_some_and(|lines| lines.contains(&line_idx))
                    .then_some(CheckpointRail { pulse: tutor_pulse });
                line_elements.push(self.render_line(session, line_idx, line, rail, metrics, cx));
            }
        }

        let editor_palette = chrome::editor_palette(self.all_progress.app_theme());
        let code_card = div()
            .id("code-card")
            .size_full()
            .p(px(metrics.code_card_pad))
            .bg(rgb(editor_palette.background))
            .border_1()
            .border_color(rgb(editor_palette.border))
            .flex()
            .flex_col()
            .child(
                div()
                    .pb_2p5()
                    .mb_2p5()
                    .border_b_1()
                    .border_color(rgb(editor_palette.border))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .flex_shrink_0()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .min_w_0()
                            .flex_1()
                            .gap_2()
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_xs()
                                    .text_color(rgb(editor_palette.accent))
                                    .child("~/"),
                            )
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .text_xs()
                                    .text_color(rgb(editor_palette.foreground))
                                    .child(format!("{project_root}/{displayed_file}")),
                            )
                            .when(is_readonly, |row| {
                                let active = active_typing_file.clone();
                                row.child(
                                    Button::new("back-to-active-file-btn")
                                        .rounded(px(0.0))
                                        .ghost()
                                        .xsmall()
                                        .icon(IconName::ArrowLeft)
                                        .label(format!("Back to {active_typing_file}"))
                                        .tooltip("Back to editing (Esc)")
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.open_project_file(&active, window, cx);
                                        })),
                                )
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .flex_shrink_0()
                            .gap_2()
                            .when_some(tutor.as_ref().filter(|_| !is_readonly), |row, guide| {
                                row.child(
                                    Button::new("checkpoint-notes-button")
                                        .rounded(px(0.0))
                                        .ghost()
                                        .xsmall()
                                        .icon(IconName::BookOpen)
                                        .label(if guide.complete {
                                            "Done".to_string()
                                        } else {
                                            format!("{}/{}", guide.step, guide.total)
                                        })
                                        .accessibility_label("Show this checkpoint in Book Notes")
                                        .tooltip(guide.cue.clone())
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.show_notes(window, cx);
                                            this.book_full = false;
                                            window.focus(&this.focus_handle, cx);
                                            cx.notify();
                                        })),
                                )
                            })
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap_0p5()
                                    .child(
                                        Button::new("zoom-out-btn")
                                            .rounded(px(0.0))
                                            .ghost()
                                            .xsmall()
                                            .icon(IconName::Minus)
                                            .tooltip("Smaller editor text")
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.zoom_out(cx);
                                                window.focus(&this.focus_handle, cx);
                                            })),
                                    )
                                    .child(
                                        Button::new("zoom-reset-btn")
                                            .rounded(px(0.0))
                                            .ghost()
                                            .xsmall()
                                            .label(format!("{}px", self.code_font_px as u32))
                                            .tooltip("Reset editor text size")
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.zoom_reset(cx);
                                                window.focus(&this.focus_handle, cx);
                                            })),
                                    )
                                    .child(
                                        Button::new("zoom-in-btn")
                                            .rounded(px(0.0))
                                            .ghost()
                                            .xsmall()
                                            .icon(IconName::Plus)
                                            .tooltip("Larger editor text")
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.zoom_in(cx);
                                                window.focus(&this.focus_handle, cx);
                                            })),
                                    ),
                            )
                            .when(is_readonly, |row| {
                                row.child(Tag::warning().outline().small().child("Read-only"))
                            }),
                    ),
            )
            .child(if is_readonly && let Some(ed) = &self.readonly_editor {
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(
                        Editor::new(ed)
                            .text_size(px(self.scaled_code_font()))
                            .readonly(true)
                            .bordered(false)
                            .appearance(false)
                            .h_full(),
                    )
                    .into_any_element()
            } else {
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .child(
                        div()
                            .id("code-lines")
                            .on_mouse_up(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    if this.code_selection.dragging() {
                                        this.code_selection.end();
                                        cx.notify();
                                    }
                                }),
                            )
                            .on_mouse_up_out(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    if this.code_selection.dragging() {
                                        this.code_selection.end();
                                        cx.notify();
                                    }
                                }),
                            )
                            .font_family(self.code_font_family)
                            .flex_1()
                            .min_h_0()
                            .w_full()
                            .overflow_scroll()
                            .track_scroll(&self.code_scroll)
                            .flex()
                            .flex_col()
                            .pb(px((self.scaled_code_font() * 1.85) * 5.0))
                            .children(line_elements),
                    )
                    .vertical_scrollbar(&self.code_scroll)
                    .into_any_element()
            })
            .when(done && errors == 0 && !is_readonly, |card| {
                let card = card.when(!self.terminal_open, |el| {
                    el.when_some(self.recall_card(cx), |el, check| {
                        let height = f32::from(window.viewport_size().height) * 0.35;
                        el.child(
                            div()
                                .id("completion-check")
                                .max_h(px(height))
                                .flex_shrink_0()
                                .overflow_y_scroll()
                                .child(check),
                        )
                    })
                });
                card.child(
                    div()
                        .mt_3()
                        .pt_2p5()
                        .border_t_1()
                        .border_color(rgb(app_colors.line))
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .flex_shrink_0()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(app_colors.accent))
                                .child(format!("Lesson {}  ·  Code matches", lesson_number)),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_2()
                                .child(
                                    Button::new("inline-run-btn")
                                        .rounded(px(0.0))
                                        .ghost()
                                        .small()
                                        .icon(IconName::Play)
                                        .label("Run")
                                        .tooltip(shortcuts::RUN_HINT)
                                        .on_click(cx.listener(|this, _, w, cx| {
                                            this.trigger_run(w, cx);
                                        })),
                                )
                                .when_some(self.next_practice_label(), |row, label| {
                                    row.child(
                                        Button::new("inline-next-btn")
                                            .rounded(px(0.0))
                                            .ghost()
                                            .small()
                                            .label(label)
                                            .tooltip(shortcuts::NEXT_HINT)
                                            .on_click(cx.listener(move |this, _, w, cx| {
                                                this.navigate_practice(true, w, cx);
                                            })),
                                    )
                                }),
                        ),
                )
            });

        let supports_live_preview = self.active_course().runner_kind.supports_live_preview();
        let show_docked_preview =
            supports_live_preview && self.preview_docked && !self.preview_open;

        // Inset each neighbor by half the gap; the resize hit area remains
        // centered on their shared (invisible) boundary.
        let half_gutter = px(metrics.panel_gap * 0.5);
        let h_split = chrome::with_gutter_grip(h_resizable("workspace-h-split"))
            .child(
                resizable_panel()
                    .visible(self.sidebar_open)
                    .fixed()
                    .size(px(metrics.project_sidebar_w))
                    .size_range(px(160.0)..px(360.0))
                    .when(self.sidebar_open, |p| {
                        p.pr(half_gutter).child(self.render_sidebar(cx))
                    }),
            )
            .child(
                resizable_panel()
                    .size_range(px(EDITOR_MIN_WIDTH)..px(2600.0))
                    .when(self.sidebar_open, |p| p.pl(half_gutter))
                    .when(self.lore_open || show_docked_preview, |p| p.pr(half_gutter))
                    .child(code_card),
            )
            .child(
                resizable_panel()
                    .visible(self.lore_open)
                    .fixed()
                    .size(px(metrics.lore_sidebar_w))
                    .size_range(px(LORE_MIN_WIDTH)..px(metrics.lore_sidebar_w))
                    .when(self.lore_open, |p| {
                        p.pl(half_gutter)
                            .when(show_docked_preview, |p| p.pr(half_gutter))
                            .child(self.render_lore_sidebar(
                                self.current_lesson(),
                                metrics,
                                tutor.as_ref(),
                                panel_pulse,
                                window,
                                cx,
                            ))
                    }),
            )
            .child(
                resizable_panel()
                    .visible(show_docked_preview)
                    .fixed()
                    .size(px(metrics.preview_docked_w))
                    .size_range(px(PREVIEW_MIN_WIDTH)..px(PREVIEW_MAX_WIDTH))
                    .when(show_docked_preview, |p| {
                        p.pl(half_gutter).child(self.render_docked_preview())
                    }),
            );

        let main_area = div()
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(px(metrics.panel_gap))
            .child(div().flex_1().min_h_0().w_full().child(h_split))
            .when(self.terminal_open, |body| {
                let content = self.render_terminal_drawer(cx).into_any_element();
                body.child(self.render_bottom_pane(
                    f32::from(window.viewport_size().height),
                    content,
                    cx,
                ))
            });

        div()
            .id("ghost-proto-root")
            .relative()
            .track_focus(&self.focus_handle)
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if this.handle_checkpoint_pause_key(event, window, cx) {
                    return;
                }
                if shortcuts::is_preview_toggle_key(&event.keystroke)
                    && this.active_course().runner_kind.supports_live_preview()
                {
                    cx.stop_propagation();
                    if !event.is_held {
                        this.toggle_docked_preview(window, cx);
                    }
                    return;
                }
                // The terminal handles Enter itself in the bubble phase. Claim
                // only the Run chord here, before it can send a newline to stdin.
                if shortcuts::is_run_key(&event.keystroke) {
                    cx.stop_propagation();
                    if !event.is_held {
                        this.trigger_run(window, cx);
                    }
                }
            }))
            .on_key_down(cx.listener(Self::handle_key_down))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    if this.selector_open {
                        this.selector_open = false;
                        window.focus(&this.focus_handle, cx);
                        cx.notify();
                    }
                }),
            )
            .flex()
            .flex_col()
            .size_full()
            .p(px(metrics.root_pad))
            .gap(px(metrics.root_gap))
            .bg(rgb(app_colors.canvas))
            .font_family(self.code_font_family)
            .text_color(rgb(app_colors.text))
            .child(self.render_topbar(metrics, done, cx))
            .children(self.render_progress_warning("lesson-progress-warning"))
            .child(div().flex_1().min_h_0().min_w_0().child(main_area))
            .child(
                div()
                    .id("workspace-status-line")
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_x_4()
                    .gap_y_1()
                    .pt_1()
                    .flex_shrink_0()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(
                                Button::new("sidebar-dock-tab")
                                    .rounded(px(0.0))
                                    .ghost()
                                    .xsmall()
                                    .icon(IconName::FolderOpen)
                                    .child(dock_label("Files", self.sidebar_open, app_colors))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.dock.set_files(!this.sidebar_open);
                                        if preview_collapses_files {
                                            this.preview_docked = false;
                                            this.sync_preview_dock_state(cx);
                                        }
                                        this.pending_scroll_sync = true;
                                        window.focus(&this.focus_handle, cx);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("lore-dock-tab")
                                    .rounded(px(0.0))
                                    .ghost()
                                    .xsmall()
                                    .icon(IconName::BookOpen)
                                    .child(dock_label("Notes", self.lore_open, app_colors))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        if this.lore_open {
                                            this.dock.set_notes(false);
                                        } else {
                                            this.show_notes(window, cx);
                                        }
                                        this.pending_scroll_sync = true;
                                        window.focus(&this.focus_handle, cx);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("terminal-dock-tab")
                                    .rounded(px(0.0))
                                    .ghost()
                                    .xsmall()
                                    .icon(IconName::SquareTerminal)
                                    .child(dock_label("Terminal", self.terminal_open, app_colors))
                                    .tooltip(shortcuts::TERMINAL_HINT)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.terminal_open = !this.terminal_open;
                                        this.pending_scroll_sync = true;
                                        window.focus(&this.focus_handle, cx);
                                        cx.notify();
                                    })),
                            )
                            .when(supports_live_preview, |row| {
                                row.child(
                                    Button::new("preview-dock-tab")
                                        .rounded(px(0.0))
                                        .ghost()
                                        .xsmall()
                                        .icon(IconName::Play)
                                        .child(dock_label(
                                            "Preview",
                                            self.preview_docked || self.preview_open,
                                            app_colors,
                                        ))
                                        .tooltip(shortcuts::PREVIEW_HINT)
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.toggle_docked_preview(window, cx);
                                        })),
                                )
                            }),
                    )
                    .child(self.render_lesson_status(
                        total,
                        matched,
                        errors,
                        is_readonly,
                        metrics.vp_w / self.app_scale()
                            < if supports_live_preview { 800. } else { 640. },
                    )),
            )
            .when(self.preview_open, |el| {
                el.child(self.render_preview_overlay(metrics, cx))
            })
            .when_some(
                checkpoint_pause.zip(tutor.as_ref()),
                |el, (sequence, guide)| {
                    el.child(self.render_checkpoint_pause(guide, sequence, metrics, window, cx))
                },
            )
            .into_any_element()
    }
}

fn dock_label(
    label: &'static str,
    active: bool,
    app_colors: &chrome::AppPalette,
) -> impl IntoElement {
    div()
        .text_xs()
        .text_color(rgb(if active {
            app_colors.accent
        } else {
            app_colors.muted
        }))
        .child(label)
}

fn main() {
    let mut args = std::env::args().skip(1);
    let first_arg = args.next();
    #[cfg(feature = "desktop-smoke")]
    if first_arg.as_deref() == Some("--desktop-smoke") {
        desktop_smoke::run(args.next().as_deref() == Some("resume"));
        return;
    }
    if first_arg.as_deref() == Some("--download")
        && let Some(slug) = args.next()
    {
        match download_course(&slug) {
            Ok(course) => {
                println!(
                    "Ready: '{}' v{} ({} chapters, {} lessons)",
                    course.title,
                    course.version,
                    course.chapters.len(),
                    course.total_lessons()
                );
                return;
            }
            Err(err) => {
                eprintln!("error: {err}");
                std::process::exit(1);
            }
        }
    }

    application()
        .with_assets(gpui_kit_assets::Assets)
        .run(|cx: &mut App| {
            codestep::editor_kit::init_editor_kit(cx);
            shortcuts::register(cx);
            let bounds = initial_window_bounds(cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(MIN_WINDOW_SIZE),
                    titlebar: Some(TitlebarOptions {
                        title: Some("CodeStep".into()),
                        ..Default::default()
                    }),
                    app_id: Some("codestep".into()),
                    ..Default::default()
                },
                |window, cx| {
                    let view = cx.new(CodeStepApp::new);
                    let weak_view = view.downgrade();
                    cx.intercept_keystrokes(move |event, window, cx| {
                        // A free-code challenge uses the embedded Editor's
                        // handlers; route these navigation chords before it.
                        if let Some(direction) = shortcuts::lesson_navigation(&event.keystroke)
                            && weak_view
                                .update(cx, |view, cx| {
                                    if view.settings_open
                                        || view.screen != AppScreen::Workspace
                                        || !view.challenge_is_open()
                                    {
                                        return false;
                                    }
                                    view.navigate_practice(
                                        matches!(direction, shortcuts::LessonNavigation::Next),
                                        window,
                                        cx,
                                    );
                                    true
                                })
                                .unwrap_or(false)
                        {
                            cx.stop_propagation();
                            return;
                        }
                        if let Some(change) = zoom::keyboard(&event.keystroke)
                            && weak_view
                                .update(cx, |view, cx| view.change_app_zoom(change, cx))
                                .is_ok()
                        {
                            cx.stop_propagation();
                            return;
                        }
                        if weak_view
                            .update(cx, |view, cx| {
                                view.route_challenge_tool_key(&event.keystroke, window, cx)
                                    || view.route_challenge_vim(&event.keystroke, window, cx)
                            })
                            .unwrap_or(false)
                        {
                            cx.stop_propagation();
                            return;
                        }
                        if event.keystroke.key.as_str() == "tab"
                            && event.keystroke.modifiers == gpui::Modifiers::default()
                            && weak_view
                                .update(cx, |view, cx| view.route_workspace_tab(window, cx))
                                .unwrap_or(false)
                        {
                            cx.stop_propagation();
                        }
                    })
                    .detach();
                    cx.new(|cx| Root::new(view, window, cx))
                },
            )
            .unwrap();
            cx.activate(true);
        });
}

#[cfg(test)]
mod tests {
    use super::{CATALOG_REFRESH_BUSY_RETRY, CATALOG_REFRESH_INTERVAL, next_catalog_refresh_wait};
    use super::{CatalogRefresh, CodeStepApp, aggregate_sessions_stats, build_lesson_sessions};
    use std::{collections::BTreeMap, time::Duration};

    #[test]
    fn background_refresh_neither_clears_nor_replaces_operation_errors() {
        let mut visible = Some("Could not save progress");
        CatalogRefresh::Background.begins(&mut visible);
        assert_eq!(visible, Some("Could not save progress"));
        CatalogRefresh::Background.failed(&mut visible, "Offline");
        assert_eq!(visible, Some("Could not save progress"));

        let mut visible = None;
        CatalogRefresh::Background.failed(&mut visible, "Offline");
        assert_eq!(visible, None);
    }

    #[test]
    fn foreground_refresh_reports_catalog_errors_without_clobbering_new_errors() {
        let mut visible = Some("Old error");
        CatalogRefresh::Foreground.begins(&mut visible);
        assert_eq!(visible, None);
        CatalogRefresh::Foreground.failed(&mut visible, "Offline");
        assert_eq!(visible, Some("Offline"));

        CatalogRefresh::Foreground.begins(&mut visible);
        visible = Some("Download failed during refresh");
        CatalogRefresh::Foreground.failed(&mut visible, "Offline");
        assert_eq!(visible, Some("Download failed during refresh"));
    }

    #[test]
    fn recent_manual_refresh_defers_the_periodic_check() {
        let interval = CATALOG_REFRESH_INTERVAL;
        assert_eq!(
            next_catalog_refresh_wait(interval, Some(interval - Duration::from_secs(5)), false),
            Some(Duration::from_secs(5))
        );
    }

    #[test]
    fn periodic_check_starts_only_when_due_and_idle() {
        let interval = CATALOG_REFRESH_INTERVAL;
        assert_eq!(
            next_catalog_refresh_wait(interval, Some(interval), false),
            None
        );
        assert_eq!(next_catalog_refresh_wait(interval, None, false), None);
        assert_eq!(
            next_catalog_refresh_wait(interval, Some(interval), true),
            Some(CATALOG_REFRESH_BUSY_RETRY)
        );
    }

    #[test]
    fn guessing_game_diff_keeps_only_the_current_file_with_saved_progress_and_line_numbers() {
        let courses = codestep::courses::bundled_courses();
        let course = courses
            .iter()
            .find(|course| course.slug == "rust-the-book")
            .unwrap();
        let path = "src/main.rs";
        let saved = "    println!";
        let saved_files = BTreeMap::from([(path.to_string(), saved.to_string())]);
        let (mut files, active_file) =
            build_lesson_sessions(course, 1, 1, Some(&saved_files), None);
        assert_eq!(active_file, path);
        let session = files.remove(path).unwrap();
        assert!(!session.lines.iter().any(|line| line.is_removed()));
        assert!(
            !session
                .target_lines
                .iter()
                .any(|line| line.contains("Hello, world!"))
        );
        let idx = session
            .target_lines
            .iter()
            .position(|line| line.contains("Guess the number!"))
            .unwrap();
        assert!(session.lines[idx].is_editable());
        assert_eq!(session.line_buffers[idx], saved);
        assert_eq!(session.display_index_for_compiled_line(4), Some(idx));
        assert_eq!(session.compiled_line_number(idx), Some(4));
        assert!(!session.assemble_source().contains("Hello, world!"));
    }

    #[test]
    fn shorter_rust_starter_lessons_preserve_old_progress() {
        let course = codestep::courses::bundled_courses().remove(0);
        let path = "src/main.rs";
        for (chapter, lesson, greeting) in [(0, 1, "Hello, Cargo!"), (1, 0, "Guessing game ready!")]
        {
            let saved = BTreeMap::from([(
                path.to_owned(),
                "fn main() {\n    println!(\"Hello, world!\");\n}".to_owned(),
            )]);
            let (sessions, _) = build_lesson_sessions(&course, chapter, lesson, Some(&saved), None);
            let (_, _, _, errors, _, done) = aggregate_sessions_stats(&sessions);
            assert!(done);
            assert_eq!(errors, 0);
            assert!(sessions[path].assemble_source().contains(greeting));

            let (sessions, _) = build_lesson_sessions(
                &course,
                chapter,
                lesson,
                None,
                Some("fn main() {\n    printl\n"),
            );
            assert_eq!(sessions[path].serialize_progress().trim_end(), "    printl");
        }
    }

    #[test]
    fn detects_binary_targets_across_multi_file_lessons() {
        let binary = BTreeMap::from([
            ("src/main.rs".to_string(), "fn main() {}".to_string()),
            ("src/lib.rs".to_string(), "pub fn hi() {}".to_string()),
        ]);
        assert!(CodeStepApp::files_contain_main(&binary));

        let library = BTreeMap::from([("src/lib.rs".to_string(), "pub fn hi() {}".to_string())]);
        assert!(!CodeStepApp::files_contain_main(&library));
    }

    #[test]
    fn previews_only_when_nothing_is_typed() {
        assert!(CodeStepApp::preview_empty_lesson(0));
        assert!(!CodeStepApp::preview_empty_lesson(1));
    }
}
