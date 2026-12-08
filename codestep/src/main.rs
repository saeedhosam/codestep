#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

pub(crate) use codestep::{
    courses, curriculum, diff, layout, lore, sandbox, storage, syntax, typing,
};
mod challenge;
mod home;
mod preview;
mod shortcuts;
mod sidebar;
mod terminal;
mod topbar;
mod tutor;
mod workspace_chrome;

use courses::{
    CourseSummary, bundled_course, delete_installed_course, download_course, fetch_catalog,
    list_installed_courses,
};
use curriculum::*;
use diff::{FileDiffStatus, diff_file_statuses, parse_lesson_file_with_diff};
use gpui::{
    App, Context, Entity, FocusHandle, Focusable as _, FontWeight, ImageSource, KeyDownEvent,
    MouseButton, ScrollHandle, SharedString, StyleRefinement, Task, TitlebarOptions, Window,
    WindowBounds, WindowOptions, deferred, div, point, prelude::*, px, rgb, rgba,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::input::{Editor, EditorState};
use gpui_component::scroll::ScrollableElement as _;
use gpui_component::tag::Tag;
use gpui_component::text::{MarkdownExtensions, TextView};
use gpui_component::{IconName, Root, Sizable as _, h_resizable, resizable_panel, v_resizable};
use gpui_platform::application;
use layout::{
    EDITOR_MIN_WIDTH, LORE_AUTOCOLLAPSE_WIDTH, LORE_MIN_WIDTH, LayoutMetrics, MIN_WINDOW_SIZE,
    PROJECT_AUTOCOLLAPSE_WIDTH, SINGLE_SIDEBAR_WIDTH, ScreenTier, editor_gutter_metrics,
    initial_window_bounds,
};
use preview::PreviewView;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use storage::{CourseProgress, SavedProgress, load_progress_with_warning, save_progress};
use typing::TypingSession;
use workspace_chrome as chrome;

type LessonNote = (usize, u32, TokenNote);

/// Resolve the expected token directly under the caret, even before it is typed.
/// Columns are character offsets (like the editor cursor), not UTF-8 byte offsets.
fn note_at_cursor(session: &TypingSession) -> Option<LessonNote> {
    let line_idx = session.cursor_line;
    let line = session.lines.get(line_idx)?;
    if !line.is_editable() {
        return None;
    }
    let mut col = session.cursor_col;
    for span in &line.spans {
        let len = span.text.chars().count();
        if col < len {
            if span.text.chars().nth(col)?.is_whitespace() {
                return None;
            }
            return Some((line_idx, span.note_group?, span.note.clone()?));
        }
        col -= len;
    }
    None
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum AppScreen {
    Home,
    Workspace,
}

pub(crate) struct CodeStepApp {
    pub(crate) screen: AppScreen,
    pub(crate) installed_courses: Vec<CourseBundle>,
    pub(crate) remote_catalog: Vec<CourseSummary>,
    pub(crate) catalog_loading: bool,
    pub(crate) catalog_error: Option<SharedString>,
    pub(crate) downloading_slugs: HashSet<String>,
    pub(crate) active_course: Option<CourseBundle>,
    pub(crate) all_progress: SavedProgress,
    pub(crate) focus_handle: FocusHandle,
    focused_once: bool,
    pub(crate) selected_chapter: usize,
    pub(crate) selected_lesson: usize,
    pub(crate) selector_open: bool,
    pub(crate) expanded_chapter: Option<usize>,
    pub(crate) sidebar_open: bool,
    pub(crate) lore_open: bool,
    pub(crate) preview_view: Entity<PreviewView>,
    pub(crate) preview_open: bool,
    pub(crate) terminal_open: bool,
    pub(crate) terminal_running: bool,
    run_generation: u64,
    tutor_run: tutor::Run,
    run_task: Option<Task<()>>,
    run_lock: Arc<Mutex<()>>,
    run_cancel: Option<Arc<AtomicBool>>,
    catalog_task: Option<Task<()>>,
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
    hovered_note: Option<LessonNote>,
    pinned_note: Option<LessonNote>,
    cursor_note: Option<LessonNote>,
    cursor_note_scroll: ScrollHandle,
    pub(crate) collapsed_dirs: HashSet<String>,
    pub(crate) viewing_file: Option<String>,
    readonly_editor: Option<Entity<EditorState>>,
    challenge: challenge::ChallengeView,
    code_font_px: f32,
    code_font_family: &'static str,
    code_scroll: ScrollHandle,
    pub(crate) pending_scroll_sync: bool,
    pending_terminal_scroll: bool,
    last_viewport_width: f32,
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
        let mut session = TypingSession::new(specs);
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

impl CodeStepApp {
    fn new(cx: &mut Context<Self>) -> Self {
        let (all_progress, load_warning) = load_progress_with_warning();
        let installed_courses = list_installed_courses();
        let code_font_px = if all_progress.code_font_px >= 10.0 && all_progress.code_font_px <= 32.0
        {
            all_progress.code_font_px
        } else {
            14.0
        };
        let code_font_family = chrome::workspace_font(cx);
        let preview_view = cx.new(|_| PreviewView::new());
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
            installed_courses,
            remote_catalog: Vec::new(),
            catalog_loading: false,
            catalog_error: load_warning.map(SharedString::from),
            downloading_slugs: HashSet::new(),
            active_course: None,
            all_progress,
            focus_handle: cx.focus_handle(),
            focused_once: false,
            selected_chapter: 0,
            selected_lesson: 0,
            selector_open: false,
            expanded_chapter: Some(0),
            sidebar_open: true,
            lore_open: true,
            preview_view,
            preview_open: false,
            terminal_open: false,
            terminal_running: false,
            run_generation: 0,
            tutor_run: tutor::Run::Idle,
            run_task: None,
            run_lock: Arc::new(Mutex::new(())),
            run_cancel: None,
            catalog_task: None,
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
            pinned_note: None,
            cursor_note: None,
            cursor_note_scroll: ScrollHandle::new(),
            collapsed_dirs: HashSet::new(),
            viewing_file: None,
            readonly_editor: None,
            challenge: challenge::ChallengeView::default(),
            code_font_px,
            code_font_family,
            code_scroll: ScrollHandle::new(),
            pending_scroll_sync: true,
            pending_terminal_scroll: false,
            last_viewport_width: 0.0,
        };
        app.refresh_catalog(cx);
        app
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
    }

    pub(crate) fn refresh_catalog(&mut self, cx: &mut Context<Self>) {
        if self.catalog_loading {
            return;
        }
        self.catalog_loading = true;
        self.catalog_error = None;
        cx.notify();

        let task = cx.spawn(async move |this, cx| {
            let res = cx.background_spawn(async move { fetch_catalog() }).await;
            let _ = this.update(cx, |view, cx| {
                view.catalog_loading = false;
                view.catalog_task = None;
                match res {
                    Ok(catalog) => {
                        view.remote_catalog = catalog;
                        view.catalog_error = None;
                    }
                    Err(err) => {
                        view.catalog_error = Some(err.into());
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
                            view.installed_courses.sort_by(|a, b| a.title.cmp(&b.title));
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
                self.installed_courses.sort_by(|a, b| a.title.cmp(&b.title));
            }
            if self.active_course.as_ref().is_some_and(|c| c.slug == slug) {
                self.cancel_active_run();
                self.active_course = None;
                self.screen = AppScreen::Home;
            }
        }
        cx.notify();
    }

    fn compute_course_progress(
        course: &CourseBundle,
        all_progress: &SavedProgress,
    ) -> (usize, usize) {
        let total_lessons = course.total_lessons();
        let saved = all_progress.courses.get(&course.slug);
        let Some(cp) = saved else {
            return (0, total_lessons);
        };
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
        (completed, total_lessons)
    }

    pub(crate) fn course_lesson_progress(&self, course: &CourseBundle) -> (usize, usize) {
        self.course_progress_cache
            .get(&course.slug)
            .copied()
            .unwrap_or_else(|| (0, course.total_lessons()))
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

        self.cancel_active_run();
        self.all_progress.last_course = Some(course.slug.clone());
        self.active_course = Some(course);
        self.screen = AppScreen::Workspace;
        self.selected_chapter = selected_chapter;
        self.selected_lesson = selected_lesson;
        self.expanded_chapter = Some(selected_chapter);
        self.selector_open = false;
        self.preview_open = false;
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
        self.clear_lesson_notes();
        self.collapsed_dirs.clear();
        self.viewing_file = None;
        self.readonly_editor = None;
        self.code_scroll.set_offset(point(px(0.0), px(0.0)));
        self.pending_scroll_sync = true;
        self.persist_progress();
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    pub(crate) fn return_to_home(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.persist_progress();
        self.selector_open = false;
        self.preview_open = false;
        self.clear_lesson_notes();
        self.viewing_file = None;
        self.readonly_editor = None;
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

    fn clear_lesson_notes(&mut self) {
        self.hovered_note = None;
        self.pinned_note = None;
        self.cursor_note = None;
        self.cursor_note_scroll.set_offset(point(px(0.0), px(0.0)));
    }

    fn edit_with_lesson_notes(&mut self, edit: impl FnOnce(&mut TypingSession)) {
        if let Some(session) = self.active_session_mut() {
            edit(session);
        }
        self.hovered_note = None;
        self.pinned_note = None;
    }

    fn sync_cursor_note(&mut self) {
        let note = if self.viewing_file.is_none() {
            self.active_session().and_then(note_at_cursor)
        } else {
            None
        };
        if self.cursor_note != note {
            self.cursor_note = note;
            self.cursor_note_scroll.set_offset(point(px(0.0), px(0.0)));
        }
    }

    fn sync_active_compiler_errors(&mut self) {
        self.compiler_error_lines = self
            .active_session()
            .map(|s| s.compiler_error_lines.clone())
            .unwrap_or_default();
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
            self.course_progress_cache
                .insert(course.slug.clone(), (completed, course.total_lessons()));

            self.all_progress.last_course = Some(course.slug.clone());
            self.all_progress.courses.insert(
                course.slug,
                CourseProgress {
                    selected_chapter: self.selected_chapter,
                    selected_lesson: self.selected_lesson,
                    typed_by_lesson: typed_map,
                    typed_files_by_lesson: typed_files_map,
                },
            );
        }

        self.all_progress.code_font_px = self.code_font_px;
        if let Err(err) = save_progress(&self.all_progress) {
            self.catalog_error = Some(format!("Progress save failed: {err}").into());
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

        let line_h = (self.code_font_px * 1.85).max(20.0);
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
        let char_w = self.code_font_px * 0.6;
        let (_, _, gutter_w) = editor_gutter_metrics(self.code_font_px);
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
        if self.file_sessions.contains_key(path) {
            self.active_typing_file = path.to_string();
            self.viewing_file = None;
            self.readonly_editor = None;
            self.sync_active_compiler_errors();
            self.code_scroll.set_offset(point(px(0.0), px(0.0)));
            self.pending_scroll_sync = true;
            window.focus(&self.focus_handle, cx);
        } else {
            let source = self.readonly_file_source(path);
            let lang = if path.ends_with(".toml") {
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
        self.clear_lesson_notes();
        cx.notify();
    }

    fn readonly_file_source(&self, path: &str) -> String {
        let course = self.active_course();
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

        self.selected_chapter = chapter_idx;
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

        self.clear_lesson_notes();
        self.viewing_file = None;
        self.readonly_editor = None;
        self.preview_open = false;
        self.cancel_active_run();
        self.terminal_status = "IDLE".into();
        self.terminal_output = "Run the lesson to see its output.".into();
        self.pending_terminal_scroll = true;
        self.code_scroll.set_offset(point(px(0.0), px(0.0)));
        self.pending_scroll_sync = true;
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
        let typed_chars = self
            .file_sessions
            .get(&lesson.active_file)
            .map(|session| session.stats().typed_chars)
            .unwrap_or(0);
        let previewing = Self::preview_empty_lesson(typed_chars);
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
        let (_, _, errors, _, done) = self.stats();
        let learner_run = !previewing && done && errors == 0 && self.tutor_guidance(done).is_some();
        if learner_run {
            self.tutor_run = tutor::Run::Running;
        }
        let my_gen = self.run_generation;
        let cancel = Arc::new(AtomicBool::new(false));
        self.run_cancel = Some(cancel.clone());
        self.terminal_status = "RUNNING".into();
        self.selector_open = false;
        self.preview_open = false;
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
            let Some(result) = cx
                .background_spawn(async move {
                    // A restart must let the cancelled worker release the shared
                    // Cargo project before writing the next run's source files.
                    let _guard = run_lock.lock().unwrap_or_else(|err| err.into_inner());
                    if cancel.load(Ordering::Relaxed) {
                        return None;
                    }
                    Some(if let Some(terminal) = live_terminal.as_ref() {
                        sandbox::run_course_interactive(
                            &course_slug, &runner_config, &files_to_compile, &lesson_title_bg,
                            cancel, terminal,
                        )
                    } else {
                        sandbox::run_course_check_files(
                            &course_slug, runner_kind, &runner_config, &files_to_compile, is_bin,
                            &lesson_title_bg, cancel,
                        )
                    })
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
                if result.ok && done && errors == 0 && !previewing {
                    view.terminal_status = "EXIT 0".into();
                    view.terminal_output = output.into();
                    if runner_kind == RunnerKind::RustGpui
                        && course_slug_check == DEFAULT_GPUI_COURSE_SLUG
                    {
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
                        view.preview_open = true;
                    }
                } else if result.ok {
                    view.terminal_status = if previewing {
                        "PREVIEW OK".into()
                    } else {
                        "EXIT 0".into()
                    };
                    view.terminal_output = format!(
                        "{output}note: check passed — finish the remaining lesson lines to complete this lesson.\n"
                    )
                    .into();
                } else {
                    view.terminal_status = "FAILED".into();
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
        self.pinned_note = None;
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
        if self.screen != AppScreen::Workspace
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

        self.edit_with_lesson_notes(TypingSession::handle_tab);
        self.sync_active_compiler_errors();
        self.request_scroll_sync();
        self.persist_progress();
        cx.notify();
        true
    }

    fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mods = &event.keystroke.modifiers;
        if (mods.control || mods.platform) && !mods.alt {
            match event.keystroke.key.as_str() {
                "`" | "~" => {
                    self.terminal_open = !self.terminal_open;
                    self.pending_scroll_sync = true;
                    cx.notify();
                    return;
                }
                "," => {
                    if let Some((c, l)) = self.prev_lesson_target() {
                        self.select_lesson(c, l, window, cx);
                    }
                    return;
                }
                "." => {
                    if let Some((c, l, _)) = self.next_lesson_target() {
                        self.select_lesson(c, l, window, cx);
                    }
                    return;
                }
                "+" | "=" => {
                    self.zoom_in(cx);
                    return;
                }
                "-" | "_" => {
                    self.zoom_out(cx);
                    return;
                }
                "0" => {
                    self.zoom_reset(cx);
                    return;
                }
                _ => {}
            }
        }
        if mods.control && !mods.alt && !mods.platform && event.keystroke.key.as_str() == "w" {
            if self.preview_open || self.viewing_file.is_some() {
                return;
            }
            if let Some(session) = self.active_session_mut() {
                session.handle_ctrl_w();
            }
            self.sync_active_compiler_errors();
            self.pinned_note = None;
            self.request_scroll_sync();
            self.persist_progress();
            cx.notify();
            return;
        }
        if mods.control || mods.platform || mods.alt {
            return;
        }

        if event.keystroke.key.as_str() == "escape" {
            if self.preview_open {
                self.preview_open = false;
                window.focus(&self.focus_handle, cx);
                cx.notify();
            } else if self.selector_open {
                self.selector_open = false;
                window.focus(&self.focus_handle, cx);
                cx.notify();
            } else if self.pinned_note.is_some() {
                self.pinned_note = None;
                window.focus(&self.focus_handle, cx);
                cx.notify();
            } else if self.viewing_file.is_some() {
                self.viewing_file = None;
                self.readonly_editor = None;
                self.pending_scroll_sync = true;
                window.focus(&self.focus_handle, cx);
                cx.notify();
            }
            return;
        }

        if self.preview_open || self.viewing_file.is_some() {
            return;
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
                self.sync_active_compiler_errors();
                self.pinned_note = None;
                self.request_scroll_sync();
                self.persist_progress();
                cx.notify();
                return;
            }
            "delete" => {
                if let Some(session) = self.active_session_mut() {
                    session.handle_delete();
                }
                self.sync_active_compiler_errors();
                self.pinned_note = None;
                self.request_scroll_sync();
                self.persist_progress();
                cx.notify();
                return;
            }
            "enter" => {
                if let Some(session) = self.active_session_mut() {
                    session.handle_enter();
                }
                self.pinned_note = None;
                self.request_scroll_sync();
                self.persist_progress();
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
            self.sync_active_compiler_errors();
            self.request_scroll_sync();
            self.persist_progress();
            cx.notify();
        } else if event.keystroke.key.as_str() == "space" {
            self.edit_with_lesson_notes(|session| session.handle_char(' '));
            self.sync_active_compiler_errors();
            self.request_scroll_sync();
            self.persist_progress();
            cx.notify();
        }
    }

    pub(crate) fn stats(&self) -> (usize, usize, usize, usize, bool) {
        let (typed, total, _matched, errors, accuracy, done) =
            aggregate_sessions_stats(&self.file_sessions);
        (typed, total, errors, accuracy, done)
    }

    fn render_preview_overlay(
        &self,
        metrics: &LayoutMetrics,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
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
                            this.preview_open = false;
                            window.focus(&this.focus_handle, cx);
                            cx.notify();
                        }),
                    )
                    .child(
                        div()
                            .id("preview-modal-card")
                            .occlude()
                            .w(px(metrics.preview_modal_w))
                            .h(px(metrics.preview_modal_h))
                            .p(card_pad)
                            .bg(rgb(chrome::CANVAS))
                            .border_1()
                            .border_color(rgb(chrome::LINE))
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
                                    .border_color(rgb(chrome::LINE))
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
                                                    .text_color(rgb(chrome::TEXT))
                                                    .child(format!(
                                                        "HELIO-OS · {} ({})",
                                                        lesson.title, lesson.active_file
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
                                                this.preview_open = false;
                                                window.focus(&this.focus_handle, cx);
                                                cx.notify();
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

    fn render_line(
        &self,
        session: &TypingSession,
        line_idx: usize,
        line: &LineSpec,
        is_readonly_view: bool,
        metrics: &LayoutMetrics,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let is_editable = line.is_editable();
        let is_active_line = is_editable && !is_readonly_view && line_idx == session.cursor_line;
        let actual_chars: Vec<char> = if !is_editable || is_readonly_view {
            Vec::new()
        } else {
            session
                .line_buffers
                .get(line_idx)
                .map_or_else(Vec::new, |s| s.chars().collect())
        };
        let target_chars: Vec<char> = if !is_editable || is_readonly_view {
            Vec::new()
        } else {
            session
                .target_lines
                .get(line_idx)
                .map_or_else(Vec::new, |s| s.chars().collect())
        };
        let has_typing_err = !is_readonly_view && session.line_has_typing_error(line_idx);
        let has_compiler_err = !is_readonly_view
            && self.compiler_error_lines.contains(&line_idx)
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
                    if !is_editable {
                        let ch_el = div()
                            .border_b_2()
                            .border_color(rgba(0x00000000))
                            .text_color(rgb(chrome::syntax_color(span)))
                            .child(target_ch.to_string());
                        char_elements.push(ch_el);
                        continue;
                    }

                    let c = col;
                    col += 1;

                    let is_cursor = is_active_line && c == session.cursor_col;
                    let (display_ch, text_color, is_err) =
                        if let Some(&actual_ch) = actual_chars.get(c) {
                            if actual_ch == target_ch {
                                (actual_ch, chrome::syntax_color(span), false)
                            } else {
                                // Show what the learner ACTUALLY typed; render wrong spaces as `·` so they are never invisible.
                                let visible = if actual_ch == ' ' { '·' } else { actual_ch };
                                (visible, chrome::ERROR, true)
                            }
                        } else {
                            (target_ch, chrome::DIM, false)
                        };

                    let char_pin_note = group_info.as_ref().map(|(gid, note)| (*gid, note.clone()));
                    let mut ch_el = div()
                        .border_b_2()
                        .border_color(if is_err {
                            rgb(chrome::ERROR)
                        } else {
                            rgba(0x00000000)
                        })
                        .when(is_err, |el| el.bg(rgba((chrome::ERROR << 8) | 0x33)))
                        .when(char_pin_note.is_none(), |el| el.cursor_text())
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, window, cx| {
                                cx.stop_propagation();
                                this.move_cursor(line_idx, c);
                                if let Some((gid, note)) = &char_pin_note {
                                    this.pinned_note = Some((line_idx, *gid, note.clone()));
                                }
                                window.focus(&this.focus_handle, cx);
                                cx.notify();
                            }),
                        )
                        .text_color(rgb(text_color))
                        .child(display_ch.to_string());

                    if is_cursor {
                        ch_el = ch_el
                            .bg(rgba(chrome::ACCENT_SOFT))
                            .border_color(rgb(chrome::ACCENT));
                    }

                    char_elements.push(ch_el);
                }

                if active_skip_end_span == Some(cur_idx) {
                    char_elements.push(
                        div()
                            .ml_1()
                            .px_1()
                            .bg(rgba(chrome::ACCENT_SOFT))
                            .border_b_2()
                            .border_color(rgb(chrome::WARNING))
                            .text_color(rgb(chrome::WARNING))
                            .text_xs()
                            .child("⇥"),
                    );
                }
            }

            if let Some((note_group, note)) = group_info {
                let group_id: SharedString = format!("tok-{line_idx}-{note_group}").into();
                // Notes are not diagnostics. Keep their visual cues separate
                // from error and warning colors, even for imported courses.
                let accent = chrome::ACCENT;
                let is_hovered = self
                    .hovered_note
                    .as_ref()
                    .is_some_and(|(h_line, h_group, _)| {
                        *h_line == line_idx && *h_group == note_group
                    });
                let is_pinned = self
                    .pinned_note
                    .as_ref()
                    .is_some_and(|(p_line, p_group, _)| {
                        *p_line == line_idx && *p_group == note_group
                    });
                let is_cursor_note = self
                    .cursor_note
                    .as_ref()
                    .is_some_and(|(line, group, _)| *line == line_idx && *group == note_group);
                let is_active = is_hovered || is_pinned || is_cursor_note;
                // Hovering a different annotation temporarily takes priority over the pinned one.
                let show_popover = is_hovered || (self.hovered_note.is_none() && is_pinned);
                let hover_note = note.clone();
                let pin_note = note.clone();

                let token_el = div()
                    .id(group_id)
                    .relative()
                    .flex()
                    .flex_row()
                    .cursor_pointer()
                    .border_b_1()
                    .border_color(rgba(if is_active {
                        (accent << 8) | 0xa8
                    } else {
                        (chrome::MUTED << 8) | 0x86
                    }))
                    .when(is_active, |el| el.bg(rgba((accent << 8) | 0x0d)))
                    .on_hover(cx.listener(move |this, hovered: &bool, _window, cx| {
                        if *hovered {
                            this.hovered_note = Some((line_idx, note_group, hover_note.clone()));
                        } else if this
                            .hovered_note
                            .as_ref()
                            .is_some_and(|(h_line, h_group, _)| {
                                *h_line == line_idx && *h_group == note_group
                            })
                        {
                            this.hovered_note = None;
                        }
                        cx.notify();
                    }))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, window, cx| {
                            cx.stop_propagation();
                            this.pinned_note = Some((line_idx, note_group, pin_note.clone()));
                            window.focus(&this.focus_handle, cx);
                            cx.notify();
                        }),
                    )
                    .children(char_elements)
                    .when(show_popover, |el| {
                        el.child(self.render_note_popover(
                            line_idx, note_group, &note, is_pinned, metrics, cx,
                        ))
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
                    .border_color(rgb(chrome::ERROR))
                    .bg(rgba((chrome::ERROR << 8) | 0x33))
                    .text_color(rgb(chrome::ERROR))
                    .cursor_text()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, window, cx| {
                            cx.stop_propagation();
                            this.move_cursor(line_idx, c);
                            window.focus(&this.focus_handle, cx);
                            cx.notify();
                        }),
                    )
                    .child(visible.to_string());
                if is_cursor {
                    el = el
                        .bg(rgba(chrome::ACCENT_SOFT))
                        .border_color(rgb(chrome::ACCENT));
                }
                span_elements.push(el.into_any_element());
            }
        }

        // Render end-of-line caret when cursor sits at the end of the line.
        if is_active_line && session.cursor_col >= target_chars.len().max(actual_chars.len()) {
            span_elements.push(
                div()
                    .px_1()
                    .bg(rgba(chrome::ACCENT_SOFT))
                    .border_b_2()
                    .border_color(rgb(chrome::ACCENT))
                    .text_color(rgb(chrome::ACCENT))
                    .text_xs()
                    .child("↵")
                    .into_any_element(),
            );
        }

        let line_num_label = format!("{:02}", line_idx + 1);
        let line_num_color = if line_has_error {
            chrome::ERROR
        } else if is_active_line {
            chrome::ACCENT
        } else {
            chrome::MUTED
        };

        let line_height = (self.code_font_px * 1.85).max(20.0);
        let line_num_px = (self.code_font_px - 2.0).max(10.0);
        let (err_col_w, line_num_w, _) = editor_gutter_metrics(self.code_font_px);
        let line_id: SharedString = format!("code-line-{line_idx}").into();

        div()
            .id(line_id)
            .flex()
            .flex_row()
            .items_start()
            .min_h(px(line_height))
            .px_1p5()
            .border_l_2()
            .border_color(if line_has_error {
                rgb(chrome::ERROR)
            } else if is_active_line {
                rgb(chrome::ACCENT)
            } else {
                rgba(0x00000000)
            })
            .when(line_has_error, |el| {
                el.bg(rgba((chrome::ERROR << 8) | 0x14))
            })
            .when(is_active_line && !line_has_error, |el| {
                el.bg(rgba(chrome::ACTIVE_LINE))
            })
            .when(is_editable, |el| {
                el.cursor_pointer().on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, window, cx| {
                        let end_col = this
                            .active_session()
                            .and_then(|s| s.line_buffers.get(line_idx))
                            .map_or(0, |s| s.chars().count());
                        this.move_cursor(line_idx, end_col);
                        window.focus(&this.focus_handle, cx);
                        cx.notify();
                    }),
                )
            })
            .gap_2()
            .child(
                div()
                    .w(px(err_col_w))
                    .flex_shrink_0()
                    .pt_0p5()
                    .text_size(px(line_num_px))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(chrome::ERROR))
                    .child(if line_has_error { "✕" } else { "" }),
            )
            .child(
                div()
                    .w(px(line_num_w))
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
                    .text_size(px(self.code_font_px))
                    .children(span_elements),
            )
    }

    fn render_lesson_status(
        &self,
        total: usize,
        matched: usize,
        errors: usize,
        is_readonly: bool,
    ) -> impl IntoElement {
        let pct = matched
            .saturating_mul(100)
            .checked_div(total)
            .unwrap_or(0)
            .min(100);
        let line_pos = (!is_readonly)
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
            .text_color(rgb(chrome::MUTED))
            .when(total > 0, |row| {
                row.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(div().w(px(64.0)).h(px(4.0)).bg(rgb(chrome::LINE)).child(
                            div().h_full().w(px(64.0 * pct as f32 / 100.0)).bg(rgb(
                                if pct == 100 {
                                    chrome::SUCCESS
                                } else {
                                    chrome::ACCENT
                                },
                            )),
                        ))
                        .child(format!("{pct}% matched")),
                )
            })
            .when(errors > 0, |row| {
                row.child(div().text_color(rgb(chrome::ERROR)).child(format!(
                    "{errors} typing {}",
                    if errors == 1 { "error" } else { "errors" }
                )))
            })
            .when(build_errors, |row| {
                row.child(div().text_color(rgb(chrome::ERROR)).child("Build errors"))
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
            &lesson.id,
            self.file_sessions.get(&lesson.active_file)?,
            code_complete,
            self.tutor_run,
        )
    }

    fn render_tutor(&self, guidance: &tutor::Guidance) -> impl IntoElement {
        div()
            .id("lesson-tutor")
            .flex()
            .justify_end()
            .mb_2()
            .flex_shrink_0()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .py_1()
                    .min_w_0()
                    .max_w(px(364.0))
                    .bg(rgb(chrome::NOTE))
                    .border_1()
                    .border_color(rgb(chrome::LINE))
                    .child(
                        div()
                            .flex_none()
                            .text_xs()
                            .font_family(self.code_font_family)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(chrome::ACCENT))
                            .child(">_"),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .text_xs()
                            .whitespace_normal()
                            .text_color(rgb(chrome::TEXT))
                            .child(guidance.cue),
                    )
                    .child(
                        div()
                            .flex_none()
                            .text_xs()
                            .text_color(rgb(chrome::MUTED))
                            .child(if guidance.complete {
                                "done".to_string()
                            } else {
                                format!("{}/{}", guidance.step, guidance.total)
                            }),
                    ),
            )
    }

    fn render_cursor_note_panel(&self, metrics: &LayoutMetrics) -> impl IntoElement {
        let note = self.cursor_note.as_ref().map(|(_, _, note)| note);
        let accent = chrome::ACCENT;
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .min_w_0()
            .mt_2()
            .px_2p5()
            .py_1p5()
            .h(px(
                if self.terminal_open || matches!(metrics.tier, ScreenTier::Compact) {
                    66.0
                } else {
                    86.0
                },
            ))
            .bg(rgb(chrome::NOTE))
            .border_l_1()
            .border_color(rgba(
                (accent << 8) | if note.is_some() { 0x80 } else { 0x44 },
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .pb_0p5()
                    .min_w_0()
                    .flex_shrink_0()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(accent))
                    .child(div().flex_shrink_0().child("// lesson note"))
                    .when_some(note.and_then(|note| note.title.as_ref()), |row, title| {
                        row.child(
                            div().min_w_0().max_h(px(18.0)).overflow_hidden().child(
                                self.note_markdown("typing-note-title", title, accent)
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(chrome::TEXT)),
                            ),
                        )
                    }),
            )
            .child(
                div()
                    .id("typing-note-body")
                    .flex_1()
                    .min_h_0()
                    .overflow_scroll()
                    .track_scroll(&self.cursor_note_scroll)
                    .text_xs()
                    .text_color(rgb(chrome::MUTED))
                    .whitespace_normal()
                    .when_some(note, |body, note| {
                        body.child(
                            self.note_markdown("cursor-note-markdown", &note.body, accent)
                                .text_xs()
                                .text_color(rgb(chrome::MUTED)),
                        )
                    }),
            )
    }

    #[allow(clippy::too_many_arguments)]
    fn render_note_popover(
        &self,
        line_idx: usize,
        note_group: u32,
        note: &TokenNote,
        is_pinned: bool,
        metrics: &LayoutMetrics,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let accent = chrome::ACCENT;
        let open_below = line_idx < 3;
        let priority = if is_pinned { 5 } else { 3 };
        let card_id: SharedString = format!("note-{line_idx}-{note_group}-{priority}").into();
        let close_id: SharedString = format!("note-close-{line_idx}-{note_group}").into();
        let has_header = note.title.is_some() || is_pinned;

        let body_col = div().flex_1().min_w_0().child(
            self.note_markdown("popover-note-markdown", &note.body, accent)
                .text_xs()
                .text_color(rgb(chrome::MUTED)),
        );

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
            .bg(rgb(chrome::NOTE))
            .border_1()
            .border_color(rgba((accent << 8) | 0x55))
            .shadow_lg()
            .flex()
            .flex_col()
            .gap_1p5();

        let card = if has_header {
            card.child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_1p5()
                            .min_w_0()
                            .flex_1()
                            .when_some(note.title.as_ref(), |row, title| {
                                row.child(
                                    div().min_w_0().child(
                                        self.note_markdown("popover-note-title", title, accent)
                                            .text_sm()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(chrome::TEXT)),
                                    ),
                                )
                            }),
                    )
                    .when(is_pinned, |row| {
                        row.child(
                            Button::new(close_id)
                                .rounded(px(0.0))
                                .ghost()
                                .xsmall()
                                .label("×")
                                .tooltip("Close note (Esc)")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.pinned_note = None;
                                    window.focus(&this.focus_handle, cx);
                                    cx.notify();
                                })),
                        )
                    }),
            )
            .child(body_col)
        } else {
            card.child(body_col)
        };

        div()
            .absolute()
            .left_0()
            .when(open_below, |el| el.top_full().mt_1p5())
            .when(!open_below, |el| el.bottom_full().mb_1p5())
            .child(deferred(card).with_priority(priority))
    }
}

impl Render for CodeStepApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let metrics = LayoutMetrics::from_viewport(window.viewport_size());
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

        if self.screen == AppScreen::Home || self.active_course.is_none() {
            return self.render_home(&metrics, cx).into_any_element();
        }
        if self.challenge_is_open() {
            return self.render_challenge(cx).into_any_element();
        }

        // Smart auto-collapse when opening or resizing across narrow breakpoints,
        // without overriding manual user toggles within the same width band.
        let prev_w = self.last_viewport_width;
        let cur_w = metrics.vp_w;
        if (prev_w == 0.0 || prev_w >= LORE_AUTOCOLLAPSE_WIDTH) && cur_w < LORE_AUTOCOLLAPSE_WIDTH {
            self.lore_open = false;
        }
        if (prev_w == 0.0 || prev_w >= PROJECT_AUTOCOLLAPSE_WIDTH)
            && cur_w < PROJECT_AUTOCOLLAPSE_WIDTH
        {
            self.sidebar_open = false;
        }
        self.last_viewport_width = cur_w;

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

        let project_root = self.active_course().project_root_name().to_string();
        let lesson_number = self.current_lesson().number.clone();
        let active_typing_file = self.active_typing_file.clone();
        let (_, total, matched, errors, _, done) = aggregate_sessions_stats(&self.file_sessions);
        let is_readonly = self.viewing_file.is_some();
        let displayed_file = self
            .viewing_file
            .clone()
            .unwrap_or_else(|| active_typing_file.clone());
        self.sync_cursor_note();
        let mut line_elements = Vec::new();
        let mut has_notes = false;
        if !is_readonly && let Some(session) = self.active_session() {
            for (line_idx, line) in session.lines.iter().enumerate() {
                has_notes |= line
                    .spans
                    .iter()
                    .any(|span| span.note.is_some() && span.note_group.is_some());
                line_elements.push(self.render_line(session, line_idx, line, false, &metrics, cx));
            }
        }

        let tutor = self.tutor_guidance(done);
        let narrow_exclusive = cur_w < SINGLE_SIDEBAR_WIDTH;

        let code_card = div()
            .id("code-card")
            .size_full()
            .p(px(metrics.code_card_pad))
            .bg(rgb(chrome::EDITOR))
            .border_1()
            .border_color(rgb(chrome::LINE))
            .flex()
            .flex_col()
            .child(
                div()
                    .pb_2p5()
                    .mb_2p5()
                    .border_b_1()
                    .border_color(rgb(chrome::LINE))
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
                                    .text_color(rgb(chrome::ACCENT))
                                    .child("~/"),
                            )
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .text_xs()
                                    .text_color(rgb(chrome::TEXT))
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
                                            .tooltip("Zoom out (Ctrl+-)")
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
                                            .tooltip("Reset zoom (Ctrl+0)")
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
                                            .tooltip("Zoom in (Ctrl+=)")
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
            .when_some(tutor.as_ref().filter(|_| !is_readonly), |card, guidance| {
                card.child(self.render_tutor(guidance))
            })
            .when(self.can_open_challenge(), |card| {
                card.child(
                    div().pb_2().child(
                        Button::new("try-guessing-game-challenge")
                            .rounded(px(0.0))
                            .small()
                            .label("Try the guessing-game challenge")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_challenge(window, cx);
                            })),
                    ),
                )
            })
            .child(if is_readonly && let Some(ed) = &self.readonly_editor {
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .text_size(px(self.code_font_px))
                    .child(
                        Editor::new(ed)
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
                            .font_family(self.code_font_family)
                            .flex_1()
                            .min_h_0()
                            .w_full()
                            .overflow_scroll()
                            .track_scroll(&self.code_scroll)
                            .flex()
                            .flex_col()
                            .pb(px((self.code_font_px * 1.85) * 5.0))
                            .children(line_elements),
                    )
                    .vertical_scrollbar(&self.code_scroll)
                    .into_any_element()
            })
            .when(has_notes, |card| {
                card.child(self.render_cursor_note_panel(&metrics))
            })
            .when(done && errors == 0 && !is_readonly, |card| {
                card.child(
                    div()
                        .mt_3()
                        .pt_2p5()
                        .border_t_1()
                        .border_color(rgb(chrome::LINE))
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
                                .text_color(rgb(chrome::ACCENT))
                                .child(format!(
                                    "Lesson {} complete · 100% accuracy",
                                    lesson_number
                                )),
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
                                .when_some(self.next_lesson_target(), |row, (nc, nl, label)| {
                                    row.child(
                                        Button::new("inline-next-btn")
                                            .rounded(px(0.0))
                                            .ghost()
                                            .small()
                                            .label(label)
                                            .tooltip(shortcuts::NEXT_HINT)
                                            .on_click(cx.listener(move |this, _, w, cx| {
                                                this.select_lesson(nc, nl, w, cx);
                                            })),
                                    )
                                }),
                        ),
                )
            });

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
                    .when(self.lore_open, |p| p.pr(half_gutter))
                    .child(code_card),
            )
            .child(
                resizable_panel()
                    .visible(self.lore_open)
                    .fixed()
                    .size(px(metrics.lore_sidebar_w))
                    .size_range(px(LORE_MIN_WIDTH)..px(metrics.lore_sidebar_w))
                    .when(self.lore_open, |p| {
                        p.pl(half_gutter).child(self.render_lore_sidebar(
                            self.current_lesson(),
                            &metrics,
                            tutor.as_ref(),
                        ))
                    }),
            );

        // Clamp a drawer that was opened or enlarged before the window was resized.
        let viewport_h = f32::from(window.viewport_size().height);
        let terminal_max_h = if viewport_h < 660.0 {
            (viewport_h * 0.28).max(120.0)
        } else {
            460.0
        };
        let main_area = chrome::with_gutter_grip(v_resizable("workspace-v-split"))
            .child(
                resizable_panel()
                    .size_range(px(180.0)..px(2000.0))
                    .when(self.terminal_open, |p| p.pb(half_gutter))
                    .child(h_split),
            )
            .child(
                resizable_panel()
                    .visible(self.terminal_open)
                    .fixed()
                    .size(px(metrics.terminal_h.min(terminal_max_h)))
                    .size_range(px(120.0)..px(terminal_max_h))
                    .when(self.terminal_open, |p| {
                        p.pt(half_gutter).child(self.render_terminal_drawer(cx))
                    }),
            );

        div()
            .id("ghost-proto-root")
            .relative()
            .track_focus(&self.focus_handle)
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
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
                cx.listener(|this, _, _, cx| {
                    let mut changed = false;
                    if this.pinned_note.take().is_some() {
                        changed = true;
                    }
                    if this.selector_open {
                        this.selector_open = false;
                        changed = true;
                    }
                    if changed {
                        cx.notify();
                    }
                }),
            )
            .flex()
            .flex_col()
            .size_full()
            .p(px(metrics.root_pad))
            .gap(px(metrics.root_gap))
            .bg(rgb(chrome::CANVAS))
            .font_family(self.code_font_family)
            .text_color(rgb(chrome::TEXT))
            .child(self.render_topbar(&metrics, done, cx))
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
                                    .child(dock_label("Files", self.sidebar_open))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.sidebar_open = !this.sidebar_open;
                                        if this.sidebar_open && narrow_exclusive {
                                            this.lore_open = false;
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
                                    .child(dock_label("Book", self.lore_open))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.lore_open = !this.lore_open;
                                        if this.lore_open && narrow_exclusive {
                                            this.sidebar_open = false;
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
                                    .child(dock_label("Terminal", self.terminal_open))
                                    .tooltip(shortcuts::TERMINAL_HINT)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.terminal_open = !this.terminal_open;
                                        this.pending_scroll_sync = true;
                                        window.focus(&this.focus_handle, cx);
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(self.render_lesson_status(total, matched, errors, is_readonly)),
            )
            .when(self.preview_open, |el| {
                el.child(self.render_preview_overlay(&metrics, cx))
            })
            .into_any_element()
    }
}

fn dock_label(label: &'static str, active: bool) -> impl IntoElement {
    div()
        .text_xs()
        .text_color(rgb(if active {
            chrome::ACCENT
        } else {
            chrome::MUTED
        }))
        .child(label)
}

fn main() {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() == Some("--download")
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
            chrome::apply_learner_theme(cx);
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
    use super::{CodeStepApp, aggregate_sessions_stats, build_lesson_sessions, note_at_cursor};
    use codestep::syntax::parse_lesson_source;
    use codestep::typing::TypingSession;
    use std::collections::BTreeMap;

    #[test]
    fn note_follows_the_caret_before_typing_and_clears_between_tokens() {
        let lines = parse_lesson_source(
            "/*@note[First]: A binding*/let/*@endnote*/ /*@note[Second]: The name*/score/*@endnote*/ = 1;",
        );
        let mut session = TypingSession::new(lines);
        let first = note_at_cursor(&session).unwrap();
        assert_eq!(first.2.title.as_deref(), Some("First"));
        for ch in "let".chars() {
            session.handle_char(ch);
        }
        assert!(note_at_cursor(&session).is_none());
        session.handle_char(' ');
        let second = note_at_cursor(&session).unwrap();
        assert_eq!(second.2.title.as_deref(), Some("Second"));
        assert_ne!(first.1, second.1);

        session.move_left();
        assert!(note_at_cursor(&session).is_none());
        session.move_right();
        assert_eq!(note_at_cursor(&session).unwrap(), second);
        for ch in "score = 1;".chars() {
            session.handle_char(ch);
        }
        assert!(note_at_cursor(&session).is_none());
        session.move_home();
        assert_eq!(note_at_cursor(&session).unwrap(), first);
    }

    #[test]
    fn caret_notes_use_character_columns_even_after_a_wrong_key() {
        let lines =
            parse_lesson_source(r#"let café = /*@note[Value]: A string*/"tea"/*@endnote*/;"#);
        let mut session = TypingSession::new(lines);
        for ch in "let café = ".chars() {
            session.handle_char(ch);
        }
        let note = note_at_cursor(&session).unwrap();
        assert_eq!(note.2.title.as_deref(), Some("Value"));
        session.handle_char('x');
        assert_eq!(note_at_cursor(&session).unwrap(), note);
    }

    #[test]
    fn tab_updates_the_note_to_the_token_it_lands_on() {
        let lines = parse_lesson_source(
            "/*@note[Skip]: Tab fills this in*//*@skip*/let /*@endskip*//*@endnote*//*@note[Next]: Name*/score/*@endnote*/",
        );
        let mut session = TypingSession::new(lines);
        assert_eq!(
            note_at_cursor(&session).unwrap().2.title.as_deref(),
            Some("Skip")
        );
        session.handle_tab();
        assert_eq!(session.line_buffers[0], "let ");
        assert_eq!(
            note_at_cursor(&session).unwrap().2.title.as_deref(),
            Some("Next")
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
