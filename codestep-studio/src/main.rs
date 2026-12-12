#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod file_tree;
mod local_store;
mod pr_helper;
mod preview_pane;
mod publish_cli;
mod supabase_admin;
mod tree;

use codestep::curriculum::{ChapterData, LessonData, RunnerKind, parse_hex_color};
use codestep::diff::DiffLine;
use codestep::editor_kit::{
    init_editor_kit, new_code_editor, new_multiline_input, new_single_line_input,
};
use codestep::layout::{LayoutMetrics, SINGLE_SIDEBAR_WIDTH, initial_window_bounds};
use codestep::sandbox::run_course_check_files;
use codestep::syntax::{
    AnchoredNote, SKIP_CLOSE, SKIP_OPEN, TokenNote, adjust_anchored_notes_for_edit,
    embed_notes_into_source, extract_notes_for_editor, palette, strip_source_annotations,
};
use codestep::typing::TypingSession;
use file_tree::{
    ResolvedFileTree, add_lesson_file, build_resolved_file_tree, delete_lesson_file,
    move_lesson_file_to_folder, rename_lesson_file, set_lesson_target_file,
    sync_lesson_legacy_fields,
};
use gpui::{
    App, Context, Entity, FocusHandle, FontWeight, HighlightStyle, Hsla, KeyDownEvent, MouseButton,
    Render, ScrollHandle, SharedString, Subscription, Task, TitlebarOptions, UnderlineStyle,
    Window, WindowBounds, WindowOptions, deferred, div, prelude::*, px, rgb, rgba,
};
use gpui_component::alert::Alert;
use gpui_component::button::{Button, ButtonGroup, ButtonVariants as _};
use gpui_component::clipboard::Clipboard;
use gpui_component::input::{
    Editor, EditorState, GutterDecoration, GutterDecorationCollection, HoverProvider, Input,
    InputEditsEvent, InputEvent, InputState, RangeDecoration, RangeDecorationCollection,
    RangeDecorationStyle, Rope, RopeExt as _, TextDecoration, TextDecorationCollection, Textarea,
    TextareaState,
};
use gpui_component::notification::Notification;
use gpui_component::scroll::ScrollableElement as _;
use gpui_component::switch::Switch;
use gpui_component::tag::Tag;
use gpui_component::{
    Icon, IconName, Root, Sizable as _, WindowExt as _, h_resizable, resizable_panel,
};
use gpui_platform::application;
use local_store::{
    courses_dir_for, delete_local_course, export_course_json, import_public_catalog_courses,
    load_local_courses, resolve_workspace_root, save_local_course, save_workspace_path,
    validate_course, validate_course_all,
};
use pr_helper::{create_course_pr, detect_gh_cli, is_git_repo, manual_pr_instructions};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use supabase_admin::{
    AdminAuth, AdminCourse, delete_course, fetch_all_courses, save_course, sign_in_admin,
    sign_out_admin, try_restore_admin_auth,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum StudioMode {
    Admin,
    Contributor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LessonTab {
    Edit,
    Diff,
    Preview,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ToastKind {
    Success,
    Warning,
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Selection {
    CourseSettings(usize),
    Chapter {
        course_idx: usize,
        chapter_idx: usize,
    },
    Lesson {
        course_idx: usize,
        chapter_idx: usize,
        lesson_idx: usize,
    },
}

impl Selection {
    fn course_idx(self) -> usize {
        match self {
            Self::CourseSettings(c)
            | Self::Chapter { course_idx: c, .. }
            | Self::Lesson { course_idx: c, .. } => c,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NoteEditorDraft {
    range: std::ops::Range<usize>,
    target_preview: String,
    is_existing: bool,
}

fn note_rgba(accent: u32, alpha: u32) -> u32 {
    ((accent & 0x00ff_ffff) << 8) | (alpha & 0xff)
}

struct StudioNoteHoverProvider {
    notes: Rc<RefCell<Vec<AnchoredNote>>>,
}

impl HoverProvider for StudioNoteHoverProvider {
    fn hover(
        &self,
        text: &Rope,
        offset: usize,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Task<anyhow::Result<Option<lsp_types::Hover>>> {
        let matched = self
            .notes
            .borrow()
            .iter()
            .find(|n| n.range.start <= offset && offset < n.range.end)
            .cloned();
        let Some(item) = matched else {
            return Task::ready(Ok(None));
        };
        let title = item
            .note
            .title
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let markdown = match title {
            Some(t) => format!("**{t}**\n\n{}", item.note.body),
            None => item.note.body.clone(),
        };
        let start = text.offset_to_position(item.range.start);
        let end = text.offset_to_position(item.range.end);
        Task::ready(Ok(Some(lsp_types::Hover {
            contents: lsp_types::HoverContents::Markup(lsp_types::MarkupContent {
                kind: lsp_types::MarkupKind::Markdown,
                value: markdown,
            }),
            range: Some(lsp_types::Range { start, end }),
        })))
    }
}

const NOTE_ACCENT_PRESETS: [(&str, u32); 6] = [
    ("Cyan", palette::ACCENT_CYAN),
    ("Purple", palette::ACCENT_PURPLE),
    ("Amber", palette::ACCENT_AMBER),
    ("Emerald", palette::ACCENT_EMERALD),
    ("Pink", palette::ACCENT_PINK),
    ("Sky", palette::ACCENT_SKY),
];

type LessonCacheKey = (Option<Selection>, Option<String>, u64);

pub(crate) struct StudioApp {
    focus_handle: FocusHandle,
    pub(crate) preview_focus_handle: FocusHandle,
    admin_auth: Option<AdminAuth>,
    auth_generation: u64,
    load_generation: u64,
    pub(crate) workspace_root: PathBuf,
    pr_creating: bool,
    pub(crate) courses: Vec<AdminCourse>,
    pub(crate) expanded_courses: HashSet<usize>,
    pub(crate) selection: Option<Selection>,
    pub(crate) dirty_courses: HashSet<String>,
    loading: bool,
    saving: bool,
    pub(crate) edit_revision: u64,
    status_banner: Option<(bool, SharedString)>,
    pub(crate) pending_toast: Option<(ToastKind, SharedString)>,
    pending_pr_dialog: Option<(AdminCourse, bool, bool)>,
    pending_close_dialog: bool,
    pending_clear_auth_password: bool,
    pub(crate) preview_hovered_note: Option<(usize, u32, TokenNote)>,
    pub(crate) preview_pinned_note: Option<(usize, u32, TokenNote)>,
    pub(crate) preview_sessions: BTreeMap<String, TypingSession>,
    pub(crate) preview_active_file: Option<String>,
    pub(crate) preview_session_key: Option<(Option<Selection>, u64)>,
    pub(crate) preview_lore_open: bool,
    pub(crate) preview_scroll_handle: ScrollHandle,
    pub(crate) pending_preview_scroll_sync: bool,
    pub(crate) pending_focus_preview: bool,
    pub(crate) compile_running: bool,
    pub(crate) compile_output: Option<(bool, SharedString)>,
    pub(crate) compile_error_map: BTreeMap<String, Vec<usize>>,
    compile_cancel: Option<Arc<AtomicBool>>,
    compile_generation: u64,
    compile_task: Option<Task<()>>,
    pending_input_load: bool,
    pending_editor_jump_line: Option<usize>,

    // IDE 3-pane & lesson mode state
    pub(crate) lesson_tab: LessonTab,
    pub(crate) active_edit_file: Option<String>,
    pub(crate) diff_selected_file: Option<String>,
    pub(crate) metadata_expanded: bool,
    pub(crate) left_files_open: bool,
    pub(crate) right_tree_open: bool,
    last_vp_width: f32,
    pub(crate) collapsed_file_dirs: HashSet<String>,
    pub(crate) diff_side_by_side_edit: bool,
    file_tree_cache: RefCell<Option<(LessonCacheKey, ResolvedFileTree)>>,
    pub(crate) diff_cache: RefCell<Option<(LessonCacheKey, Vec<DiffLine>)>>,

    // File add/rename dialog state
    file_dialog_input: Entity<InputState>,
    file_dialog_error: Option<SharedString>,

    // Admin sign-in dialog state
    auth_email: Entity<InputState>,
    auth_password: Entity<InputState>,
    auth_remember: bool,
    auth_signing_in: bool,
    auth_error: Option<SharedString>,

    // Workspace picker dialog state
    ws_path_input: Entity<InputState>,
    ws_error: Option<SharedString>,

    // Course Settings inputs (all gpui-component native widgets)
    c_slug: Entity<InputState>,
    c_title: Entity<InputState>,
    c_tagline: Entity<InputState>,
    c_description: Entity<TextareaState>,
    c_language: Entity<InputState>,
    c_difficulty: Entity<InputState>,
    c_accent: Entity<InputState>,
    c_project_name: Entity<InputState>,
    c_bin_name: Entity<InputState>,
    c_cargo_toml: Entity<EditorState>,

    // Chapter inputs
    ch_number: Entity<InputState>,
    ch_title: Entity<InputState>,

    // Lesson inputs
    l_slug: Entity<InputState>,
    l_number: Entity<InputState>,
    l_title: Entity<InputState>,
    l_subtitle: Entity<InputState>,
    l_lore: Entity<TextareaState>,
    lore_preview_mode: bool,
    pub(crate) l_source: Entity<EditorState>,

    // Inline custom comment (/*@note...*/) editor state
    active_file_notes: Rc<RefCell<Vec<AnchoredNote>>>,
    note_range_decorations: RangeDecorationCollection,
    note_text_decorations: TextDecorationCollection,
    note_gutter_decorations: GutterDecorationCollection,
    suppress_note_edit_tracking: bool,
    note_editor: Option<NoteEditorDraft>,
    note_title_input: Entity<InputState>,
    note_body_input: Entity<TextareaState>,
    note_accent: Option<u32>,
    note_editor_error: Option<SharedString>,
    notes_strip_open: bool,
    more_menu_open: bool,

    syncing_inputs: bool,
    _subs: Vec<Subscription>,
}

fn labeled_input(label: &'static str, state: &Entity<InputState>) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .w_full()
        .min_w_0()
        .flex_shrink_0()
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(palette::TEXT_MUTED))
                .child(label),
        )
        .child(Input::new(state))
}

fn labeled_textarea(label: &'static str, state: &Entity<TextareaState>) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .w_full()
        .min_w_0()
        .flex_shrink_0()
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(palette::TEXT_MUTED))
                .child(label),
        )
        .child(Textarea::new(state))
}

fn is_valid_hex_color(raw: &str) -> bool {
    parse_hex_color(raw, 0x0000_0000) == parse_hex_color(raw, 0x00ff_ffff)
}

fn next_unique_lesson_id(chapters: &[ChapterData], ch_idx: usize) -> (usize, String) {
    let mut next_num = chapters.get(ch_idx).map_or(1, |ch| ch.lessons.len() + 1);
    let mut lesson_id = format!("c{}l{:02}", ch_idx + 1, next_num);
    while chapters
        .iter()
        .flat_map(|ch| ch.lessons.iter())
        .any(|l| l.id == lesson_id)
    {
        next_num += 1;
        lesson_id = format!("c{}l{:02}", ch_idx + 1, next_num);
    }
    (next_num, lesson_id)
}

fn find_predecessor_lesson(
    chapters: &[ChapterData],
    ch_idx: usize,
    l_idx: usize,
) -> Option<(&ChapterData, &LessonData)> {
    if l_idx > 0 {
        let ch = chapters.get(ch_idx)?;
        let prev = ch.lessons.get(l_idx - 1)?;
        return Some((ch, prev));
    }
    for prev_ch in chapters.get(..ch_idx)?.iter().rev() {
        if let Some(prev) = prev_ch.lessons.last() {
            return Some((prev_ch, prev));
        }
    }
    None
}

pub(crate) fn lesson_predecessor_label(
    chapters: &[ChapterData],
    ch_idx: usize,
    l_idx: usize,
) -> Option<String> {
    find_predecessor_lesson(chapters, ch_idx, l_idx)
        .map(|(ch, l)| format!("C{} · L{}", ch.number, l.number))
}

fn inheritance_parent_snapshot(chapters: &[ChapterData]) -> BTreeMap<String, Option<String>> {
    let mut out = BTreeMap::new();
    for (ch_idx, ch) in chapters.iter().enumerate() {
        for (l_idx, lesson) in ch.lessons.iter().enumerate() {
            let parent = if lesson.blank_slate {
                None
            } else {
                find_predecessor_lesson(chapters, ch_idx, l_idx).map(|(_, p)| p.id.clone())
            };
            out.insert(lesson.id.clone(), parent);
        }
    }
    out
}

fn create_inherited_lesson(chapters: &[ChapterData], ch_idx: usize) -> LessonData {
    let (next_num, lesson_id) = next_unique_lesson_id(chapters, ch_idx);
    let new_l_idx = chapters.get(ch_idx).map_or(0, |ch| ch.lessons.len());
    let (files, active_file) =
        if let Some((_, prev)) = find_predecessor_lesson(chapters, ch_idx, new_l_idx) {
            let resolved = prev.resolved_files();
            let active = if resolved.contains_key(&prev.active_file) {
                prev.active_file.clone()
            } else if resolved.contains_key("src/main.rs") {
                "src/main.rs".to_string()
            } else {
                resolved
                    .keys()
                    .next()
                    .cloned()
                    .unwrap_or_else(|| "src/main.rs".to_string())
            };
            (resolved, active)
        } else {
            let starter = "fn main() {\n    println!(\"step\");\n}".to_string();
            (
                BTreeMap::from([("src/main.rs".to_string(), starter)]),
                "src/main.rs".to_string(),
            )
        };

    let mut lesson = LessonData {
        id: lesson_id,
        number: format!("{next_num:02}"),
        title: format!("Lesson {next_num}"),
        subtitle: "Short lesson subtitle".to_string(),
        active_file,
        project_files: Vec::new(),
        lore: "[Intro]\n\nDescribe what the learner will build.".to_string(),
        source: String::new(),
        files,
        blank_slate: false,
    };
    sync_lesson_legacy_fields(&mut lesson);
    lesson
}

fn apply_blank_slate_transition(lesson: &mut LessonData, enable: bool, reset_to_empty: bool) {
    if enable {
        lesson.blank_slate = true;
        if reset_to_empty {
            let starter = "fn main() {\n    println!(\"step\");\n}".to_string();
            lesson.files = BTreeMap::from([("src/main.rs".to_string(), starter)]);
            lesson.active_file = "src/main.rs".to_string();
        } else {
            lesson.files = lesson.resolved_files();
        }
        sync_lesson_legacy_fields(lesson);
    } else {
        lesson.blank_slate = false;
    }
}

/// Writes `new_source` into `lesson.files[edit_file]` ONLY if `edit_file` currently exists
/// in `lesson.resolved_files()` and its text changed. Never resurrects a deleted file.
fn flush_source_if_present(lesson: &mut LessonData, edit_file: &str, new_source: &str) -> bool {
    let mut files = lesson.resolved_files();
    let Some(existing) = files.get(edit_file) else {
        return false;
    };
    if existing == new_source {
        return false;
    }
    files.insert(edit_file.to_string(), new_source.to_string());
    lesson.files = files;
    sync_lesson_legacy_fields(lesson);
    true
}

// Studio keeps its own sizing policy; the learner workspace prioritizes notes in tiles.
const FILES_AUTOCOLLAPSE_WIDTH: f32 = 920.0;
const TREE_AUTOCOLLAPSE_WIDTH: f32 = 1120.0;

fn initial_sidebar_visibility(vp_w: f32) -> (bool, bool) {
    (
        vp_w >= FILES_AUTOCOLLAPSE_WIDTH,
        vp_w >= TREE_AUTOCOLLAPSE_WIDTH,
    )
}

fn course_settings_horizontal_split(vp_w: f32) -> bool {
    vp_w >= 1080.0
}

fn remap_index_after_move(idx: usize, from: usize, to: usize) -> usize {
    if idx == from {
        to
    } else if from < to && idx > from && idx <= to {
        idx - 1
    } else if to < from && idx >= to && idx < from {
        idx + 1
    } else {
        idx
    }
}

fn reorder_chapter_in_course(
    chapters: &mut Vec<ChapterData>,
    course_idx: usize,
    from: usize,
    to: usize,
    selection: Option<Selection>,
) -> (bool, Option<Selection>) {
    if from == to || from >= chapters.len() || to >= chapters.len() {
        return (false, selection);
    }
    let item = chapters.remove(from);
    chapters.insert(to, item);
    let next_selection = selection.map(|sel| match sel {
        Selection::Chapter {
            course_idx: c,
            chapter_idx: ch,
        } if c == course_idx => Selection::Chapter {
            course_idx: c,
            chapter_idx: remap_index_after_move(ch, from, to),
        },
        Selection::Lesson {
            course_idx: c,
            chapter_idx: ch,
            lesson_idx: l,
        } if c == course_idx => Selection::Lesson {
            course_idx: c,
            chapter_idx: remap_index_after_move(ch, from, to),
            lesson_idx: l,
        },
        other => other,
    });
    (true, next_selection)
}

fn reorder_lesson_in_chapter(
    lessons: &mut Vec<LessonData>,
    course_idx: usize,
    chapter_idx: usize,
    from: usize,
    to: usize,
    selection: Option<Selection>,
) -> (bool, Option<Selection>) {
    if from == to || from >= lessons.len() || to >= lessons.len() {
        return (false, selection);
    }
    let item = lessons.remove(from);
    lessons.insert(to, item);
    let next_selection = selection.map(|sel| match sel {
        Selection::Lesson {
            course_idx: c,
            chapter_idx: ch,
            lesson_idx: l,
        } if c == course_idx && ch == chapter_idx => Selection::Lesson {
            course_idx: c,
            chapter_idx: ch,
            lesson_idx: remap_index_after_move(l, from, to),
        },
        other => other,
    });
    (true, next_selection)
}

fn move_lesson_in_course(
    chapters: &mut [ChapterData],
    course_idx: usize,
    from_chapter: usize,
    from_lesson: usize,
    to_chapter: usize,
    to_lesson: Option<usize>,
    selection: Option<Selection>,
) -> (bool, Option<Selection>) {
    if from_chapter >= chapters.len()
        || to_chapter >= chapters.len()
        || from_lesson >= chapters[from_chapter].lessons.len()
    {
        return (false, selection);
    }

    if from_chapter == to_chapter {
        let Some(target_lesson) = to_lesson else {
            return (false, selection);
        };
        return reorder_lesson_in_chapter(
            &mut chapters[from_chapter].lessons,
            course_idx,
            from_chapter,
            from_lesson,
            target_lesson,
            selection,
        );
    }

    let target_len = chapters[to_chapter].lessons.len();
    let insert_at = match to_lesson {
        Some(idx) if idx <= target_len => idx,
        Some(_) => return (false, selection),
        None => target_len,
    };

    let item = chapters[from_chapter].lessons.remove(from_lesson);
    chapters[to_chapter].lessons.insert(insert_at, item);

    let next_selection = selection.map(|sel| match sel {
        Selection::Lesson {
            course_idx: c,
            chapter_idx: ch,
            lesson_idx: l,
        } if c == course_idx => {
            if ch == from_chapter {
                if l == from_lesson {
                    Selection::Lesson {
                        course_idx: c,
                        chapter_idx: to_chapter,
                        lesson_idx: insert_at,
                    }
                } else if l > from_lesson {
                    Selection::Lesson {
                        course_idx: c,
                        chapter_idx: ch,
                        lesson_idx: l - 1,
                    }
                } else {
                    sel
                }
            } else if ch == to_chapter {
                if l >= insert_at {
                    Selection::Lesson {
                        course_idx: c,
                        chapter_idx: ch,
                        lesson_idx: l + 1,
                    }
                } else {
                    sel
                }
            } else {
                sel
            }
        }
        other => other,
    });

    (true, next_selection)
}

impl StudioApp {
    fn mode(&self) -> StudioMode {
        if self.admin_auth.is_some() {
            StudioMode::Admin
        } else {
            StudioMode::Contributor
        }
    }

    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let c_slug = new_single_line_input("e.g. rust-the-book", window, cx);
        let c_title = new_single_line_input("Course title", window, cx);
        let c_tagline = new_single_line_input("Short one-line tagline", window, cx);
        let c_description = new_multiline_input("Course catalog description", 3, 6, window, cx);
        let c_language = new_single_line_input("Rust", window, cx);
        let c_difficulty = new_single_line_input("Beginner -> Intermediate", window, cx);
        let c_accent = new_single_line_input("#22d3ee", window, cx);
        let c_project_name = new_single_line_input("Optional — e.g. hello_rust", window, cx);
        let c_bin_name = new_single_line_input("Optional — matches [[bin]] name", window, cx);
        let c_cargo_toml = new_code_editor(
            "toml",
            "[package]\nname = \"my-course-lab\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
            window,
            cx,
        );

        let ch_number = new_single_line_input("01", window, cx);
        let ch_title = new_single_line_input("Chapter title", window, cx);

        let l_slug = new_single_line_input("c1l01", window, cx);
        let l_number = new_single_line_input("01", window, cx);
        let l_title = new_single_line_input("Lesson title", window, cx);
        let l_subtitle = new_single_line_input("Short subtitle", window, cx);
        let l_lore = new_multiline_input(
            "Lesson dialogue or context (Markdown: **bold**, *italic*, `code`, ```rust)",
            3,
            8,
            window,
            cx,
        );
        let l_source = new_code_editor(
            "rust",
            "/// @static use std::io;\nfn main() {\n    println!(\"hi\");\n}",
            window,
            cx,
        );
        let file_dialog_input = new_single_line_input("e.g. src/theme.rs", window, cx);

        let note_title_input = new_single_line_input("Title (optional)", window, cx);
        let note_body_input = new_multiline_input("Add an inline comment...", 2, 4, window, cx);

        let auth_email = new_single_line_input("admin@example.com", window, cx);
        let auth_password = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Password")
                .masked(true)
        });
        let ws_path_input = new_single_line_input("/path/to/codestep-workspace", window, cx);

        let watched_inputs = [
            &c_slug,
            &c_title,
            &c_tagline,
            &c_language,
            &c_difficulty,
            &c_accent,
            &c_project_name,
            &c_bin_name,
            &ch_number,
            &ch_title,
            &l_slug,
            &l_number,
            &l_title,
            &l_subtitle,
        ];
        let mut _subs: Vec<Subscription> = watched_inputs
            .into_iter()
            .map(|inp| {
                cx.subscribe(inp, |this, _, event: &InputEvent, cx| {
                    if matches!(event, InputEvent::Change) {
                        this.apply_inputs_to_model(cx);
                    }
                })
            })
            .collect();

        for ta in [&c_description, &l_lore] {
            _subs.push(cx.subscribe(ta, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.apply_inputs_to_model(cx);
                }
            }));
        }

        _subs.push(
            cx.subscribe(&c_cargo_toml, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.apply_inputs_to_model(cx);
                }
            }),
        );

        let active_file_notes: Rc<RefCell<Vec<AnchoredNote>>> = Rc::new(RefCell::new(Vec::new()));
        let hover_notes = active_file_notes.clone();
        let (note_range_decorations, note_text_decorations, note_gutter_decorations) = l_source
            .update(cx, |ed, cx| {
                let ranges = ed.create_range_decorations_collection(Vec::new(), cx);
                let texts = ed.create_decorations_collection(Vec::new(), cx);
                let gutters = ed.create_gutter_decorations_collection(Vec::new(), cx);
                ed.set_gutter_decorations_width(px(3.0), cx);
                ed.lsp_mut().hover_provider =
                    Some(Rc::new(StudioNoteHoverProvider { notes: hover_notes }));
                (ranges, texts, gutters)
            });

        _subs.push(
            cx.subscribe(&l_source, |this, _, event: &InputEditsEvent, cx| {
                if this.syncing_inputs || this.suppress_note_edit_tracking {
                    return;
                }
                {
                    let mut notes = this.active_file_notes.borrow_mut();
                    for (edit, after_rope) in event.edits() {
                        let after_text = after_rope.to_string();
                        adjust_anchored_notes_for_edit(
                            &mut notes,
                            edit.start_byte,
                            edit.old_end_byte,
                            edit.new_end_byte,
                            &after_text,
                        );
                    }
                }
                this.note_editor = None;
                this.note_editor_error = None;
                this.sync_editor_note_decorations(cx);
                this.apply_inputs_to_model(cx);
            }),
        );

        let admin_auth = try_restore_admin_auth();
        let workspace_root = resolve_workspace_root(None);
        let init_vp_w = f32::from(window.viewport_size().width);
        let (left_files_open, right_tree_open) = initial_sidebar_visibility(init_vp_w);

        let mut app = Self {
            focus_handle: cx.focus_handle(),
            preview_focus_handle: cx.focus_handle(),
            admin_auth,
            auth_generation: 0,
            load_generation: 0,
            workspace_root,
            pr_creating: false,
            courses: Vec::new(),
            expanded_courses: HashSet::new(),
            selection: None,
            dirty_courses: HashSet::new(),
            loading: false,
            saving: false,
            edit_revision: 0,
            status_banner: None,
            pending_toast: None,
            pending_pr_dialog: None,
            pending_close_dialog: false,
            pending_clear_auth_password: false,
            preview_hovered_note: None,
            preview_pinned_note: None,
            preview_sessions: BTreeMap::new(),
            preview_active_file: None,
            preview_session_key: None,
            preview_lore_open: false,
            preview_scroll_handle: ScrollHandle::new(),
            pending_preview_scroll_sync: false,
            pending_focus_preview: false,
            compile_running: false,
            compile_output: None,
            compile_error_map: BTreeMap::new(),
            compile_cancel: None,
            compile_generation: 0,
            compile_task: None,
            pending_input_load: false,
            pending_editor_jump_line: None,
            lesson_tab: LessonTab::Edit,
            active_edit_file: None,
            diff_selected_file: None,
            metadata_expanded: false,
            left_files_open,
            right_tree_open,
            last_vp_width: init_vp_w,
            collapsed_file_dirs: HashSet::new(),
            diff_side_by_side_edit: false,
            file_tree_cache: RefCell::new(None),
            diff_cache: RefCell::new(None),
            file_dialog_input,
            file_dialog_error: None,
            auth_email,
            auth_password,
            auth_remember: true,
            auth_signing_in: false,
            auth_error: None,
            ws_path_input,
            ws_error: None,
            c_slug,
            c_title,
            c_tagline,
            c_description,
            c_language,
            c_difficulty,
            c_accent,
            c_project_name,
            c_bin_name,
            c_cargo_toml,
            ch_number,
            ch_title,
            l_slug,
            l_number,
            l_title,
            l_subtitle,
            l_lore,
            lore_preview_mode: false,
            l_source,
            active_file_notes,
            note_range_decorations,
            note_text_decorations,
            note_gutter_decorations,
            suppress_note_edit_tracking: false,
            note_editor: None,
            note_title_input,
            note_body_input,
            note_accent: None,
            note_editor_error: None,
            notes_strip_open: false,
            more_menu_open: false,
            syncing_inputs: false,
            _subs,
        };
        app.reload_courses(cx);
        app
    }

    fn reload_courses(&mut self, cx: &mut Context<Self>) {
        self.cancel_test_compile(false, cx);
        self.load_generation = self.load_generation.wrapping_add(1);
        let task_auth_gen = self.auth_generation;
        let task_load_gen = self.load_generation;
        let auth_opt = self.admin_auth.clone();
        let ws = self.workspace_root.clone();
        let is_admin = auth_opt.is_some();

        self.loading = true;
        self.status_banner = Some((
            true,
            if is_admin {
                "Loading courses from Supabase...".into()
            } else {
                format!("Loading courses from {}...", courses_dir_for(&ws).display()).into()
            },
        ));
        cx.notify();

        cx.spawn(async move |this, cx| {
            let (updated_auth, res) = cx
                .background_spawn(async move {
                    if let Some(mut auth) = auth_opt {
                        let res = fetch_all_courses(&mut auth);
                        (Some(auth), res)
                    } else {
                        let res = load_local_courses(&ws);
                        (None, res)
                    }
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                if view.load_generation != task_load_gen {
                    return;
                }
                view.loading = false;
                if let Some(auth) = updated_auth
                    && view.auth_generation == task_auth_gen
                    && view.admin_auth.is_some()
                {
                    view.admin_auth = Some(auth);
                }
                match res {
                    Ok(courses) => {
                        let count = courses.len();
                        view.courses = courses;
                        view.dirty_courses.clear();
                        view.expanded_courses.clear();
                        if !view.courses.is_empty() {
                            view.expanded_courses.insert(0);
                            view.select(Selection::CourseSettings(0), cx);
                        } else {
                            view.selection = None;
                        }
                        view.status_banner = Some((
                            true,
                            if is_admin {
                                format!("Loaded {count} courses from Supabase.").into()
                            } else {
                                format!(
                                    "Loaded {count} local courses from {} (Contributor Mode).",
                                    courses_dir_for(&view.workspace_root).display()
                                )
                                .into()
                            },
                        ));
                    }
                    Err(err) => {
                        view.status_banner = Some((false, err.into()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn open_admin_sign_in_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.auth_error = None;
        self.auth_signing_in = false;
        self.auth_password
            .update(cx, |i, cx| i.set_value(String::new(), window, cx));
        let entity = cx.entity();

        window.open_dialog(cx, move |dialog, _, cx| {
            let state = entity.read(cx);
            let email = state.auth_email.clone();
            let password = state.auth_password.clone();
            let remember = state.auth_remember;
            let signing_in = state.auth_signing_in;
            let error = state.auth_error.clone();
            let entity_toggle = entity.clone();
            let entity_cancel = entity.clone();
            let entity_submit = entity.clone();

            dialog
                .title("Admin Sign In (Supabase)")
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(palette::TEXT_MUTED))
                                .child(
                                    "Sign in with a Supabase account listed in public.studio_admins to edit and publish live courses.",
                                ),
                        )
                        .child(labeled_input("Email", &email))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(palette::TEXT_MUTED))
                                        .child("Password"),
                                )
                                .child(Input::new(&password).mask_toggle()),
                        )
                        .child(
                            Switch::new("st-auth-remember")
                                .small()
                                .checked(remember)
                                .label("Remember session on this machine")
                                .on_click(move |checked: &bool, _, cx| {
                                    entity_toggle.update(cx, |this, cx| {
                                        this.auth_remember = *checked;
                                        cx.notify();
                                    });
                                }),
                        )
                        .when_some(error, |col, err| {
                            col.child(Alert::error("st-auth-error", err).small())
                        })
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_end()
                                .gap_2()
                                .pt_1()
                                .child(
                                    Button::new("st-auth-cancel-btn")
                                        .secondary()
                                        .small()
                                        .label("Cancel")
                                        .on_click(move |_, window, cx| {
                                            entity_cancel.update(cx, |this, cx| {
                                                this.auth_password.update(cx, |i, cx| {
                                                    i.set_value(String::new(), window, cx)
                                                });
                                                this.auth_error = None;
                                                cx.notify();
                                            });
                                            window.close_dialog(cx);
                                        }),
                                )
                                .child(
                                    Button::new("st-auth-submit-btn")
                                        .primary()
                                        .small()
                                        .icon(IconName::Check)
                                        .loading(signing_in)
                                        .label(if signing_in {
                                            "Signing In..."
                                        } else {
                                            "Sign In"
                                        })
                                        .on_click(move |_, _, cx| {
                                            entity_submit.update(cx, |this, cx| {
                                                this.submit_admin_sign_in(cx);
                                            });
                                        }),
                                ),
                        ),
                )
        });
    }

    fn submit_admin_sign_in(&mut self, cx: &mut Context<Self>) {
        if self.auth_signing_in {
            return;
        }
        let email = self.auth_email.read(cx).value().trim().to_string();
        let password = self.auth_password.read(cx).value().to_string();
        let remember = self.auth_remember;

        if email.is_empty() || password.is_empty() {
            self.auth_error = Some("Email and password are required.".into());
            cx.notify();
            return;
        }

        self.auth_signing_in = true;
        self.auth_error = None;
        cx.notify();

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move { sign_in_admin(&email, &password, remember) })
                .await;
            let _ = this.update(cx, |view, cx| {
                view.auth_signing_in = false;
                match res {
                    Ok(auth) => {
                        let label = auth.label();
                        view.auth_generation = view.auth_generation.wrapping_add(1);
                        view.admin_auth = Some(auth);
                        view.auth_error = None;
                        view.pending_clear_auth_password = true;
                        view.pending_close_dialog = true;
                        view.pending_toast =
                            Some((ToastKind::Success, format!("Signed in as {label}.").into()));
                        view.reload_courses(cx);
                    }
                    Err(err) => {
                        view.auth_error = Some(err.into());
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn sign_out(&mut self, cx: &mut Context<Self>) {
        self.cancel_test_compile(false, cx);
        if let Err(err) = sign_out_admin() {
            let msg: SharedString = err.into();
            self.status_banner = Some((false, msg.clone()));
            self.pending_toast = Some((ToastKind::Error, msg));
            cx.notify();
            return;
        }
        self.auth_generation = self.auth_generation.wrapping_add(1);
        self.admin_auth = None;
        self.pending_toast = Some((
            ToastKind::Success,
            "Signed out — switched to Contributor Mode.".into(),
        ));
        self.reload_courses(cx);
    }

    pub(crate) fn open_workspace_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let current = self.workspace_root.display().to_string();
        self.ws_error = None;
        self.ws_path_input
            .update(cx, |i, cx| i.set_value(current, window, cx));
        let entity = cx.entity();

        window.open_dialog(cx, move |dialog, _, cx| {
            let state = entity.read(cx);
            let path_input = state.ws_path_input.clone();
            let err = state.ws_error.clone();
            let current_ws = state.workspace_root.display().to_string();
            let entity_apply = entity.clone();
            let entity_reset = entity.clone();

            dialog
                .title("Workspace Directory")
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(palette::TEXT_MUTED))
                                .child(
                                    "Point Studio to a local CodeStep checkout or courses workspace. Courses are read from and exported to <workspace>/courses/.",
                                ),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(palette::TEXT_DIM))
                                .child(format!("Current: {current_ws}")),
                        )
                        .child(labeled_input("Workspace Path", &path_input))
                        .when_some(err, |col, msg| {
                            col.child(Alert::error("st-ws-error", msg).small())
                        })
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .pt_1()
                                .child(
                                    Button::new("st-ws-reset-btn")
                                        .secondary()
                                        .small()
                                        .label("Reset to Default")
                                        .on_click(move |_, window, cx| {
                                            let mut close = false;
                                            entity_reset.update(cx, |this, cx| {
                                                match save_workspace_path(None) {
                                                    Ok(()) => {
                                                        this.workspace_root =
                                                            resolve_workspace_root(None);
                                                        this.ws_error = None;
                                                        let display =
                                                            this.workspace_root.display().to_string();
                                                        this.pending_toast = Some((
                                                            ToastKind::Success,
                                                            format!(
                                                                "Workspace reset to {display}"
                                                            )
                                                            .into(),
                                                        ));
                                                        if this.mode() == StudioMode::Contributor {
                                                            this.reload_courses(cx);
                                                        }
                                                        close = true;
                                                    }
                                                    Err(e) => {
                                                        this.ws_error = Some(e.into());
                                                    }
                                                }
                                                cx.notify();
                                            });
                                            if close {
                                                window.close_dialog(cx);
                                            }
                                        }),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap_2()
                                        .child(
                                            Button::new("st-ws-cancel-btn")
                                                .secondary()
                                                .small()
                                                .label("Cancel")
                                                .on_click(|_, window, cx| {
                                                    window.close_dialog(cx);
                                                }),
                                        )
                                        .child(
                                            Button::new("st-ws-apply-btn")
                                                .primary()
                                                .small()
                                                .icon(IconName::Check)
                                                .label("Apply & Reload")
                                                .on_click(move |_, window, cx| {
                                                    let mut close = false;
                                                    entity_apply.update(cx, |this, cx| {
                                                        let raw = this
                                                            .ws_path_input
                                                            .read(cx)
                                                            .value()
                                                            .trim()
                                                            .to_string();
                                                        let path = Path::new(&raw);
                                                        if raw.is_empty() || !path.is_dir() {
                                                            this.ws_error = Some(
                                                                format!(
                                                                    "Directory does not exist: {raw}"
                                                                )
                                                                .into(),
                                                            );
                                                        } else {
                                                            match save_workspace_path(Some(path)) {
                                                                Ok(()) => {
                                                                    this.workspace_root =
                                                                        path.to_path_buf();
                                                                    this.ws_error = None;
                                                                    this.pending_toast = Some((
                                                                        ToastKind::Success,
                                                                        format!(
                                                                            "Workspace set to {}",
                                                                            path.display()
                                                                        )
                                                                        .into(),
                                                                    ));
                                                                    if this.mode()
                                                                        == StudioMode::Contributor
                                                                    {
                                                                        this.reload_courses(cx);
                                                                    }
                                                                    close = true;
                                                                }
                                                                Err(e) => {
                                                                    this.ws_error = Some(e.into());
                                                                }
                                                            }
                                                        }
                                                        cx.notify();
                                                    });
                                                    if close {
                                                        window.close_dialog(cx);
                                                    }
                                                }),
                                        ),
                                ),
                        ),
                )
        });
    }

    fn pull_public_catalog(&mut self, cx: &mut Context<Self>) {
        self.cancel_test_compile(false, cx);
        self.load_generation = self.load_generation.wrapping_add(1);
        let task_load_gen = self.load_generation;
        let ws = self.workspace_root.clone();
        self.loading = true;
        self.status_banner = Some((
            true,
            format!(
                "Importing published courses from public catalog into {}...",
                courses_dir_for(&ws).display()
            )
            .into(),
        ));
        cx.notify();

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move { import_public_catalog_courses(&ws) })
                .await;
            let _ = this.update(cx, |view, cx| {
                if view.load_generation != task_load_gen {
                    return;
                }
                view.loading = false;
                match res {
                    Ok((courses, imported)) => {
                        view.courses = courses;
                        view.dirty_courses.clear();
                        view.expanded_courses.clear();
                        if !view.courses.is_empty() {
                            view.expanded_courses.insert(0);
                            view.select(Selection::CourseSettings(0), cx);
                        } else {
                            view.selection = None;
                        }
                        view.status_banner = None;
                        view.pending_toast = Some((
                            ToastKind::Success,
                            format!(
                                "Imported {imported} published courses into {}.",
                                courses_dir_for(&view.workspace_root).display()
                            )
                            .into(),
                        ));
                    }
                    Err(err) => {
                        let msg: SharedString = err.into();
                        view.status_banner = Some((false, msg.clone()));
                        view.pending_toast = Some((ToastKind::Error, msg));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn cached_file_tree(
        &self,
        course_idx: usize,
        chapter_idx: usize,
        lesson_idx: usize,
    ) -> ResolvedFileTree {
        let key = (
            self.selection,
            self.active_edit_file.clone(),
            self.edit_revision,
        );
        if let Some((cached_key, cached_tree)) = self.file_tree_cache.borrow().as_ref()
            && *cached_key == key
        {
            return cached_tree.clone();
        }
        let Some(course) = self.courses.get(course_idx) else {
            return build_resolved_file_tree(&BTreeMap::new(), &BTreeMap::new(), false);
        };
        let Some(lesson) = course
            .bundle
            .chapters
            .get(chapter_idx)
            .and_then(|c| c.lessons.get(lesson_idx))
        else {
            return build_resolved_file_tree(&BTreeMap::new(), &BTreeMap::new(), false);
        };
        let current = lesson.resolved_files();
        let previous = course.bundle.previous_lesson_files(chapter_idx, lesson_idx);
        let tree = build_resolved_file_tree(&current, &previous, lesson.blank_slate);
        *self.file_tree_cache.borrow_mut() = Some((key, tree.clone()));
        tree
    }

    fn load_source_into_editor(
        &mut self,
        raw_source: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (clean, notes) = extract_notes_for_editor(raw_source);
        *self.active_file_notes.borrow_mut() = notes;
        let was_syncing = self.syncing_inputs;
        self.syncing_inputs = true;
        self.l_source
            .update(cx, |e, cx| e.set_value(clean, window, cx));
        self.syncing_inputs = was_syncing;
        self.sync_editor_note_decorations(cx);
    }

    fn sync_editor_note_decorations(&self, cx: &mut App) {
        let active_range = self.note_editor.as_ref().map(|d| d.range.clone());
        let notes = self.active_file_notes.borrow();
        let mut range_decs = Vec::with_capacity(notes.len());
        let mut text_decs = Vec::with_capacity(notes.len());
        let mut gutter_decs = Vec::with_capacity(notes.len());

        for item in notes.iter() {
            let accent = item.note.accent.unwrap_or(palette::ACCENT_CYAN);
            let is_editing = active_range.as_ref().is_some_and(|r| *r == item.range);
            range_decs.push(
                RangeDecoration::new(item.range.clone())
                    .with_style(RangeDecorationStyle::Fill)
                    .with_color(Hsla::from(rgba(note_rgba(
                        accent,
                        if is_editing { 0x36 } else { 0x1e },
                    )))),
            );
            text_decs.push(TextDecoration::new(
                item.range.clone(),
                HighlightStyle {
                    underline: Some(UnderlineStyle {
                        thickness: px(1.5),
                        color: Some(Hsla::from(rgba(note_rgba(
                            accent,
                            if is_editing { 0xee } else { 0x99 },
                        )))),
                        wavy: false,
                    }),
                    ..Default::default()
                },
            ));
            gutter_decs.push(
                GutterDecoration::new(item.range.clone()).with_color(Hsla::from(rgb(accent))),
            );
        }

        self.note_range_decorations.set(range_decs, cx);
        self.note_text_decorations.set(text_decs, cx);
        self.note_gutter_decorations.set(gutter_decs, cx);
    }

    pub(crate) fn flush_active_source_buffer(&mut self, cx: &mut Context<Self>) {
        if self.syncing_inputs || self.pending_input_load {
            return;
        }
        let Some(Selection::Lesson {
            course_idx,
            chapter_idx,
            lesson_idx,
        }) = self.selection
        else {
            return;
        };
        let Some(edit_file) = self.active_edit_file.clone() else {
            return;
        };
        let clean = self.l_source.read(cx).value().to_string();
        let current_text = embed_notes_into_source(&clean, &self.active_file_notes.borrow());
        if let Some(course) = self.courses.get_mut(course_idx)
            && let Some(lesson) = course
                .bundle
                .chapters
                .get_mut(chapter_idx)
                .and_then(|ch| ch.lessons.get_mut(lesson_idx))
            && flush_source_if_present(lesson, &edit_file, &current_text)
        {
            let slug = course.bundle.slug.clone();
            self.mark_dirty(slug);
        }
    }

    pub(crate) fn switch_edit_file(
        &mut self,
        path: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((c_idx, ch_idx, l_idx)) = self.selected_lesson_indices() else {
            return;
        };
        self.flush_active_source_buffer(cx);
        let content = self
            .courses
            .get(c_idx)
            .and_then(|c| c.bundle.chapters.get(ch_idx))
            .and_then(|ch| ch.lessons.get(l_idx))
            .and_then(|l| l.resolved_files().get(path).cloned());
        let Some(content) = content else {
            return;
        };
        self.active_edit_file = Some(path.to_string());
        self.diff_selected_file = Some(path.to_string());
        self.note_editor = None;
        self.note_editor_error = None;
        self.notes_strip_open = false;
        self.load_source_into_editor(&content, window, cx);
        cx.notify();
    }

    pub(crate) fn open_deleted_file_diff(
        &mut self,
        path: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.flush_active_source_buffer(cx);
        self.diff_selected_file = Some(path.to_string());
        self.set_lesson_tab(LessonTab::Diff, window, cx);
    }

    pub(crate) fn jump_to_edit_line(
        &mut self,
        path: &str,
        line_1based: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.switch_edit_file(path, window, cx);
        self.lesson_tab = LessonTab::Edit;
        let max_line_0 = self
            .selected_lesson_indices()
            .and_then(|(c, ch, l)| {
                self.courses
                    .get(c)?
                    .bundle
                    .chapters
                    .get(ch)?
                    .lessons
                    .get(l)?
                    .resolved_files()
                    .get(path)
                    .map(|src| src.lines().count().saturating_sub(1))
            })
            .unwrap_or(0);
        let line_0 = line_1based.saturating_sub(1).min(max_line_0);
        self.pending_editor_jump_line = Some(line_0);
        cx.notify();
    }

    pub(crate) fn set_lesson_tab(
        &mut self,
        tab: LessonTab,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((c_idx, ch_idx, l_idx)) = self.selected_lesson_indices() else {
            return;
        };
        self.flush_active_source_buffer(cx);
        self.lesson_tab = tab;
        self.note_editor = None;
        self.note_editor_error = None;
        if tab == LessonTab::Edit {
            if let Some(lesson) = self
                .courses
                .get(c_idx)
                .and_then(|c| c.bundle.chapters.get(ch_idx))
                .and_then(|ch| ch.lessons.get(l_idx))
            {
                let resolved = lesson.resolved_files();
                let needs_reset = self
                    .active_edit_file
                    .as_ref()
                    .is_none_or(|p| !resolved.contains_key(p));
                if needs_reset {
                    let fallback = lesson.active_file.clone();
                    let content = resolved.get(&fallback).cloned().unwrap_or_default();
                    self.active_edit_file = Some(fallback);
                    self.load_source_into_editor(&content, window, cx);
                }
            }
        } else if tab == LessonTab::Preview {
            self.pending_focus_preview = true;
            window.focus(&self.preview_focus_handle, cx);
        }
        cx.notify();
    }

    pub(crate) fn set_target_file(
        &mut self,
        c_idx: usize,
        ch_idx: usize,
        l_idx: usize,
        path: &str,
        cx: &mut Context<Self>,
    ) {
        self.flush_active_source_buffer(cx);
        let Some(course) = self.courses.get_mut(c_idx) else {
            return;
        };
        let Some(lesson) = course
            .bundle
            .chapters
            .get_mut(ch_idx)
            .and_then(|ch| ch.lessons.get_mut(l_idx))
        else {
            return;
        };
        match set_lesson_target_file(lesson, path) {
            Ok(()) => {
                let slug = course.bundle.slug.clone();
                self.mark_dirty(slug);
                self.pending_toast = Some((
                    ToastKind::Success,
                    format!("Learner target set to {path}.").into(),
                ));
            }
            Err(err) => {
                self.pending_toast = Some((ToastKind::Error, err.into()));
            }
        }
        cx.notify();
    }

    pub(crate) fn move_file_to_folder(
        &mut self,
        c_idx: usize,
        ch_idx: usize,
        l_idx: usize,
        file_path: &str,
        target_folder: &str,
        cx: &mut Context<Self>,
    ) {
        self.flush_active_source_buffer(cx);
        let Some(course) = self.courses.get_mut(c_idx) else {
            return;
        };
        let Some(lesson) = course
            .bundle
            .chapters
            .get_mut(ch_idx)
            .and_then(|ch| ch.lessons.get_mut(l_idx))
        else {
            return;
        };
        match move_lesson_file_to_folder(lesson, file_path, target_folder) {
            Ok(new_path) => {
                if new_path != file_path {
                    let slug = course.bundle.slug.clone();
                    if self.active_edit_file.as_deref() == Some(file_path) {
                        self.active_edit_file = Some(new_path.clone());
                    }
                    if self.diff_selected_file.as_deref() == Some(file_path) {
                        self.diff_selected_file = Some(new_path.clone());
                    }
                    self.mark_dirty(slug);
                    self.pending_toast = Some((
                        ToastKind::Success,
                        format!("Moved {file_path} -> {new_path}.").into(),
                    ));
                }
            }
            Err(err) => {
                self.pending_toast = Some((ToastKind::Error, err.into()));
            }
        }
        cx.notify();
    }

    pub(crate) fn restore_deleted_file(
        &mut self,
        c_idx: usize,
        ch_idx: usize,
        l_idx: usize,
        path: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.flush_active_source_buffer(cx);
        let Some(prev_content) = self
            .courses
            .get(c_idx)
            .and_then(|c| c.bundle.previous_lesson_files(ch_idx, l_idx).remove(path))
        else {
            return;
        };
        let Some(course) = self.courses.get_mut(c_idx) else {
            return;
        };
        let Some(lesson) = course
            .bundle
            .chapters
            .get_mut(ch_idx)
            .and_then(|ch| ch.lessons.get_mut(l_idx))
        else {
            return;
        };
        match add_lesson_file(lesson, path, prev_content.clone()) {
            Ok(clean) => {
                let slug = course.bundle.slug.clone();
                self.mark_dirty(slug);
                self.active_edit_file = Some(clean.clone());
                self.load_source_into_editor(&prev_content, window, cx);
                self.pending_toast =
                    Some((ToastKind::Success, format!("Restored {clean}.").into()));
            }
            Err(err) => {
                self.pending_toast = Some((ToastKind::Error, err.into()));
            }
        }
        cx.notify();
    }

    pub(crate) fn open_add_file_dialog(
        &mut self,
        c_idx: usize,
        ch_idx: usize,
        l_idx: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.flush_active_source_buffer(cx);
        self.file_dialog_error = None;
        self.file_dialog_input
            .update(cx, |i, cx| i.set_value("src/".to_string(), window, cx));
        let entity = cx.entity();

        window.open_dialog(cx, move |dialog, _, cx| {
            let state = entity.read(cx);
            let input = state.file_dialog_input.clone();
            let err = state.file_dialog_error.clone();
            let entity_ok = entity.clone();

            dialog
                .title("New Lesson File")
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(palette::TEXT_MUTED))
                                .child("Enter a relative path inside the lesson workspace (e.g. src/theme.rs or src/ui/panel.rs)."),
                        )
                        .child(labeled_input("File Path", &input))
                        .when_some(err, |col, msg| {
                            col.child(Alert::error("st-add-file-err", msg).small())
                        })
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .justify_end()
                                .gap_2()
                                .child(
                                    Button::new("st-add-file-cancel")
                                        .secondary()
                                        .small()
                                        .label("Cancel")
                                        .on_click(|_, window, cx| {
                                            window.close_dialog(cx);
                                        }),
                                )
                                .child(
                                    Button::new("st-add-file-confirm")
                                        .primary()
                                        .small()
                                        .icon(IconName::Plus)
                                        .label("Create File")
                                        .on_click(move |_, window, cx| {
                                            let mut close = false;
                                            entity_ok.update(cx, |this, cx| {
                                                let raw = this
                                                    .file_dialog_input
                                                    .read(cx)
                                                    .value()
                                                    .trim()
                                                    .to_string();
                                                if let Some(course) = this.courses.get_mut(c_idx)
                                                    && let Some(lesson) = course
                                                        .bundle
                                                        .chapters
                                                        .get_mut(ch_idx)
                                                        .and_then(|ch| ch.lessons.get_mut(l_idx))
                                                {
                                                    match add_lesson_file(lesson, &raw, String::new())
                                                    {
                                                        Ok(clean) => {
                                                            let slug = course.bundle.slug.clone();
                                                            this.file_dialog_error = None;
                                                            this.mark_dirty(slug);
                                                            this.active_edit_file =
                                                                Some(clean.clone());
                                                            this.load_source_into_editor(
                                                                "", window, cx,
                                                            );
                                                            this.pending_toast = Some((
                                                                ToastKind::Success,
                                                                format!("Created {clean}.").into(),
                                                            ));
                                                            close = true;
                                                        }
                                                        Err(e) => {
                                                            this.file_dialog_error = Some(e.into());
                                                        }
                                                    }
                                                }
                                                cx.notify();
                                            });
                                            if close {
                                                window.close_dialog(cx);
                                            }
                                        }),
                                ),
                        ),
                )
        });
    }

    pub(crate) fn open_rename_file_dialog(
        &mut self,
        c_idx: usize,
        ch_idx: usize,
        l_idx: usize,
        old_path: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.flush_active_source_buffer(cx);
        self.file_dialog_error = None;
        self.file_dialog_input
            .update(cx, |i, cx| i.set_value(old_path.to_string(), window, cx));
        let old_owned = old_path.to_string();
        let entity = cx.entity();

        window.open_dialog(cx, move |dialog, _, cx| {
            let state = entity.read(cx);
            let input = state.file_dialog_input.clone();
            let err = state.file_dialog_error.clone();
            let entity_ok = entity.clone();
            let old_for_ok = old_owned.clone();

            dialog
                .title(format!("Rename / Move \"{old_owned}\""))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(labeled_input("New File Path", &input))
                        .when_some(err, |col, msg| {
                            col.child(Alert::error("st-ren-file-err", msg).small())
                        })
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .justify_end()
                                .gap_2()
                                .child(
                                    Button::new("st-ren-file-cancel")
                                        .secondary()
                                        .small()
                                        .label("Cancel")
                                        .on_click(|_, window, cx| {
                                            window.close_dialog(cx);
                                        }),
                                )
                                .child(
                                    Button::new("st-ren-file-confirm")
                                        .primary()
                                        .small()
                                        .icon(IconName::Check)
                                        .label("Rename")
                                        .on_click(move |_, window, cx| {
                                            let mut close = false;
                                            entity_ok.update(cx, |this, cx| {
                                                let raw = this
                                                    .file_dialog_input
                                                    .read(cx)
                                                    .value()
                                                    .trim()
                                                    .to_string();
                                                if let Some(course) = this.courses.get_mut(c_idx)
                                                    && let Some(lesson) = course
                                                        .bundle
                                                        .chapters
                                                        .get_mut(ch_idx)
                                                        .and_then(|ch| ch.lessons.get_mut(l_idx))
                                                {
                                                    match rename_lesson_file(
                                                        lesson,
                                                        &old_for_ok,
                                                        &raw,
                                                    ) {
                                                        Ok(new_path) => {
                                                            this.file_dialog_error = None;
                                                            if new_path != old_for_ok {
                                                                let slug =
                                                                    course.bundle.slug.clone();
                                                                if this.active_edit_file.as_deref()
                                                                    == Some(old_for_ok.as_str())
                                                                {
                                                                    this.active_edit_file =
                                                                        Some(new_path.clone());
                                                                }
                                                                if this
                                                                    .diff_selected_file
                                                                    .as_deref()
                                                                    == Some(old_for_ok.as_str())
                                                                {
                                                                    this.diff_selected_file =
                                                                        Some(new_path.clone());
                                                                }
                                                                this.mark_dirty(slug);
                                                                this.pending_toast = Some((
                                                                    ToastKind::Success,
                                                                    format!(
                                                                        "Renamed {old_for_ok} -> {new_path}."
                                                                    )
                                                                    .into(),
                                                                ));
                                                            }
                                                            close = true;
                                                        }
                                                        Err(e) => {
                                                            this.file_dialog_error = Some(e.into());
                                                        }
                                                    }
                                                }
                                                cx.notify();
                                            });
                                            if close {
                                                window.close_dialog(cx);
                                            }
                                        }),
                                ),
                        ),
                )
        });
    }

    pub(crate) fn confirm_delete_file(
        &mut self,
        c_idx: usize,
        ch_idx: usize,
        l_idx: usize,
        path: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.flush_active_source_buffer(cx);
        let path_owned = path.to_string();
        let entity = cx.entity().downgrade();
        window.open_alert_dialog(cx, move |alert, _, _| {
            let entity = entity.clone();
            let path_for_ok = path_owned.clone();
            alert
                .confirm()
                .title(format!("Delete file \"{path_owned}\"?"))
                .description(
                    "Removes this file from the current lesson. Predecessor lessons are unaffected.",
                )
                .on_ok(move |_, window, cx| {
                    let _ = entity.update(cx, |this, cx| {
                        if let Some(course) = this.courses.get_mut(c_idx)
                            && let Some(lesson) = course
                                .bundle
                                .chapters
                                .get_mut(ch_idx)
                                .and_then(|ch| ch.lessons.get_mut(l_idx))
                        {
                            match delete_lesson_file(lesson, &path_for_ok) {
                                Ok(fallback) => {
                                    let slug = course.bundle.slug.clone();
                                    let next_content = lesson
                                        .files
                                        .get(&fallback)
                                        .cloned()
                                        .unwrap_or_default();
                                    this.mark_dirty(slug);
                                    if this.active_edit_file.as_deref()
                                        == Some(path_for_ok.as_str())
                                    {
                                        this.active_edit_file = Some(fallback);
                                        this.load_source_into_editor(&next_content, window, cx);
                                    }
                                    this.pending_toast = Some((
                                        ToastKind::Success,
                                        format!("Deleted {path_for_ok}.").into(),
                                    ));
                                }
                                Err(err) => {
                                    this.pending_toast = Some((ToastKind::Error, err.into()));
                                }
                            }
                        }
                        cx.notify();
                    });
                    true
                })
        });
    }

    pub(crate) fn toggle_blank_slate(
        &mut self,
        c_idx: usize,
        ch_idx: usize,
        l_idx: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.flush_active_source_buffer(cx);
        let Some((currently_blank, has_predecessor, file_count)) =
            self.courses.get(c_idx).and_then(|c| {
                let lesson = c
                    .bundle
                    .chapters
                    .get(ch_idx)
                    .and_then(|ch| ch.lessons.get(l_idx))?;
                let has_prev = !c.bundle.previous_lesson_files(ch_idx, l_idx).is_empty()
                    || find_predecessor_lesson(&c.bundle.chapters, ch_idx, l_idx).is_some();
                let file_count = lesson.resolved_files().len();
                Some((lesson.blank_slate, has_prev, file_count))
            })
        else {
            return;
        };

        if currently_blank {
            if let Some(course) = self.courses.get_mut(c_idx)
                && let Some(lesson) = course
                    .bundle
                    .chapters
                    .get_mut(ch_idx)
                    .and_then(|ch| ch.lessons.get_mut(l_idx))
            {
                apply_blank_slate_transition(lesson, false, false);
                let slug = course.bundle.slug.clone();
                self.mark_dirty(slug);
                self.pending_toast = Some((
                    ToastKind::Warning,
                    "Blank Slate disabled — re-attached inheritance to predecessor lesson.".into(),
                ));
            }
            cx.notify();
            return;
        }

        if !has_predecessor {
            if let Some(course) = self.courses.get_mut(c_idx)
                && let Some(lesson) = course
                    .bundle
                    .chapters
                    .get_mut(ch_idx)
                    .and_then(|ch| ch.lessons.get_mut(l_idx))
            {
                apply_blank_slate_transition(lesson, true, false);
                let slug = course.bundle.slug.clone();
                self.mark_dirty(slug);
                self.pending_toast = Some((
                    ToastKind::Success,
                    "Marked as Blank Slate (independent codebase).".into(),
                ));
            }
            cx.notify();
            return;
        }

        let files_phrase = match file_count {
            0 => "any files".to_string(),
            1 => "the 1 file".to_string(),
            n => format!("all {n} files"),
        };
        let keep_desc = format!(
            "Keeps {files_phrase} currently in this lesson as a standalone starting point, without diffing against the previous lesson."
        );
        let reset_desc = format!(
            "Deletes {files_phrase} in this lesson and replaces them with a single minimal src/main.rs."
        );

        let entity_keep = cx.entity();
        let entity_reset = cx.entity();
        window.open_dialog(cx, move |dialog, _, _| {
            let entity_keep = entity_keep.clone();
            let entity_reset = entity_reset.clone();
            let keep_desc = keep_desc.clone();
            let reset_desc = reset_desc.clone();
            dialog
                .width(px(500.0))
                .title("Enable Blank Slate?")
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(palette::TEXT_MUTED))
                                .child("Blank Slate disconnects this lesson from its predecessor so learners start fresh with no diff. Choose how to initialize this lesson's files:"),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .child(
                                    div()
                                        .p_3()
                                        .rounded_md()
                                        .bg(rgb(palette::BG_CARD))
                                        .border_1()
                                        .border_color(rgb(palette::BORDER_SUBTLE))
                                        .flex()
                                        .flex_row()
                                        .gap_2p5()
                                        .child(
                                            div()
                                                .w(px(3.0))
                                                .flex_shrink_0()
                                                .rounded_full()
                                                .bg(rgb(palette::ACCENT_CYAN)),
                                        )
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .flex()
                                                .flex_col()
                                                .gap_1()
                                                .child(
                                                    div()
                                                        .flex()
                                                        .flex_row()
                                                        .items_center()
                                                        .justify_between()
                                                        .gap_2()
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .font_weight(FontWeight::SEMIBOLD)
                                                                .text_color(rgb(palette::ACCENT_CYAN))
                                                                .child("Keep Files"),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .text_color(rgb(palette::TEXT_DIM))
                                                                .child("Non-destructive"),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(rgb(palette::TEXT_MUTED))
                                                        .child(keep_desc),
                                                ),
                                        ),
                                )
                                .child(
                                    div()
                                        .p_3()
                                        .rounded_md()
                                        .bg(rgb(palette::BG_CARD))
                                        .border_1()
                                        .border_color(rgb(palette::BORDER_SUBTLE))
                                        .flex()
                                        .flex_row()
                                        .gap_2p5()
                                        .child(
                                            div()
                                                .w(px(3.0))
                                                .flex_shrink_0()
                                                .rounded_full()
                                                .bg(rgb(palette::TEXT_ERROR)),
                                        )
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .flex()
                                                .flex_col()
                                                .gap_1()
                                                .child(
                                                    div()
                                                        .flex()
                                                        .flex_row()
                                                        .items_center()
                                                        .justify_between()
                                                        .gap_2()
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .font_weight(FontWeight::SEMIBOLD)
                                                                .text_color(rgb(palette::TEXT_ERROR))
                                                                .child("Wipe & Reset"),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .text_color(rgb(palette::TEXT_DIM))
                                                                .child("Destructive"),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(rgb(palette::TEXT_MUTED))
                                                        .child(reset_desc),
                                                ),
                                        ),
                                ),
                        ),
                )
                .footer(
                    div()
                        .w_full()
                        .border_t_1()
                        .border_color(rgb(palette::BORDER_SUBTLE))
                        .pt_3()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .child(
                            Button::new("st-bs-cancel")
                                .secondary()
                                .small()
                                .label("Cancel")
                                .on_click(|_, window, cx| {
                                    window.close_dialog(cx);
                                }),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_2()
                                .child(
                                    Button::new("st-bs-reset")
                                        .danger()
                                        .small()
                                        .label("Wipe & Reset")
                                        .on_click(move |_, window, cx| {
                                            entity_reset.update(cx, |this, cx| {
                                                if let Some(course) = this.courses.get_mut(c_idx)
                                                    && let Some(lesson) = course
                                                        .bundle
                                                        .chapters
                                                        .get_mut(ch_idx)
                                                        .and_then(|ch| ch.lessons.get_mut(l_idx))
                                                {
                                                    apply_blank_slate_transition(
                                                        lesson, true, true,
                                                    );
                                                    let next_active = lesson.active_file.clone();
                                                    let next_src = lesson.source.clone();
                                                    let slug = course.bundle.slug.clone();
                                                    this.mark_dirty(slug);
                                                    this.active_edit_file = Some(next_active);
                                                    this.load_source_into_editor(
                                                        &next_src, window, cx,
                                                    );
                                                    this.pending_toast = Some((
                                                        ToastKind::Warning,
                                                        "Blank Slate enabled — reset to empty starter."
                                                            .into(),
                                                    ));
                                                }
                                                cx.notify();
                                            });
                                            window.close_dialog(cx);
                                        }),
                                )
                                .child(
                                    Button::new("st-bs-keep")
                                        .primary()
                                        .small()
                                        .label("Keep Files")
                                        .on_click(move |_, window, cx| {
                                            entity_keep.update(cx, |this, cx| {
                                                if let Some(course) = this.courses.get_mut(c_idx)
                                                    && let Some(lesson) = course
                                                        .bundle
                                                        .chapters
                                                        .get_mut(ch_idx)
                                                        .and_then(|ch| ch.lessons.get_mut(l_idx))
                                                {
                                                    apply_blank_slate_transition(
                                                        lesson, true, false,
                                                    );
                                                    let slug = course.bundle.slug.clone();
                                                    this.mark_dirty(slug);
                                                    this.pending_toast = Some((
                                                        ToastKind::Success,
                                                        "Blank Slate enabled — kept current snapshot."
                                                            .into(),
                                                    ));
                                                }
                                                cx.notify();
                                            });
                                            window.close_dialog(cx);
                                        }),
                                ),
                        ),
                )
        });
    }

    pub(crate) fn select(&mut self, sel: Selection, cx: &mut Context<Self>) {
        self.flush_active_source_buffer(cx);
        if self.selection != Some(sel) {
            self.cancel_test_compile(false, cx);
        }
        self.selection = Some(sel);
        self.compile_output = None;
        self.compile_error_map.clear();
        self.preview_hovered_note = None;
        self.preview_pinned_note = None;
        self.note_editor = None;
        self.note_editor_error = None;
        self.notes_strip_open = false;
        self.more_menu_open = false;
        self.diff_selected_file = None;
        if let Selection::Lesson {
            course_idx,
            chapter_idx,
            lesson_idx,
        } = sel
        {
            self.active_edit_file = self
                .courses
                .get(course_idx)
                .and_then(|c| c.bundle.chapters.get(chapter_idx))
                .and_then(|ch| ch.lessons.get(lesson_idx))
                .map(|l| l.active_file.clone());
        } else {
            self.active_edit_file = None;
        }
        self.pending_input_load = true;
        cx.notify();
    }

    fn load_selection_into_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(sel) = self.selection else {
            return;
        };
        self.syncing_inputs = true;
        match sel {
            Selection::CourseSettings(c_idx) => {
                if let Some(c) = self.courses.get(c_idx) {
                    let b = &c.bundle;
                    let hex = c.accent_hex();
                    self.c_slug
                        .update(cx, |i, cx| i.set_value(b.slug.clone(), window, cx));
                    self.c_title
                        .update(cx, |i, cx| i.set_value(b.title.clone(), window, cx));
                    self.c_tagline
                        .update(cx, |i, cx| i.set_value(b.tagline.clone(), window, cx));
                    self.c_description
                        .update(cx, |i, cx| i.set_value(b.description.clone(), window, cx));
                    self.c_language
                        .update(cx, |i, cx| i.set_value(b.language.clone(), window, cx));
                    self.c_difficulty
                        .update(cx, |i, cx| i.set_value(b.difficulty.clone(), window, cx));
                    self.c_accent
                        .update(cx, |i, cx| i.set_value(hex, window, cx));
                    self.c_project_name.update(cx, |i, cx| {
                        i.set_value(
                            b.runner_config.project_name.clone().unwrap_or_default(),
                            window,
                            cx,
                        )
                    });
                    self.c_bin_name.update(cx, |i, cx| {
                        i.set_value(
                            b.runner_config.bin_name.clone().unwrap_or_default(),
                            window,
                            cx,
                        )
                    });
                    self.c_cargo_toml.update(cx, |e, cx| {
                        e.set_value(
                            b.runner_config.cargo_toml.clone().unwrap_or_default(),
                            window,
                            cx,
                        )
                    });
                }
            }
            Selection::Chapter {
                course_idx,
                chapter_idx,
            } => {
                if let Some(ch) = self
                    .courses
                    .get(course_idx)
                    .and_then(|c| c.bundle.chapters.get(chapter_idx))
                {
                    self.ch_number
                        .update(cx, |i, cx| i.set_value(ch.number.clone(), window, cx));
                    self.ch_title
                        .update(cx, |i, cx| i.set_value(ch.title.clone(), window, cx));
                }
            }
            Selection::Lesson {
                course_idx,
                chapter_idx,
                lesson_idx,
            } => {
                if let Some(lesson) = self
                    .courses
                    .get(course_idx)
                    .and_then(|c| c.bundle.chapters.get(chapter_idx))
                    .and_then(|ch| ch.lessons.get(lesson_idx))
                {
                    let resolved = lesson.resolved_files();
                    let target_file = self
                        .active_edit_file
                        .clone()
                        .filter(|p| resolved.contains_key(p))
                        .unwrap_or_else(|| lesson.active_file.clone());
                    let file_source = resolved
                        .get(&target_file)
                        .cloned()
                        .unwrap_or_else(|| lesson.source.clone());
                    self.active_edit_file = Some(target_file);

                    self.l_slug
                        .update(cx, |i, cx| i.set_value(lesson.id.clone(), window, cx));
                    self.l_number
                        .update(cx, |i, cx| i.set_value(lesson.number.clone(), window, cx));
                    self.l_title
                        .update(cx, |i, cx| i.set_value(lesson.title.clone(), window, cx));
                    self.l_subtitle
                        .update(cx, |i, cx| i.set_value(lesson.subtitle.clone(), window, cx));
                    self.l_lore
                        .update(cx, |i, cx| i.set_value(lesson.lore.clone(), window, cx));
                    self.load_source_into_editor(&file_source, window, cx);
                }
            }
        }
        if !matches!(sel, Selection::Lesson { .. }) {
            self.active_file_notes.borrow_mut().clear();
            self.sync_editor_note_decorations(cx);
        }
        self.syncing_inputs = false;
    }

    fn apply_inputs_to_model(&mut self, cx: &mut Context<Self>) {
        if self.syncing_inputs {
            return;
        }
        let Some(sel) = self.selection else {
            return;
        };
        let c_idx = sel.course_idx();
        if c_idx >= self.courses.len() {
            return;
        }

        match sel {
            Selection::CourseSettings(_) => {
                let slug = self.c_slug.read(cx).value().trim().to_string();
                let title = self.c_title.read(cx).value().to_string();
                let tagline = self.c_tagline.read(cx).value().to_string();
                let description = self.c_description.read(cx).value().to_string();
                let language = self.c_language.read(cx).value().to_string();
                let difficulty = self.c_difficulty.read(cx).value().to_string();
                let accent_raw = self.c_accent.read(cx).value().to_string();
                let proj = self.c_project_name.read(cx).value().trim().to_string();
                let bin = self.c_bin_name.read(cx).value().trim().to_string();
                let toml = self.c_cargo_toml.read(cx).value().to_string();

                let slug_taken = !slug.is_empty()
                    && self
                        .courses
                        .iter()
                        .enumerate()
                        .any(|(i, c)| i != c_idx && c.bundle.slug == slug);
                let old_slug = {
                    let course = &mut self.courses[c_idx];
                    if !slug.is_empty() && !slug_taken && course.bundle.slug != slug {
                        Some(std::mem::replace(&mut course.bundle.slug, slug))
                    } else {
                        None
                    }
                };
                if let Some(old_slug) = old_slug
                    && !self
                        .courses
                        .iter()
                        .enumerate()
                        .any(|(i, c)| i != c_idx && c.bundle.slug == old_slug)
                {
                    self.dirty_courses.remove(&old_slug);
                }
                let course = &mut self.courses[c_idx];
                course.bundle.title = title;
                course.bundle.tagline = tagline;
                course.bundle.description = description;
                course.bundle.language = language;
                course.bundle.difficulty = difficulty;
                course.bundle.accent_color =
                    parse_hex_color(&accent_raw, course.bundle.accent_color);
                course.bundle.runner_config.project_name =
                    if proj.is_empty() { None } else { Some(proj) };
                course.bundle.runner_config.bin_name =
                    if bin.is_empty() { None } else { Some(bin) };
                if toml.trim().is_empty() {
                    course.bundle.runner_config.cargo_toml = None;
                    course.bundle.runner_config.extra_files.remove("Cargo.toml");
                } else {
                    course.bundle.runner_config.cargo_toml = Some(toml.clone());
                    course
                        .bundle
                        .runner_config
                        .extra_files
                        .insert("Cargo.toml".to_string(), toml);
                }
            }
            Selection::Chapter { chapter_idx, .. } => {
                let number = self.ch_number.read(cx).value().trim().to_string();
                let title = self.ch_title.read(cx).value().to_string();
                if let Some(ch) = self.courses[c_idx].bundle.chapters.get_mut(chapter_idx) {
                    ch.number = number;
                    ch.title = title;
                }
            }
            Selection::Lesson {
                chapter_idx,
                lesson_idx,
                ..
            } => {
                let id = self.l_slug.read(cx).value().trim().to_string();
                let number = self.l_number.read(cx).value().trim().to_string();
                let title = self.l_title.read(cx).value().to_string();
                let subtitle = self.l_subtitle.read(cx).value().to_string();
                let lore = self.l_lore.read(cx).value().to_string();
                let clean_source = self.l_source.read(cx).value().to_string();
                let source =
                    embed_notes_into_source(&clean_source, &self.active_file_notes.borrow());
                let edit_file = self.active_edit_file.clone();

                if let Some(lesson) = self.courses[c_idx]
                    .bundle
                    .chapters
                    .get_mut(chapter_idx)
                    .and_then(|ch| ch.lessons.get_mut(lesson_idx))
                {
                    if !id.is_empty() {
                        lesson.id = id;
                    }
                    lesson.number = number;
                    lesson.title = title;
                    lesson.subtitle = subtitle;
                    lesson.lore = lore;
                    let target_key = edit_file.unwrap_or_else(|| lesson.active_file.clone());
                    flush_source_if_present(lesson, &target_key, &source);
                }
            }
        }

        let slug = self.courses[c_idx].bundle.slug.clone();
        self.mark_dirty(slug);
        cx.notify();
    }

    fn can_edit_source_shortcuts(&self) -> bool {
        matches!(self.selection, Some(Selection::Lesson { .. }))
            && (self.lesson_tab == LessonTab::Edit
                || (self.lesson_tab == LessonTab::Diff && self.diff_side_by_side_edit))
    }

    fn toggle_static_on_source_cursor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_edit_source_shortcuts() {
            return;
        }
        let (pos, full) = self.l_source.read_with(cx, |editor, _| {
            (editor.cursor_position(), editor.value().to_string())
        });
        let mut notes = self.active_file_notes.borrow().clone();
        let Some(updated) =
            toggle_static_in_source_with_notes(&full, pos.line as usize, &mut notes)
        else {
            return;
        };
        *self.active_file_notes.borrow_mut() = notes;
        self.suppress_note_edit_tracking = true;
        self.l_source.update(cx, |editor, cx| {
            editor.replace_all(updated, window, cx);
            editor.set_cursor_position(pos, window, cx);
        });
        self.suppress_note_edit_tracking = false;
        self.note_editor = None;
        self.note_editor_error = None;
        self.sync_editor_note_decorations(cx);
        self.apply_inputs_to_model(cx);
    }

    fn toggle_skip_on_source_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_edit_source_shortcuts() {
            return;
        }
        let (full, range) = self.l_source.read_with(cx, |editor, _| {
            (editor.value().to_string(), editor.selected_range())
        });
        let mut notes = self.active_file_notes.borrow().clone();
        let Some((updated, new_sel)) = toggle_skip_in_source_with_notes(&full, range, &mut notes)
        else {
            window.push_notification(
                Notification::info(
                    "Highlight any code in Source Code, then press ⌃K to mark it skippable.",
                ),
                cx,
            );
            return;
        };
        *self.active_file_notes.borrow_mut() = notes;
        self.suppress_note_edit_tracking = true;
        self.l_source.update(cx, |editor, cx| {
            editor.replace_all(updated, window, cx);
            editor.set_selected_range(new_sel, cx);
        });
        self.suppress_note_edit_tracking = false;
        self.note_editor = None;
        self.note_editor_error = None;
        self.sync_editor_note_decorations(cx);
        self.apply_inputs_to_model(cx);
    }

    fn mark_dirty(&mut self, slug: String) {
        self.edit_revision = self.edit_revision.wrapping_add(1);
        self.dirty_courses.insert(slug);
    }

    pub(crate) fn add_course(&mut self, cx: &mut Context<Self>) {
        let mut n = self.courses.len() + 1;
        let mut slug = format!("new-course-{n}");
        while self.courses.iter().any(|c| c.bundle.slug == slug) {
            n += 1;
            slug = format!("new-course-{n}");
        }
        let draft = AdminCourse::new_draft(slug.clone());
        self.courses.push(draft);
        let idx = self.courses.len() - 1;
        self.expanded_courses.insert(idx);
        self.mark_dirty(slug);
        self.select(Selection::CourseSettings(idx), cx);
    }

    pub(crate) fn delete_course_at(&mut self, c_idx: usize, cx: &mut Context<Self>) {
        let Some(course) = self.courses.get(c_idx).cloned() else {
            return;
        };
        self.cancel_test_compile(false, cx);
        let slug = course.bundle.slug.clone();
        let disk_slug = course.local_file_slug.clone();
        let has_remote = course.remote_id.is_some();
        self.courses.remove(c_idx);
        self.expanded_courses = self
            .expanded_courses
            .iter()
            .filter_map(|&idx| {
                if idx == c_idx {
                    None
                } else if idx > c_idx {
                    Some(idx - 1)
                } else {
                    Some(idx)
                }
            })
            .collect();
        self.dirty_courses.remove(&slug);
        self.compile_output = None;
        self.preview_hovered_note = None;
        self.preview_pinned_note = None;
        self.note_editor = None;
        self.note_editor_error = None;
        self.notes_strip_open = false;
        self.more_menu_open = false;
        self.selection = if self.courses.is_empty() {
            None
        } else {
            Some(Selection::CourseSettings(0))
        };
        self.pending_input_load = true;

        let mode = self.mode();
        if (mode == StudioMode::Contributor && disk_slug.is_none())
            || (mode == StudioMode::Admin && !has_remote)
        {
            self.status_banner = None;
            self.pending_toast = Some((
                ToastKind::Success,
                format!("Removed unsaved draft '{slug}'.").into(),
            ));
            cx.notify();
            return;
        }

        let target_label = disk_slug.clone().unwrap_or_else(|| slug.clone());
        self.status_banner = Some((
            true,
            match mode {
                StudioMode::Admin => format!("Deleting '{slug}' from Supabase...").into(),
                StudioMode::Contributor => {
                    format!("Deleting courses/{target_label}.json...").into()
                }
            },
        ));
        cx.notify();

        let task_auth_gen = self.auth_generation;
        let auth_opt = self.admin_auth.clone();
        let ws = self.workspace_root.clone();

        cx.spawn(async move |this, cx| {
            let (updated_auth, res) = cx
                .background_spawn(async move {
                    if let Some(mut auth) = auth_opt {
                        let res = delete_course(&mut auth, &course);
                        (Some(auth), res)
                    } else {
                        let res = delete_local_course(&ws, &course);
                        (None, res)
                    }
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                if let Some(auth) = updated_auth
                    && view.auth_generation == task_auth_gen
                    && view.admin_auth.is_some()
                {
                    view.admin_auth = Some(auth);
                }
                match res {
                    Ok(()) => {
                        view.status_banner = None;
                        view.pending_toast = Some((
                            ToastKind::Success,
                            match mode {
                                StudioMode::Admin => {
                                    format!("Deleted '{slug}' from Supabase.").into()
                                }
                                StudioMode::Contributor => {
                                    format!("Deleted local courses/{target_label}.json.").into()
                                }
                            },
                        ));
                    }
                    Err(err) => {
                        let msg: SharedString = err.into();
                        view.status_banner = Some((false, msg.clone()));
                        view.pending_toast = Some((ToastKind::Error, msg));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn add_chapter(&mut self, c_idx: usize, cx: &mut Context<Self>) {
        let Some(course) = self.courses.get_mut(c_idx) else {
            return;
        };
        let mut next_num = course.bundle.chapters.len() + 1;
        while course
            .bundle
            .chapters
            .iter()
            .any(|ch| ch.number == format!("{next_num:02}"))
        {
            next_num += 1;
        }
        course.bundle.chapters.push(ChapterData {
            number: format!("{next_num:02}"),
            title: format!("Chapter {next_num}"),
            lessons: Vec::new(),
        });
        let ch_idx = course.bundle.chapters.len() - 1;
        let slug = course.bundle.slug.clone();
        self.mark_dirty(slug);
        self.select(
            Selection::Chapter {
                course_idx: c_idx,
                chapter_idx: ch_idx,
            },
            cx,
        );
    }

    pub(crate) fn delete_chapter(&mut self, c_idx: usize, ch_idx: usize, cx: &mut Context<Self>) {
        self.flush_active_source_buffer(cx);
        let Some(course) = self.courses.get_mut(c_idx) else {
            return;
        };
        if ch_idx < course.bundle.chapters.len() {
            course.bundle.chapters.remove(ch_idx);
            let slug = course.bundle.slug.clone();
            self.mark_dirty(slug);
            self.selection = None;
            self.active_edit_file = None;
            self.diff_selected_file = None;
            self.select(Selection::CourseSettings(c_idx), cx);
        }
    }

    pub(crate) fn reorder_chapter(
        &mut self,
        drag_course_idx: usize,
        target_course_idx: usize,
        from: usize,
        to: usize,
        cx: &mut Context<Self>,
    ) {
        if drag_course_idx != target_course_idx {
            return;
        }
        self.flush_active_source_buffer(cx);
        let Some(course) = self.courses.get_mut(target_course_idx) else {
            return;
        };
        let before_parents = inheritance_parent_snapshot(&course.bundle.chapters);
        let (changed, next_sel) = reorder_chapter_in_course(
            &mut course.bundle.chapters,
            target_course_idx,
            from,
            to,
            self.selection,
        );
        if !changed {
            return;
        }
        let after_parents = inheritance_parent_snapshot(&course.bundle.chapters);
        let changed_lineage = before_parents != after_parents;
        let slug = course.bundle.slug.clone();
        if self.selection != next_sel && self.compile_running {
            self.cancel_test_compile(false, cx);
            self.compile_output = None;
            self.compile_error_map.clear();
        }
        self.selection = next_sel;
        self.mark_dirty(slug);
        if changed_lineage {
            self.pending_toast = Some((
                ToastKind::Warning,
                "Reordering changed inherited parent lessons — review diffs or toggle Blank Slate."
                    .into(),
            ));
        }
        cx.notify();
    }

    pub(crate) fn add_lesson(&mut self, c_idx: usize, ch_idx: usize, cx: &mut Context<Self>) {
        self.flush_active_source_buffer(cx);
        let Some(course) = self.courses.get_mut(c_idx) else {
            return;
        };
        if ch_idx >= course.bundle.chapters.len() {
            return;
        }
        let new_lesson = create_inherited_lesson(&course.bundle.chapters, ch_idx);
        let chapter = &mut course.bundle.chapters[ch_idx];
        chapter.lessons.push(new_lesson);
        let lesson_idx = chapter.lessons.len() - 1;
        let slug = course.bundle.slug.clone();
        self.mark_dirty(slug);
        self.select(
            Selection::Lesson {
                course_idx: c_idx,
                chapter_idx: ch_idx,
                lesson_idx,
            },
            cx,
        );
    }

    pub(crate) fn delete_lesson(
        &mut self,
        c_idx: usize,
        ch_idx: usize,
        lesson_idx: usize,
        cx: &mut Context<Self>,
    ) {
        self.flush_active_source_buffer(cx);
        let Some(course) = self.courses.get_mut(c_idx) else {
            return;
        };
        if let Some(chapter) = course.bundle.chapters.get_mut(ch_idx)
            && lesson_idx < chapter.lessons.len()
        {
            chapter.lessons.remove(lesson_idx);
            let slug = course.bundle.slug.clone();
            self.mark_dirty(slug);
            self.selection = None;
            self.active_edit_file = None;
            self.diff_selected_file = None;
            self.select(
                Selection::Chapter {
                    course_idx: c_idx,
                    chapter_idx: ch_idx,
                },
                cx,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn move_lesson(
        &mut self,
        drag_course_idx: usize,
        drag_chapter_idx: usize,
        drag_lesson_idx: usize,
        target_course_idx: usize,
        target_chapter_idx: usize,
        target_lesson_idx: Option<usize>,
        cx: &mut Context<Self>,
    ) {
        if drag_course_idx != target_course_idx {
            return;
        }
        self.flush_active_source_buffer(cx);
        let Some(course) = self.courses.get_mut(target_course_idx) else {
            return;
        };
        let before_parents = inheritance_parent_snapshot(&course.bundle.chapters);
        let (changed, next_sel) = move_lesson_in_course(
            &mut course.bundle.chapters,
            target_course_idx,
            drag_chapter_idx,
            drag_lesson_idx,
            target_chapter_idx,
            target_lesson_idx,
            self.selection,
        );
        if !changed {
            return;
        }
        let after_parents = inheritance_parent_snapshot(&course.bundle.chapters);
        let changed_lineage = before_parents != after_parents;
        let slug = course.bundle.slug.clone();
        if self.selection != next_sel && self.compile_running {
            self.cancel_test_compile(false, cx);
            self.compile_output = None;
            self.compile_error_map.clear();
        }
        self.selection = next_sel;
        self.mark_dirty(slug);
        if changed_lineage {
            self.pending_toast = Some((
                ToastKind::Warning,
                "Lesson reorder changed an inherited parent — review diffs or toggle Blank Slate."
                    .into(),
            ));
        }
        cx.notify();
    }

    pub(crate) fn confirm_delete_course(
        &mut self,
        c_idx: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((slug, title, disk_slug, has_remote)) = self.courses.get(c_idx).map(|c| {
            (
                c.bundle.slug.clone(),
                c.bundle.title.clone(),
                c.local_file_slug.clone(),
                c.remote_id.is_some(),
            )
        }) else {
            return;
        };
        let desc = match self.mode() {
            StudioMode::Admin => {
                if has_remote {
                    "This removes the course from Supabase and cannot be undone.".to_string()
                } else {
                    "This removes this unsaved draft course from Studio.".to_string()
                }
            }
            StudioMode::Contributor => match disk_slug {
                Some(ds) => {
                    format!("This deletes the local courses/{ds}.json file in your workspace.")
                }
                None => "This removes this unsaved draft course from Studio.".to_string(),
            },
        };
        let entity = cx.entity().downgrade();
        window.open_alert_dialog(cx, move |alert, _, _| {
            let entity = entity.clone();
            let slug = slug.clone();
            let desc = desc.clone();
            alert
                .confirm()
                .title(format!("Delete course \"{title}\"?"))
                .description(desc)
                .on_ok(move |_, _, cx| {
                    let _ = entity.update(cx, |this, cx| {
                        if let Some(idx) = this.courses.iter().position(|c| c.bundle.slug == slug) {
                            this.delete_course_at(idx, cx);
                        }
                    });
                    true
                })
        });
    }

    pub(crate) fn confirm_delete_chapter(
        &mut self,
        c_idx: usize,
        ch_idx: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((course_slug, chapter_num, chapter_title)) =
            self.courses.get(c_idx).and_then(|c| {
                c.bundle
                    .chapters
                    .get(ch_idx)
                    .map(|ch| (c.bundle.slug.clone(), ch.number.clone(), ch.title.clone()))
            })
        else {
            return;
        };
        let label = format!("C{chapter_num} · {chapter_title}");
        let entity = cx.entity().downgrade();
        window.open_alert_dialog(cx, move |alert, _, _| {
            let entity = entity.clone();
            let course_slug = course_slug.clone();
            let chapter_num = chapter_num.clone();
            let chapter_title = chapter_title.clone();
            alert
                .confirm()
                .title(format!("Delete chapter \"{label}\"?"))
                .description("All lessons inside this chapter will be removed.")
                .on_ok(move |_, _, cx| {
                    let _ = entity.update(cx, |this, cx| {
                        if let Some(ci) = this
                            .courses
                            .iter()
                            .position(|c| c.bundle.slug == course_slug)
                            && let Some(chi) =
                                this.courses[ci].bundle.chapters.iter().position(|ch| {
                                    ch.number == chapter_num && ch.title == chapter_title
                                })
                        {
                            this.delete_chapter(ci, chi, cx);
                        }
                    });
                    true
                })
        });
    }

    pub(crate) fn confirm_delete_lesson(
        &mut self,
        c_idx: usize,
        ch_idx: usize,
        lesson_idx: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((course_slug, chapter_num, lesson_id, label)) =
            self.courses.get(c_idx).and_then(|c| {
                let chapter = c.bundle.chapters.get(ch_idx)?;
                let lesson = chapter.lessons.get(lesson_idx)?;
                Some((
                    c.bundle.slug.clone(),
                    chapter.number.clone(),
                    lesson.id.clone(),
                    format!("L{} · {}", lesson.number, lesson.title),
                ))
            })
        else {
            return;
        };
        let entity = cx.entity().downgrade();
        window.open_alert_dialog(cx, move |alert, _, _| {
            let entity = entity.clone();
            let course_slug = course_slug.clone();
            let chapter_num = chapter_num.clone();
            let lesson_id = lesson_id.clone();
            alert
                .confirm()
                .title(format!("Delete lesson \"{label}\"?"))
                .description("This removes the lesson from the current chapter.")
                .on_ok(move |_, _, cx| {
                    let _ = entity.update(cx, |this, cx| {
                        if let Some(ci) = this
                            .courses
                            .iter()
                            .position(|c| c.bundle.slug == course_slug)
                            && let Some(chi) = this.courses[ci]
                                .bundle
                                .chapters
                                .iter()
                                .position(|ch| ch.number == chapter_num)
                            && let Some(li) = this.courses[ci].bundle.chapters[chi]
                                .lessons
                                .iter()
                                .position(|l| l.id == lesson_id)
                        {
                            this.delete_lesson(ci, chi, li, cx);
                        }
                    });
                    true
                })
        });
    }

    fn validate_selected_course(&mut self, cx: &mut Context<Self>) {
        self.flush_active_source_buffer(cx);
        let Some(sel) = self.selection else {
            return;
        };
        let Some(course) = self.courses.get(sel.course_idx()) else {
            return;
        };
        let errors = validate_course_all(course);
        if errors.is_empty() {
            self.status_banner = None;
            self.pending_toast = Some((ToastKind::Success, "Course valid — 0 issues".into()));
        } else {
            let count = errors.len();
            let detail = format!(
                "Validation failed ({count} issue(s)):\n• {}",
                errors.join("\n• ")
            );
            self.status_banner = Some((false, detail.into()));
            self.pending_toast = Some((
                ToastKind::Error,
                format!("Validation failed with {count} issue(s) — see banner above.").into(),
            ));
        }
        cx.notify();
    }

    fn save_selected_course(&mut self, cx: &mut Context<Self>) {
        if self.saving {
            return;
        }
        self.flush_active_source_buffer(cx);
        let Some(sel) = self.selection else {
            return;
        };
        let c_idx = sel.course_idx();
        let Some(course) = self.courses.get(c_idx).cloned() else {
            return;
        };
        let slug = course.bundle.slug.clone();
        let local_id = course.local_id;
        let save_rev = self.edit_revision;

        let Some(mut auth) = self.admin_auth.clone() else {
            if let Err(err) = validate_course(&course) {
                let msg: SharedString = err.into();
                self.status_banner = Some((false, msg.clone()));
                self.pending_toast = Some((ToastKind::Error, msg));
                cx.notify();
                return;
            }
            match save_local_course(&self.workspace_root, &course) {
                Ok(path) => {
                    if let Some(c) = self.courses.iter_mut().find(|c| c.local_id == local_id) {
                        c.local_file_slug = Some(slug.clone());
                    }
                    self.dirty_courses.remove(&slug);
                    self.status_banner = None;
                    self.pending_toast = Some((
                        ToastKind::Success,
                        format!("Saved {} — ready to Propose PR!", path.display()).into(),
                    ));
                }
                Err(err) => {
                    let msg: SharedString = err.into();
                    self.status_banner = Some((false, msg.clone()));
                    self.pending_toast = Some((ToastKind::Error, msg));
                }
            }
            cx.notify();
            return;
        };

        let task_auth_gen = self.auth_generation;
        self.saving = true;
        self.status_banner = Some((true, format!("Saving '{slug}' to Supabase...").into()));
        cx.notify();

        cx.spawn(async move |this, cx| {
            let (updated_auth, res) = cx
                .background_spawn(async move {
                    let res = save_course(&mut auth, &course);
                    (auth, res)
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                view.saving = false;
                if view.auth_generation == task_auth_gen && view.admin_auth.is_some() {
                    view.admin_auth = Some(updated_auth);
                }
                match res {
                    Ok(remote_id) => {
                        if let Some(c) = view.courses.iter_mut().find(|c| c.local_id == local_id) {
                            c.remote_id = Some(remote_id);
                        }
                        if view.edit_revision == save_rev {
                            view.dirty_courses.remove(&slug);
                        }
                        view.status_banner = None;
                        view.pending_toast = Some((
                            ToastKind::Success,
                            format!("Saved '{slug}' to Supabase!").into(),
                        ));
                    }
                    Err(err) => {
                        let msg: SharedString = err.into();
                        view.status_banner = Some((false, msg.clone()));
                        view.pending_toast = Some((ToastKind::Error, msg));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn sync_selected_to_repo(&mut self, cx: &mut Context<Self>) {
        self.flush_active_source_buffer(cx);
        let Some(sel) = self.selection else {
            return;
        };
        let c_idx = sel.course_idx();
        let Some(course) = self.courses.get(c_idx) else {
            return;
        };
        if let Err(err) = validate_course(course) {
            let msg: SharedString = err.into();
            self.status_banner = Some((false, msg.clone()));
            self.pending_toast = Some((ToastKind::Error, msg));
            cx.notify();
            return;
        }
        let slug = course.bundle.slug.clone();
        match save_local_course(&self.workspace_root, course) {
            Ok(path) => {
                if let Some(c) = self.courses.get_mut(c_idx) {
                    c.local_file_slug = Some(slug);
                }
                self.status_banner = None;
                self.pending_toast = Some((
                    ToastKind::Success,
                    format!("Wrote {}", path.display()).into(),
                ));
            }
            Err(err) => {
                let msg: SharedString = err.into();
                self.status_banner = Some((false, msg.clone()));
                self.pending_toast = Some((ToastKind::Error, msg));
            }
        }
        cx.notify();
    }

    fn start_create_pr(&mut self, course: AdminCourse, cx: &mut Context<Self>) {
        if self.pr_creating {
            return;
        }
        let slug = course.bundle.slug.clone();
        let local_id = course.local_id;
        let save_rev = self.edit_revision;
        let ws = self.workspace_root.clone();
        self.pr_creating = true;
        self.status_banner = Some((
            true,
            format!("Creating GitHub Pull Request for '{slug}'...").into(),
        ));
        cx.notify();

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move { create_course_pr(&ws, &course) })
                .await;
            let _ = this.update(cx, |view, cx| {
                view.pr_creating = false;
                match res {
                    Ok(outcome) => {
                        if let Some(c) = view.courses.iter_mut().find(|c| c.local_id == local_id) {
                            c.local_file_slug = Some(slug.clone());
                        }
                        if view.edit_revision == save_rev {
                            view.dirty_courses.remove(&slug);
                        }
                        let verb = if outcome.updated_existing {
                            "Updated PR"
                        } else {
                            "Created PR"
                        };
                        let msg: SharedString =
                            format!("{verb} ({}): {}", outcome.branch, outcome.url).into();
                        view.status_banner = Some((true, msg.clone()));
                        view.pending_toast = Some((ToastKind::Success, msg));
                    }
                    Err(err) => {
                        let msg: SharedString = err.into();
                        view.status_banner = Some((false, msg.clone()));
                        view.pending_toast = Some((ToastKind::Error, msg));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn prepare_pr_dialog(&mut self, cx: &mut Context<Self>) {
        if self.pr_creating {
            return;
        }
        self.flush_active_source_buffer(cx);
        let Some(sel) = self.selection else {
            return;
        };
        let c_idx = sel.course_idx();
        let Some(course) = self.courses.get(c_idx).cloned() else {
            return;
        };
        if let Err(err) = validate_course(&course) {
            let msg: SharedString = err.into();
            self.status_banner = Some((false, msg.clone()));
            self.pending_toast = Some((ToastKind::Error, msg));
            cx.notify();
            return;
        }
        self.pr_creating = true;
        cx.notify();

        let ws = self.workspace_root.clone();
        let pr_course = course;
        cx.spawn(async move |this, cx| {
            let (in_git, has_gh) = cx
                .background_spawn(async move {
                    let in_git = is_git_repo(&ws);
                    let has_gh = in_git && detect_gh_cli();
                    (in_git, has_gh)
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                view.pr_creating = false;
                view.pending_pr_dialog = Some((pr_course, in_git, has_gh));
                cx.notify();
            });
        })
        .detach();
    }

    fn show_pr_dialog(
        &self,
        course: AdminCourse,
        in_git: bool,
        has_gh: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let instructions: SharedString = manual_pr_instructions(
            &self.workspace_root,
            &course.bundle.slug,
            &course.bundle.title,
        )
        .into();
        let title_str = course.bundle.title.clone();
        let entity = cx.entity().downgrade();

        window.open_dialog(cx, move |dialog, _, _| {
            let instructions_copy = instructions.clone();
            let instructions_view = instructions.clone();
            let course_for_pr = course.clone();
            let entity_pr = entity.clone();
            let entity_export = entity.clone();

            dialog
                .title(format!("Propose \"{title_str}\" via Pull Request"))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(palette::TEXT_MUTED))
                                .child(if in_git && has_gh {
                                    "Saved to courses/. Click 'Push & Create PR (gh)' to create a branch, commit, push to your fork, and open a PR with GitHub CLI — or copy the git commands below:"
                                } else if in_git {
                                    "Saved to courses/. GitHub CLI (`gh`) is not authenticated, so run these commands to open your Pull Request:"
                                } else {
                                    "Saved to your workspace. This folder is not a Git repository, so follow these steps to submit your course JSON:"
                                }),
                        )
                        .child(
                            div()
                                .p_3()
                                .rounded_lg()
                                .bg(rgb(0x090b0f))
                                .border_1()
                                .border_color(rgb(palette::BORDER_SUBTLE))
                                .font_family("JetBrainsMono Nerd Font")
                                .text_xs()
                                .text_color(rgb(palette::TEXT_TYPED))
                                .child(instructions_view),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .child(
                                    Clipboard::new("st-copy-pr-cmds")
                                        .value(instructions_copy)
                                        .label(if in_git {
                                            "Copy Git Commands"
                                        } else {
                                            "Copy Instructions"
                                        }),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap_2()
                                        .when(!in_git, |row| {
                                            row.child(
                                                Button::new("st-pr-export-btn")
                                                    .secondary()
                                                    .small()
                                                    .icon(IconName::FileText)
                                                    .label("Export JSON")
                                                    .on_click(move |_, _, cx| {
                                                        let _ = entity_export.update(
                                                            cx,
                                                            |this, cx| {
                                                                this.export_selected_json(cx);
                                                            },
                                                        );
                                                    }),
                                            )
                                        })
                                        .when(in_git && has_gh, |row| {
                                            row.child(
                                                Button::new("st-auto-pr-btn")
                                                    .success()
                                                    .small()
                                                    .icon(IconName::ExternalLink)
                                                    .label("Push & Create PR (gh)")
                                                    .on_click(move |_, window, cx| {
                                                        window.close_dialog(cx);
                                                        let _ = entity_pr.update(cx, |this, cx| {
                                                            this.start_create_pr(
                                                                course_for_pr.clone(),
                                                                cx,
                                                            );
                                                        });
                                                    }),
                                            )
                                        }),
                                ),
                        ),
                )
        });
    }

    fn bump_selected_version(&mut self, cx: &mut Context<Self>) {
        let Some(sel) = self.selection else {
            return;
        };
        let c_idx = sel.course_idx();
        if let Some(course) = self.courses.get_mut(c_idx) {
            course.bundle.version += 1;
            let v = course.bundle.version;
            let slug = course.bundle.slug.clone();
            self.mark_dirty(slug);
            self.pending_toast = Some((
                ToastKind::Success,
                format!("Bumped version to v{v}. Click Save to persist update.").into(),
            ));
            cx.notify();
        }
    }

    fn export_selected_json(&mut self, cx: &mut Context<Self>) {
        self.flush_active_source_buffer(cx);
        let Some(sel) = self.selection else {
            return;
        };
        let Some(course) = self.courses.get(sel.course_idx()) else {
            return;
        };
        let dest = courses_dir_for(&self.workspace_root);
        match export_course_json(course, &dest) {
            Ok(path) => {
                self.pending_toast = Some((
                    ToastKind::Success,
                    format!("Exported {}", path.display()).into(),
                ));
            }
            Err(err) => {
                let msg: SharedString = err.into();
                self.status_banner = Some((false, msg.clone()));
                self.pending_toast = Some((ToastKind::Error, msg));
            }
        }
        cx.notify();
    }

    pub(crate) fn cancel_test_compile(&mut self, show_notice: bool, cx: &mut Context<Self>) {
        if let Some(flag) = self.compile_cancel.take() {
            flag.store(true, Ordering::Relaxed);
        }
        self.compile_task = None;
        self.compile_generation = self.compile_generation.wrapping_add(1);
        if self.compile_running {
            self.compile_running = false;
            if show_notice {
                self.compile_output = Some((false, "Compilation cancelled.".into()));
            }
            cx.notify();
        }
    }

    pub(crate) fn run_test_compile(
        &mut self,
        c_idx: usize,
        ch_idx: usize,
        lesson_idx: usize,
        cx: &mut Context<Self>,
    ) {
        self.flush_active_source_buffer(cx);
        self.cancel_test_compile(false, cx);

        let Some(course) = self.courses.get(c_idx) else {
            return;
        };
        let Some(lesson) = course
            .bundle
            .chapters
            .get(ch_idx)
            .and_then(|ch| ch.lessons.get(lesson_idx))
        else {
            return;
        };

        let slug = course.bundle.slug.clone();
        let runner_kind = course.bundle.runner_kind;
        let runner_config = course.bundle.runner_config.clone();
        let lesson_title = lesson.title.clone();
        let clean_files: BTreeMap<String, String> = lesson
            .resolved_files()
            .into_iter()
            .map(|(path, src)| (path, strip_source_annotations(&src)))
            .collect();
        let is_bin = clean_files.contains_key("src/main.rs")
            || clean_files.values().any(|s| s.contains("fn main("));

        let cancel_flag = Arc::new(AtomicBool::new(false));
        let cancel_bg = Arc::clone(&cancel_flag);
        self.compile_cancel = Some(cancel_flag);
        self.compile_generation = self.compile_generation.wrapping_add(1);
        let compile_gen = self.compile_generation;
        self.compile_running = true;
        self.compile_error_map.clear();
        self.compile_output = Some((true, "Running cargo check/run...".into()));
        cx.notify();

        let task = cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move {
                    run_course_check_files(
                        &slug,
                        runner_kind,
                        &runner_config,
                        &clean_files,
                        is_bin,
                        &lesson_title,
                        cancel_bg,
                    )
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                if view.compile_generation != compile_gen {
                    return;
                }
                view.compile_running = false;
                view.compile_cancel = None;
                view.compile_task = None;
                let still_selected = view.selection
                    == Some(Selection::Lesson {
                        course_idx: c_idx,
                        chapter_idx: ch_idx,
                        lesson_idx,
                    });
                if still_selected {
                    if res.cancelled {
                        view.compile_output = Some((false, "Compilation cancelled.".into()));
                        view.compile_error_map.clear();
                    } else {
                        view.compile_output = Some((res.ok, res.output.into()));
                        view.compile_error_map = res.error_map;
                    }
                }
                cx.notify();
            });
        });
        self.compile_task = Some(task);
    }

    fn load_note_into_editor(
        &mut self,
        draft: NoteEditorDraft,
        note: &TokenNote,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let title = note.title.clone().unwrap_or_default();
        let body = note.body.clone();
        self.note_title_input
            .update(cx, |i, cx| i.set_value(title, window, cx));
        self.note_body_input
            .update(cx, |i, cx| i.set_value(body, window, cx));
        self.note_accent = note.accent;
        self.note_editor = Some(draft);
        self.note_editor_error = None;
        self.sync_editor_note_decorations(cx);
        self.note_body_input.update(cx, |i, cx| i.focus(window, cx));
        cx.notify();
    }

    fn open_note_editor_from_source(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(self.selection, Some(Selection::Lesson { .. }))
            || self.lesson_tab != LessonTab::Edit
        {
            return;
        }
        let (clean, range) = self.l_source.read_with(cx, |editor, _| {
            (editor.value().to_string(), editor.selected_range())
        });
        let notes = self.active_file_notes.borrow();
        match resolve_clean_note_target(&clean, &notes, range) {
            Ok((draft, note)) => {
                drop(notes);
                self.load_note_into_editor(draft, &note, window, cx);
            }
            Err(msg) => {
                window.push_notification(Notification::info(msg), cx);
            }
        }
    }

    fn open_note_editor_from_pill(
        &mut self,
        idx: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(item) = self.active_file_notes.borrow().get(idx).cloned() else {
            return;
        };
        let clean = self.l_source.read(cx).value().to_string();
        if item.range.end > clean.len()
            || !clean.is_char_boundary(item.range.start)
            || !clean.is_char_boundary(item.range.end)
        {
            return;
        }
        let target_preview = clean[item.range.clone()]
            .replace(SKIP_OPEN, "")
            .replace(SKIP_CLOSE, "");
        self.l_source.update(cx, |editor, cx| {
            editor.set_selected_range(item.range.clone(), cx);
        });
        let draft = NoteEditorDraft {
            range: item.range,
            target_preview,
            is_existing: true,
        };
        self.load_note_into_editor(draft, &item.note, window, cx);
    }

    fn save_note_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(draft) = self.note_editor.clone() else {
            return;
        };
        let title_raw = self.note_title_input.read(cx).value().trim().to_string();
        let body = self.note_body_input.read(cx).value().trim().to_string();
        if body.is_empty() {
            self.note_editor_error = Some("Comment cannot be empty.".into());
            cx.notify();
            return;
        }
        let note = TokenNote {
            title: (!title_raw.is_empty()).then_some(title_raw),
            body,
            accent: self.note_accent,
        };
        let clean = self.l_source.read(cx).value().to_string();
        if draft.range.start >= draft.range.end
            || draft.range.end > clean.len()
            || !clean.is_char_boundary(draft.range.start)
            || !clean.is_char_boundary(draft.range.end)
        {
            self.note_editor_error = Some("Target code range is no longer valid.".into());
            cx.notify();
            return;
        }
        {
            let mut notes = self.active_file_notes.borrow_mut();
            if draft.is_existing {
                if let Some(existing) = notes.iter_mut().find(|n| n.range == draft.range) {
                    existing.note = note;
                } else {
                    notes.push(AnchoredNote {
                        range: draft.range.clone(),
                        note,
                    });
                }
            } else {
                if notes
                    .iter()
                    .any(|n| draft.range.start < n.range.end && draft.range.end > n.range.start)
                {
                    self.note_editor_error = Some("Selection overlaps an existing note.".into());
                    cx.notify();
                    return;
                }
                notes.push(AnchoredNote {
                    range: draft.range.clone(),
                    note,
                });
            }
            notes.sort_by_key(|n| (n.range.start, n.range.end));
        }
        self.note_editor = None;
        self.note_editor_error = None;
        self.sync_editor_note_decorations(cx);
        self.apply_inputs_to_model(cx);
        self.l_source.update(cx, |editor, cx| {
            editor.set_selected_range(draft.range, cx);
            editor.focus(window, cx);
        });
        cx.notify();
    }

    fn remove_note_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(draft) = self.note_editor.clone() else {
            return;
        };
        self.active_file_notes
            .borrow_mut()
            .retain(|n| n.range != draft.range);
        self.note_editor = None;
        self.note_editor_error = None;
        self.sync_editor_note_decorations(cx);
        self.apply_inputs_to_model(cx);
        self.l_source.update(cx, |editor, cx| {
            editor.set_selected_range(draft.range, cx);
            editor.focus(window, cx);
        });
        cx.notify();
    }

    fn cancel_note_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.note_editor = None;
        self.note_editor_error = None;
        self.sync_editor_note_decorations(cx);
        self.l_source
            .update(cx, |editor, cx| editor.focus(window, cx));
        cx.notify();
    }

    fn render_notes_strip(
        &self,
        notes: &[AnchoredNote],
        clean_source: &str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active_range = self.note_editor.as_ref().map(|d| d.range.clone());

        let pills: Vec<gpui::AnyElement> = notes
            .iter()
            .enumerate()
            .map(|(idx, item)| {
                let accent = item.note.accent.unwrap_or(palette::ACCENT_CYAN);
                let is_editing = active_range.as_ref().is_some_and(|r| *r == item.range);
                let title_label = item
                    .note
                    .title
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty());
                let raw_target = if item.range.end <= clean_source.len()
                    && clean_source.is_char_boundary(item.range.start)
                    && clean_source.is_char_boundary(item.range.end)
                {
                    clean_source[item.range.clone()]
                        .replace(SKIP_OPEN, "")
                        .replace(SKIP_CLOSE, "")
                } else {
                    String::new()
                };
                let preview = if raw_target.chars().count() > 24 {
                    let truncated: String = raw_target.chars().take(23).collect();
                    format!("{truncated}…")
                } else {
                    raw_target
                };
                let label = match title_label {
                    Some(t) => format!("{t} · {preview}"),
                    None => preview,
                };
                let pill_id: SharedString = format!("st-note-pill-{idx}").into();
                let halo = ((accent & 0x00ff_ffff) << 8) | 0x38;
                let active_bg = ((accent & 0x00ff_ffff) << 8) | 0x1e;

                div()
                    .id(pill_id)
                    .px_2()
                    .py_0p5()
                    .rounded_md()
                    .cursor_pointer()
                    .bg(if is_editing {
                        rgba(active_bg)
                    } else {
                        rgb(0x111622)
                    })
                    .border_1()
                    .border_color(rgb(if is_editing {
                        accent
                    } else {
                        palette::BORDER_SUBTLE
                    }))
                    .hover(|s| s.border_color(rgb(accent)))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_note_editor_from_pill(idx, window, cx);
                    }))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_1p5()
                    .child(
                        div()
                            .w(px(7.0))
                            .h(px(7.0))
                            .rounded_full()
                            .bg(rgba(halo))
                            .flex()
                            .items_center()
                            .justify_center()
                            .flex_shrink_0()
                            .child(div().w(px(4.0)).h(px(4.0)).rounded_full().bg(rgb(accent))),
                    )
                    .child(
                        div()
                            .font_family("JetBrainsMono Nerd Font")
                            .text_xs()
                            .text_color(rgb(if is_editing {
                                palette::TEXT_TYPED
                            } else {
                                palette::TEXT_MUTED
                            }))
                            .child(label),
                    )
                    .into_any_element()
            })
            .collect();

        div()
            .flex_shrink_0()
            .px_2()
            .py_1()
            .rounded_md()
            .bg(rgb(0x0c1018))
            .border_1()
            .border_color(rgb(palette::BORDER_SUBTLE))
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap_1p5()
            .children(pills)
    }

    fn render_note_editor_card(
        &self,
        draft: &NoteEditorDraft,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let border_accent = self.note_accent.unwrap_or(palette::ACCENT_CYAN);
        let is_existing = draft.is_existing;

        let swatches = NOTE_ACCENT_PRESETS.into_iter().map(|(name, color)| {
            let is_sel = self.note_accent == Some(color);
            let id: SharedString = format!("st-note-swatch-{name}").into();
            div()
                .id(id)
                .w(px(14.0))
                .h(px(14.0))
                .rounded_full()
                .cursor_pointer()
                .bg(rgb(color))
                .border_2()
                .border_color(if is_sel {
                    rgb(palette::TEXT_TYPED)
                } else {
                    rgba(0x00000000)
                })
                .hover(|s| s.border_color(rgb(palette::TEXT_MUTED)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.note_accent = if this.note_accent == Some(color) {
                        None
                    } else {
                        Some(color)
                    };
                    this.note_editor_error = None;
                    cx.notify();
                }))
        });

        div()
            .flex_shrink_0()
            .p_2()
            .rounded_lg()
            .bg(rgb(0x111622))
            .border_1()
            .border_color(rgba(((border_accent & 0x00ff_ffff) << 8) | 0x66))
            .flex()
            .flex_col()
            .gap_1p5()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_1p5()
                            .flex_shrink_0()
                            .max_w(px(220.0))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(palette::TEXT_DIM))
                                    .child("Note on"),
                            )
                            .child(
                                div()
                                    .px_1p5()
                                    .py_0p5()
                                    .rounded_sm()
                                    .bg(rgb(0x090c12))
                                    .font_family("JetBrainsMono Nerd Font")
                                    .text_xs()
                                    .text_color(rgb(border_accent))
                                    .truncate()
                                    .child(draft.target_preview.clone()),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(120.0))
                            .child(Input::new(&self.note_title_input).small()),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_1()
                            .flex_shrink_0()
                            .children(swatches),
                    )
                    .child(
                        Button::new("st-note-close-btn")
                            .ghost()
                            .xsmall()
                            .icon(IconName::Close)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.cancel_note_editor(window, cx);
                            })),
                    ),
            )
            .child(Textarea::new(&self.note_body_input))
            .when_some(self.note_editor_error.clone(), |col, err| {
                col.child(
                    div()
                        .text_xs()
                        .text_color(rgb(palette::TEXT_ERROR))
                        .child(err),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_1p5()
                    .child(
                        Button::new("st-note-save-btn")
                            .primary()
                            .xsmall()
                            .label("Save")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.save_note_editor(window, cx);
                            })),
                    )
                    .when(is_existing, |row| {
                        row.child(
                            Button::new("st-note-remove-btn")
                                .danger()
                                .xsmall()
                                .label("Remove")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.remove_note_editor(window, cx);
                                })),
                        )
                    })
                    .child(
                        Button::new("st-note-cancel-btn")
                            .ghost()
                            .xsmall()
                            .label("Cancel")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.cancel_note_editor(window, cx);
                            })),
                    ),
            )
    }

    fn handle_global_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mods = &event.keystroke.modifiers;
        if event.keystroke.key.as_str() == "escape" && self.more_menu_open {
            self.more_menu_open = false;
            cx.notify();
            return;
        }
        if (mods.control || mods.platform) && !mods.alt {
            match event.keystroke.key.as_str() {
                "s" => {
                    self.flush_active_source_buffer(cx);
                    self.save_selected_course(cx);
                }
                "/" => self.toggle_static_on_source_cursor(window, cx),
                "k" => self.toggle_skip_on_source_selection(window, cx),
                "m" => self.open_note_editor_from_source(window, cx),
                "1" => self.set_lesson_tab(LessonTab::Edit, window, cx),
                "2" => self.set_lesson_tab(LessonTab::Diff, window, cx),
                "3" => self.set_lesson_tab(LessonTab::Preview, window, cx),
                "b" => {
                    if self.selected_lesson_indices().is_none() {
                        return;
                    }
                    self.left_files_open = !self.left_files_open;
                    if self.left_files_open
                        && f32::from(window.viewport_size().width) < SINGLE_SIDEBAR_WIDTH
                    {
                        self.right_tree_open = false;
                    }
                    cx.notify();
                }
                "e" if mods.shift => {
                    self.right_tree_open = !self.right_tree_open;
                    if self.right_tree_open
                        && f32::from(window.viewport_size().width) < SINGLE_SIDEBAR_WIDTH
                    {
                        self.left_files_open = false;
                    }
                    cx.notify();
                }
                _ => {}
            }
        }
    }

    fn render_center_pane(&self, vp_w: f32, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(sel) = self.selection else {
            return div()
                .flex_1()
                .h_full()
                .p_6()
                .rounded_xl()
                .bg(rgb(palette::BG_CARD))
                .border_1()
                .border_color(rgb(palette::BORDER_SUBTLE))
                .flex()
                .items_center()
                .justify_center()
                .text_sm()
                .text_color(rgb(palette::TEXT_DIM))
                .child("Select a course, chapter, or lesson on the right — or click + Course.")
                .into_any_element();
        };

        let body: gpui::AnyElement = match sel {
            Selection::CourseSettings(c_idx) => {
                let Some(course) = self.courses.get(c_idx) else {
                    return div().into_any_element();
                };
                let published = course.published;
                let runner = course.bundle.runner_kind;
                let accent = course.bundle.accent_color;
                let version = course.bundle.version;
                let horizontal_split = course_settings_horizontal_split(vp_w);
                let slug_input = self.c_slug.read(cx).value();
                let slug_trimmed = slug_input.trim();
                let slug_duplicate = !slug_trimmed.is_empty()
                    && self
                        .courses
                        .iter()
                        .enumerate()
                        .any(|(i, c)| i != c_idx && c.bundle.slug == slug_trimmed);
                let accent_raw = self.c_accent.read(cx).value();
                let accent_invalid = !is_valid_hex_color(accent_raw.as_ref());

                let form_inner = div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_start()
                            .gap_3()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(labeled_input("Slug", &self.c_slug))
                                    .when(slug_duplicate, |col| {
                                        col.child(
                                            div()
                                                .text_xs()
                                                .text_color(rgb(palette::TEXT_ERROR))
                                                .child("Slug already used by another course."),
                                        )
                                    }),
                            )
                            .child(labeled_input("Title", &self.c_title).flex_1()),
                    )
                    .child(labeled_input("Tagline", &self.c_tagline))
                    .child(labeled_textarea("Description", &self.c_description))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_start()
                            .gap_3()
                            .child(labeled_input("Language", &self.c_language).flex_1())
                            .child(labeled_input("Difficulty", &self.c_difficulty).flex_1()),
                    )
                    .child(
                        div()
                            .w(px(200.0))
                            .flex_shrink_0()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette::TEXT_MUTED))
                                    .child("Accent Hex"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div().flex_1().min_w_0().child(Input::new(&self.c_accent)),
                                    )
                                    .child(
                                        div()
                                            .id("st-accent-swatch")
                                            .w(px(28.0))
                                            .h(px(28.0))
                                            .rounded_md()
                                            .bg(rgb(accent))
                                            .border_1()
                                            .border_color(rgb(if accent_invalid {
                                                palette::TEXT_ERROR
                                            } else {
                                                palette::BORDER_BUTTON
                                            }))
                                            .flex_shrink_0(),
                                    ),
                            )
                            .when(accent_invalid, |col| {
                                col.child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(palette::TEXT_ERROR))
                                        .child("Use #RRGGBB (e.g. #22d3ee)."),
                                )
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette::TEXT_MUTED))
                                    .child("Runner Kind"),
                            )
                            .child(
                                ButtonGroup::new("st-runner-group").small().children(
                                    [
                                        (
                                            RunnerKind::RustCli,
                                            "Rust CLI",
                                            "Compiles and runs each lesson with cargo run",
                                        ),
                                        (
                                            RunnerKind::RustGpui,
                                            "GPUI Preview",
                                            "Type-checks and launches GPUI preview windows",
                                        ),
                                        (
                                            RunnerKind::RustWgpu,
                                            "wgpu Preview",
                                            "Type-checks and launches wgpu graphics preview windows",
                                        ),
                                        (
                                            RunnerKind::None,
                                            "Typing Only",
                                            "Ghost-typing practice only — no Cargo runner",
                                        ),
                                    ]
                                    .into_iter()
                                    .map(|(rk, label, tip)| {
                                        let active = runner == rk;
                                        let id: SharedString = format!("st-rk-{label}").into();
                                        let btn = Button::new(id)
                                            .small()
                                            .label(label)
                                            .tooltip(tip)
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                if let Some(c) = this.courses.get_mut(c_idx) {
                                                    c.bundle.runner_kind = rk;
                                                    let slug = c.bundle.slug.clone();
                                                    this.mark_dirty(slug);
                                                    cx.notify();
                                                }
                                            }));
                                        if active {
                                            btn.primary()
                                        } else {
                                            btn.secondary()
                                        }
                                    }),
                                ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap_3()
                            .child(labeled_input("Project Name", &self.c_project_name).flex_1())
                            .child(labeled_input("Binary Name", &self.c_bin_name).flex_1()),
                    );

                let form_col: gpui::AnyElement = if horizontal_split {
                    form_inner
                        .id("st-course-settings-form")
                        .flex_1()
                        .min_w_0()
                        .min_h_0()
                        .overflow_y_scrollbar()
                        .pr_2()
                        .into_any_element()
                } else {
                    form_inner.w_full().flex_shrink_0().into_any_element()
                };

                let code_col = div()
                    .when(horizontal_split, |el| el.flex_1().min_w_0().min_h_0())
                    .when(!horizontal_split, |el| el.w_full().flex_shrink_0())
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_0p5()
                            .flex_shrink_0()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette::TEXT_MUTED))
                                    .child("Sandbox Cargo.toml"),
                            )
                            .child(div().text_xs().text_color(rgb(palette::TEXT_DIM)).child(
                                if runner == RunnerKind::None {
                                    "Not used when Runner Kind is Typing Only"
                                } else {
                                    "Cargo manifest used to compile and run lessons in this course"
                                },
                            )),
                    )
                    .child(
                        div()
                            .w_full()
                            .when(horizontal_split, |el| el.flex_1().min_h(px(220.0)))
                            .when(!horizontal_split, |el| el.h(px(280.0)).flex_shrink_0())
                            .child(Editor::new(&self.c_cargo_toml).h_full()),
                    );

                let split_body: gpui::AnyElement = if horizontal_split {
                    div()
                        .flex_1()
                        .min_h_0()
                        .min_w_0()
                        .flex()
                        .flex_row()
                        .gap_4()
                        .child(form_col)
                        .child(code_col)
                        .into_any_element()
                } else {
                    div()
                        .id("st-course-settings-split")
                        .flex_1()
                        .min_h_0()
                        .min_w_0()
                        .overflow_y_scrollbar()
                        .pr_2()
                        .flex()
                        .flex_col()
                        .gap_4()
                        .child(form_col)
                        .child(code_col)
                        .into_any_element()
                };

                div()
                    .size_full()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex_shrink_0()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .pb_2()
                            .border_b_1()
                            .border_color(rgb(palette::BORDER_SUBTLE))
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette::TEXT_TYPED))
                                    .child(format!("Course Settings · v{version}")),
                            )
                            .child(
                                Switch::new("st-toggle-pub")
                                    .small()
                                    .checked(published)
                                    .label(if published {
                                        "Published (Live)"
                                    } else {
                                        "Draft"
                                    })
                                    .on_click(cx.listener(move |this, checked: &bool, _, cx| {
                                        if let Some(c) = this.courses.get_mut(c_idx) {
                                            c.published = *checked;
                                            let slug = c.bundle.slug.clone();
                                            this.mark_dirty(slug);
                                            cx.notify();
                                        }
                                    })),
                            ),
                    )
                    .child(split_body)
                    .into_any_element()
            }
            Selection::Chapter { .. } => div()
                .id("st-chapter-pane")
                .size_full()
                .min_h_0()
                .overflow_y_scrollbar()
                .pr_2()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .pb_2()
                        .border_b_1()
                        .border_color(rgb(palette::BORDER_SUBTLE))
                        .flex_shrink_0()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette::TEXT_TYPED))
                        .child("Chapter Settings"),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap_3()
                        .flex_shrink_0()
                        .child(
                            labeled_input("Number (e.g. 01)", &self.ch_number)
                                .w(px(140.0))
                                .flex_shrink_0(),
                        )
                        .child(labeled_input("Chapter Title", &self.ch_title).flex_1()),
                )
                .into_any_element(),
            Selection::Lesson {
                course_idx,
                chapter_idx,
                lesson_idx,
            } => {
                let Some(course) = self.courses.get(course_idx) else {
                    return div().into_any_element();
                };
                let Some(lesson) = course
                    .bundle
                    .chapters
                    .get(chapter_idx)
                    .and_then(|c| c.lessons.get(lesson_idx))
                else {
                    return div().into_any_element();
                };
                let pred_label =
                    lesson_predecessor_label(&course.bundle.chapters, chapter_idx, lesson_idx);
                let is_blank = lesson.blank_slate;
                let editing_file = self
                    .active_edit_file
                    .clone()
                    .unwrap_or_else(|| lesson.active_file.clone());
                let is_editing_target = editing_file == lesson.active_file;
                let header_title = format!("L{} · {}", lesson.number, lesson.title);

                let mode_switcher = ButtonGroup::new("st-lesson-mode-group").small().children(
                    [
                        (LessonTab::Edit, "Edit", "Edit lesson source files (⌃1)"),
                        (
                            LessonTab::Diff,
                            "Diff",
                            "Inspect unified diff against predecessor lesson (⌃2)",
                        ),
                        (
                            LessonTab::Preview,
                            "Preview",
                            "Interactive ghost-typing Learner POV (⌃3)",
                        ),
                    ]
                    .into_iter()
                    .map(|(tab, label, tip)| {
                        let active = self.lesson_tab == tab;
                        let id: SharedString = format!("st-tab-{label}").into();
                        let btn = Button::new(id).small().label(label).tooltip(tip).on_click(
                            cx.listener(move |this, _, window, cx| {
                                this.set_lesson_tab(tab, window, cx);
                            }),
                        );
                        if active {
                            btn.primary()
                        } else {
                            btn.secondary()
                        }
                    }),
                );

                let compile_controls = div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_1p5()
                    .flex_shrink_0()
                    .when(self.compile_running, |row| {
                        row.child(
                            Button::new("studio-cancel-compile-btn")
                                .danger()
                                .small()
                                .icon(IconName::Close)
                                .label("Cancel")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.cancel_test_compile(true, cx);
                                })),
                        )
                    })
                    .child(
                        Button::new("studio-test-compile-btn")
                            .success()
                            .small()
                            .icon(IconName::Play)
                            .loading(self.compile_running)
                            .label(if self.compile_running {
                                "Compiling..."
                            } else {
                                "Test Compile"
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.run_test_compile(course_idx, chapter_idx, lesson_idx, cx);
                            })),
                    );

                let metadata_drawer = div()
                    .flex_shrink_0()
                    .p_2p5()
                    .rounded_lg()
                    .bg(rgb(0x111622))
                    .border_1()
                    .border_color(rgb(palette::BORDER_SUBTLE))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .pb_1p5()
                            .border_b_1()
                            .border_color(rgb(palette::BORDER_SUBTLE))
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .text_xs()
                                    .text_color(rgb(if is_blank {
                                        palette::ACCENT_AMBER
                                    } else {
                                        palette::TEXT_MUTED
                                    }))
                                    .child(if is_blank {
                                        "Blank Slate · Independent codebase".to_string()
                                    } else if let Some(pred) = pred_label {
                                        format!("Inherits from {pred}")
                                    } else {
                                        "First lesson in course · Initial codebase".to_string()
                                    }),
                            )
                            .child(
                                Button::new("st-blank-slate-btn")
                                    .xsmall()
                                    .label(if is_blank {
                                        "Re-attach Inheritance"
                                    } else {
                                        "Blank Slate"
                                    })
                                    .when(is_blank, |b| b.warning())
                                    .when(!is_blank, |b| b.secondary())
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.toggle_blank_slate(
                                            course_idx,
                                            chapter_idx,
                                            lesson_idx,
                                            window,
                                            cx,
                                        );
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap_2()
                            .child(labeled_input("Lesson Slug", &self.l_slug).flex_1())
                            .child(
                                labeled_input("Number", &self.l_number)
                                    .w(px(100.0))
                                    .flex_shrink_0(),
                            )
                            .child(labeled_input("Title", &self.l_title).flex_1())
                            .child(labeled_input("Subtitle", &self.l_subtitle).flex_1()),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .w_full()
                            .min_w_0()
                            .flex_shrink_0()
                            .child(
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
                                            .gap_2()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(rgb(palette::TEXT_MUTED))
                                                    .child("Lore / Context"),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(rgb(palette::TEXT_DIM))
                                                    .child("Markdown: **bold**, *italic*, `code`, ```blocks```"),
                                            ),
                                    )
                                    .child(
                                        ButtonGroup::new("st-lore-mode-group")
                                            .xsmall()
                                            .child({
                                                let btn = Button::new("st-lore-write")
                                                    .xsmall()
                                                    .label("Write")
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.lore_preview_mode = false;
                                                        cx.notify();
                                                    }));
                                                if !self.lore_preview_mode {
                                                    btn.primary()
                                                } else {
                                                    btn.secondary()
                                                }
                                            })
                                            .child({
                                                let btn = Button::new("st-lore-preview")
                                                    .xsmall()
                                                    .label("Preview")
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.lore_preview_mode = true;
                                                        cx.notify();
                                                    }));
                                                if self.lore_preview_mode {
                                                    btn.primary()
                                                } else {
                                                    btn.secondary()
                                                }
                                            }),
                                    ),
                            )
                            .child(if !self.lore_preview_mode {
                                Textarea::new(&self.l_lore).into_any_element()
                            } else {
                                let lore_text = self.l_lore.read(cx).value().to_string();
                                div()
                                    .id("st-lore-edit-preview-box")
                                    .w_full()
                                    .min_h(px(76.0))
                                    .max_h(px(220.0))
                                    .p_3()
                                    .rounded_md()
                                    .bg(rgb(palette::BG_CARD))
                                    .border_1()
                                    .border_color(rgb(palette::BORDER_SUBTLE))
                                    .overflow_y_scrollbar()
                                    .child(codestep::lore::render_lore_markdown(
                                        "studio-lore-edit-preview",
                                        &lore_text,
                                        true,
                                    ))
                                    .into_any_element()
                            }),
                    );

                let tab_body: gpui::AnyElement =
                    match self.lesson_tab {
                        LessonTab::Edit => {
                            let source_snapshot = self.l_source.read(cx).value().to_string();
                            let file_notes = self.active_file_notes.borrow().clone();
                            let has_notes = !file_notes.is_empty();

                            div()
                            .flex_1()
                            .min_h_0()
                            .flex()
                            .flex_col()
                            .gap_1p5()
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .flex_wrap()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .flex_shrink_0()
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap_1p5()
                                            .child(
                                                div()
                                                    .font_family("JetBrainsMono Nerd Font")
                                                    .text_xs()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(rgb(palette::TEXT_TYPED))
                                                    .child(editing_file),
                                            )
                                            .when(is_editing_target, |row| {
                                                row.child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(rgb(palette::ACCENT_CYAN))
                                                        .child("Target"),
                                                )
                                            }),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap_1()
                                            .child(
                                                Button::new("st-note-editor-btn")
                                                    .ghost()
                                                    .xsmall()
                                                    .label("+ Note (⌃M)")
                                                    .on_click(cx.listener(|this, _, window, cx| {
                                                        this.open_note_editor_from_source(
                                                            window, cx,
                                                        );
                                                    })),
                                            )
                                            .child(
                                                Button::new("st-toggle-skip-btn")
                                                    .ghost()
                                                    .xsmall()
                                                    .label("Skip (⌃K)")
                                                    .on_click(cx.listener(|this, _, window, cx| {
                                                        this.toggle_skip_on_source_selection(
                                                            window, cx,
                                                        );
                                                    })),
                                            )
                                            .child(
                                                Button::new("st-toggle-static-btn")
                                                    .ghost()
                                                    .xsmall()
                                                    .label("Static (⌃/)")
                                                    .on_click(cx.listener(|this, _, window, cx| {
                                                        this.toggle_static_on_source_cursor(
                                                            window, cx,
                                                        );
                                                    })),
                                            )
                                            .when(has_notes, |row| {
                                                let count = file_notes.len();
                                                let btn = Button::new("st-notes-toggle-btn")
                                                    .xsmall()
                                                    .label(if self.notes_strip_open {
                                                        format!("Notes ({count}) ▴")
                                                    } else {
                                                        format!("Notes ({count}) ▾")
                                                    })
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.notes_strip_open =
                                                            !this.notes_strip_open;
                                                        cx.notify();
                                                    }));
                                                row.child(if self.notes_strip_open {
                                                    btn.secondary()
                                                } else {
                                                    btn.ghost()
                                                })
                                            }),
                                    ),
                            )
                            .when(self.notes_strip_open && has_notes, |col| {
                                col.child(self.render_notes_strip(
                                    &file_notes,
                                    &source_snapshot,
                                    cx,
                                ))
                            })
                            .when_some(self.note_editor.as_ref(), |col, draft| {
                                col.child(self.render_note_editor_card(draft, cx))
                            })
                            .child(
                                div()
                                    .flex_1()
                                    .min_h_0()
                                    .w_full()
                                    .child(Editor::new(&self.l_source).h_full()),
                            )
                            .when_some(self.compile_output.clone(), |pane, (ok, out)| {
                                let copy_text = out.clone();
                                pane.child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .flex_shrink_0()
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .justify_between()
                                                .child(if ok {
                                                    Tag::success()
                                                        .outline()
                                                        .small()
                                                        .child("COMPILE OK")
                                                } else {
                                                    Tag::danger()
                                                        .outline()
                                                        .small()
                                                        .child("COMPILE ERROR")
                                                })
                                                .child(
                                                    div()
                                                        .flex()
                                                        .flex_row()
                                                        .items_center()
                                                        .gap_1()
                                                        .child(
                                                            Clipboard::new("st-copy-compile-out")
                                                                .value(copy_text)
                                                                .tooltip("Copy compiler output"),
                                                        )
                                                        .child(
                                                            Button::new("st-close-compile-out")
                                                                .ghost()
                                                                .xsmall()
                                                                .icon(IconName::Close)
                                                                .on_click(cx.listener(
                                                                    |this, _, _, cx| {
                                                                        this.compile_output = None;
                                                                        cx.notify();
                                                                    },
                                                                )),
                                                        ),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .id("studio-compile-out")
                                                .max_h(px(140.0))
                                                .p_2()
                                                .rounded_lg()
                                                .bg(rgb(0x090b0f))
                                                .border_1()
                                                .border_color(rgb(if ok {
                                                    palette::ACCENT_EMERALD
                                                } else {
                                                    palette::TEXT_ERROR
                                                }))
                                                .font_family("JetBrainsMono Nerd Font")
                                                .text_xs()
                                                .text_color(rgb(if ok {
                                                    palette::ACCENT_EMERALD
                                                } else {
                                                    palette::TEXT_ERROR
                                                }))
                                                .overflow_scrollbar()
                                                .child(out),
                                        ),
                                )
                            })
                            .into_any_element()
                        }
                        LessonTab::Diff => self
                            .render_diff_tab(course_idx, chapter_idx, lesson_idx, cx)
                            .into_any_element(),
                        LessonTab::Preview => self
                            .render_learner_preview_tab(course_idx, chapter_idx, lesson_idx, cx)
                            .into_any_element(),
                    };

                div()
                    .id("st-lesson-pane")
                    .size_full()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .flex_shrink_0()
                            .pb_2()
                            .border_b_1()
                            .border_color(rgb(palette::BORDER_SUBTLE))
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
                                    .gap_2()
                                    .min_w_0()
                                    .flex_1()
                                    .child(mode_switcher)
                                    .child(
                                        div()
                                            .min_w_0()
                                            .flex_1()
                                            .truncate()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(palette::TEXT_TYPED))
                                            .child(header_title),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap_1p5()
                                    .flex_shrink_0()
                                    .child({
                                        let btn = Button::new("st-meta-toggle-btn")
                                            .xsmall()
                                            .label(if self.metadata_expanded {
                                                "Metadata ▴"
                                            } else {
                                                "Metadata ▾"
                                            })
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.metadata_expanded = !this.metadata_expanded;
                                                cx.notify();
                                            }));
                                        if self.metadata_expanded {
                                            btn.secondary()
                                        } else {
                                            btn.ghost()
                                        }
                                    })
                                    .child(compile_controls),
                            ),
                    )
                    .when(self.metadata_expanded, |col| col.child(metadata_drawer))
                    .child(tab_body)
                    .into_any_element()
            }
        };

        div()
            .id("studio-center-pane")
            .size_full()
            .min_h_0()
            .p_4()
            .rounded_xl()
            .bg(rgb(palette::BG_CARD))
            .border_1()
            .border_color(rgb(palette::BORDER_SUBTLE))
            .child(body)
            .into_any_element()
    }
}

impl Render for StudioApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let metrics = LayoutMetrics::from_viewport(window.viewport_size());
        if (f32::from(window.rem_size()) - metrics.rem_px).abs() > 0.01 {
            window.set_rem_size(px(metrics.rem_px));
        }

        if self.pending_input_load {
            self.pending_input_load = false;
            self.load_selection_into_inputs(window, cx);
        }

        if let Some(target_line) = self.pending_editor_jump_line.take() {
            self.l_source.update(cx, |editor, cx| {
                let mut pos = editor.cursor_position();
                pos.line = target_line as u32;
                pos.character = 0;
                editor.set_cursor_position(pos, window, cx);
                editor.focus(window, cx);
            });
        }

        if self.lesson_tab == LessonTab::Preview {
            self.ensure_preview_sessions();
            if self.pending_preview_scroll_sync {
                self.pending_preview_scroll_sync = false;
                let entity = cx.entity().downgrade();
                window.on_next_frame(move |_, cx| {
                    let _ = entity.update(cx, |this, cx| {
                        if this.sync_preview_scrolloff() {
                            cx.notify();
                        }
                    });
                });
            }
        }

        if self.pending_focus_preview {
            self.pending_focus_preview = false;
            window.focus(&self.preview_focus_handle, cx);
        }

        if self.pending_clear_auth_password {
            self.pending_clear_auth_password = false;
            self.auth_password
                .update(cx, |i, cx| i.set_value(String::new(), window, cx));
        }

        if self.pending_close_dialog {
            self.pending_close_dialog = false;
            window.close_dialog(cx);
        }

        if let Some((kind, msg)) = self.pending_toast.take() {
            let note = match kind {
                ToastKind::Success => Notification::success(msg),
                ToastKind::Warning => Notification::warning(msg),
                ToastKind::Error => Notification::error(msg),
            };
            window.push_notification(note, cx);
        }

        if let Some((course, in_git, has_gh)) = self.pending_pr_dialog.take() {
            self.show_pr_dialog(course, in_git, has_gh, window, cx);
        }

        // Use the same sidebar thresholds as the initial Studio layout.
        if metrics.vp_w < TREE_AUTOCOLLAPSE_WIDTH && self.last_vp_width >= TREE_AUTOCOLLAPSE_WIDTH {
            self.right_tree_open = false;
        }
        if metrics.vp_w < FILES_AUTOCOLLAPSE_WIDTH
            && self.last_vp_width >= FILES_AUTOCOLLAPSE_WIDTH
        {
            self.left_files_open = false;
        }
        self.last_vp_width = metrics.vp_w;

        let narrow_exclusive = metrics.vp_w < SINGLE_SIDEBAR_WIDTH;
        let files_w = (metrics.vp_w * 0.18).clamp(200.0, 300.0);
        let tree_w = (metrics.vp_w * 0.21).clamp(220.0, 320.0);
        let has_dirty = !self.dirty_courses.is_empty();
        let mode = self.mode();
        let mode_label = self
            .admin_auth
            .as_ref()
            .map(|a| format!("Admin · {}", a.label()))
            .unwrap_or_else(|| "Local".to_string());
        let can_sign_out = self
            .admin_auth
            .as_ref()
            .is_some_and(|a| !a.is_service_key());
        let selected_lesson = match self.selection {
            Some(Selection::Lesson {
                course_idx,
                chapter_idx,
                lesson_idx,
            }) => Some((course_idx, chapter_idx, lesson_idx)),
            _ => None,
        };

        let show_left_files = selected_lesson.is_some() && self.left_files_open;
        let show_right_tree = self.right_tree_open;

        let split = h_resizable("studio-split")
            .child(
                resizable_panel()
                    .visible(show_left_files)
                    .fixed()
                    .size(px(files_w))
                    .size_range(px(180.0)..px(380.0))
                    .when_some(selected_lesson, |p, (c, ch, l)| {
                        p.child(self.render_lesson_file_tree(c, ch, l, cx))
                    }),
            )
            .child(
                resizable_panel()
                    .size_range(px(320.0)..px(2400.0))
                    .child(self.render_center_pane(metrics.vp_w, cx)),
            )
            .child(
                resizable_panel()
                    .visible(show_right_tree)
                    .fixed()
                    .size(px(tree_w))
                    .size_range(px(200.0)..px(420.0))
                    .child(self.render_tree(cx)),
            );

        let workspace_row = div()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .flex()
            .flex_row()
            .gap(px(metrics.panel_gap * 0.6))
            .when(selected_lesson.is_some(), |row| {
                row.child(
                    div()
                        .id("studio-left-dock-rail")
                        .h_full()
                        .flex_shrink_0()
                        .flex()
                        .flex_col()
                        .items_center()
                        .pt_1()
                        .child(
                            div()
                                .id("studio-files-dock-tab")
                                .w(px(28.0))
                                .h(px(28.0))
                                .rounded_md()
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .justify_center()
                                .hover(|s| s.bg(rgba(0xffffff0c)))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.left_files_open = !this.left_files_open;
                                    if this.left_files_open && narrow_exclusive {
                                        this.right_tree_open = false;
                                    }
                                    cx.notify();
                                }))
                                .child(
                                    Icon::new(if self.left_files_open {
                                        IconName::FolderOpen
                                    } else {
                                        IconName::Folder
                                    })
                                    .small()
                                    .text_color(rgb(
                                        if self.left_files_open {
                                            palette::ACCENT_CYAN
                                        } else {
                                            palette::TEXT_DIM
                                        },
                                    )),
                                ),
                        ),
                )
            })
            .child(div().flex_1().min_w_0().h_full().child(split))
            .child(
                div()
                    .id("studio-right-dock-rail")
                    .h_full()
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    .pt_1()
                    .child(
                        div()
                            .id("studio-curriculum-dock-tab")
                            .w(px(28.0))
                            .h(px(28.0))
                            .rounded_md()
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .justify_center()
                            .hover(|s| s.bg(rgba(0xffffff0c)))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.right_tree_open = !this.right_tree_open;
                                if this.right_tree_open && narrow_exclusive {
                                    this.left_files_open = false;
                                }
                                cx.notify();
                            }))
                            .child(Icon::new(IconName::BookOpen).small().text_color(rgb(
                                if self.right_tree_open {
                                    palette::ACCENT_PURPLE
                                } else {
                                    palette::TEXT_DIM
                                },
                            ))),
                    ),
            );

        let more_menu = div()
            .id("st-more-menu")
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                cx.stop_propagation();
            })
            .w(px(196.0))
            .p_1p5()
            .rounded_lg()
            .bg(rgb(0x111622))
            .border_1()
            .border_color(rgb(palette::BORDER_SUBTLE))
            .shadow_lg()
            .flex()
            .flex_col()
            .gap_0p5()
            .child(
                Button::new("st-validate-btn")
                    .ghost()
                    .small()
                    .w_full()
                    .icon(IconName::Check)
                    .label("Validate Course")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.more_menu_open = false;
                        this.validate_selected_course(cx);
                    })),
            )
            .child(
                Button::new("st-bump-ver-btn")
                    .ghost()
                    .small()
                    .w_full()
                    .icon(IconName::ArrowUp)
                    .label("Bump Version")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.more_menu_open = false;
                        this.bump_selected_version(cx);
                    })),
            )
            .child(
                Button::new("st-export-btn")
                    .ghost()
                    .small()
                    .w_full()
                    .icon(IconName::FileText)
                    .label("Export JSON")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.more_menu_open = false;
                        this.export_selected_json(cx);
                    })),
            )
            .child(
                Button::new("st-reload-btn")
                    .ghost()
                    .small()
                    .w_full()
                    .icon(IconName::RefreshCw)
                    .loading(self.loading)
                    .label("Reload")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.more_menu_open = false;
                        this.reload_courses(cx);
                    })),
            )
            .when(mode == StudioMode::Contributor, |col| {
                col.child(
                    Button::new("st-pull-catalog-btn")
                        .ghost()
                        .small()
                        .w_full()
                        .icon(IconName::RefreshCw)
                        .loading(self.loading)
                        .label("Pull Live Catalog")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.more_menu_open = false;
                            this.pull_public_catalog(cx);
                        })),
                )
                .child(
                    Button::new("st-admin-signin-btn")
                        .ghost()
                        .small()
                        .w_full()
                        .icon(IconName::User)
                        .label("Admin Sign In")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.more_menu_open = false;
                            this.open_admin_sign_in_dialog(window, cx);
                        })),
                )
            })
            .when(can_sign_out, |col| {
                col.child(
                    Button::new("st-admin-signout-btn")
                        .ghost()
                        .small()
                        .w_full()
                        .label("Sign Out")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.more_menu_open = false;
                            this.sign_out(cx);
                        })),
                )
            });

        div()
            .id("studio-root")
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::handle_global_key))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.more_menu_open {
                        this.more_menu_open = false;
                        cx.notify();
                    }
                }),
            )
            .flex()
            .flex_col()
            .size_full()
            .p(px(metrics.root_pad))
            .gap(px(metrics.root_gap))
            .bg(rgb(palette::BG_WINDOW))
            .text_color(rgb(palette::TEXT_TYPED))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .pb_2p5()
                    .border_b_1()
                    .border_color(rgb(palette::BORDER_SUBTLE))
                    .flex_shrink_0()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2p5()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette::TEXT_TYPED))
                                    .child("CodeStep Studio"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(palette::TEXT_DIM))
                                    .child(mode_label),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(
                                        if self.saving || self.pr_creating || has_dirty {
                                            palette::ACCENT_AMBER
                                        } else {
                                            palette::ACCENT_EMERALD
                                        },
                                    ))
                                    .child(if self.saving || self.pr_creating {
                                        "Working..."
                                    } else if has_dirty {
                                        "● Unsaved"
                                    } else {
                                        "✓ Saved"
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_1p5()
                            .child(match mode {
                                StudioMode::Admin => Button::new("st-save-btn")
                                    .success()
                                    .small()
                                    .icon(IconName::Check)
                                    .loading(self.saving)
                                    .label("Save to Supabase (⌃S)")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.more_menu_open = false;
                                        this.save_selected_course(cx);
                                    })),
                                StudioMode::Contributor => Button::new("st-save-local-btn")
                                    .primary()
                                    .small()
                                    .icon(IconName::Check)
                                    .label("Save (⌃S)")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.more_menu_open = false;
                                        this.save_selected_course(cx);
                                    })),
                            })
                            .when(mode == StudioMode::Admin, |row| {
                                row.child(
                                    Button::new("st-sync-repo-btn")
                                        .secondary()
                                        .small()
                                        .icon(IconName::FileText)
                                        .label("Sync to courses/")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.more_menu_open = false;
                                            this.sync_selected_to_repo(cx);
                                        })),
                                )
                            })
                            .when(mode == StudioMode::Contributor, |row| {
                                row.child(
                                    Button::new("st-create-pr-btn")
                                        .secondary()
                                        .small()
                                        .icon(IconName::ExternalLink)
                                        .loading(self.pr_creating)
                                        .label("Propose PR")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.more_menu_open = false;
                                            this.prepare_pr_dialog(cx);
                                        })),
                                )
                            })
                            .child(
                                div()
                                    .relative()
                                    .child(
                                        Button::new("st-more-btn")
                                            .secondary()
                                            .small()
                                            .label("⋯")
                                            .tooltip("More actions")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                cx.stop_propagation();
                                                this.more_menu_open = !this.more_menu_open;
                                                cx.notify();
                                            })),
                                    )
                                    .when(self.more_menu_open, |wrap| {
                                        wrap.child(
                                            div()
                                                .absolute()
                                                .right_0()
                                                .top_full()
                                                .mt_1()
                                                .child(deferred(more_menu).with_priority(6)),
                                        )
                                    }),
                            ),
                    ),
            )
            .when_some(self.status_banner.clone(), |root, (ok, msg)| {
                let alert = if ok {
                    Alert::success("st-status-alert", msg)
                } else {
                    Alert::error("st-status-alert", msg)
                };
                root.child(alert.small().on_close(cx.listener(|this, _, _, cx| {
                    this.status_banner = None;
                    cx.notify();
                })))
            })
            .child(workspace_row)
    }
}

fn apply_single_edit(
    buf: &mut String,
    start: usize,
    end: usize,
    insert: &str,
    notes: &mut Vec<AnchoredNote>,
) {
    buf.replace_range(start..end, insert);
    adjust_anchored_notes_for_edit(notes, start, end, start + insert.len(), buf);
}

fn toggle_static_in_source_with_notes(
    source: &str,
    row: usize,
    notes: &mut Vec<AnchoredNote>,
) -> Option<String> {
    let lines: Vec<&str> = source.split('\n').collect();
    let cur = *lines.get(row)?;
    let line_start: usize = lines[..row].iter().map(|l| l.len() + 1).sum();
    let mut out = source.to_string();
    if cur.starts_with("/// @static ") {
        apply_single_edit(
            &mut out,
            line_start,
            line_start + "/// @static ".len(),
            "",
            notes,
        );
    } else if cur.starts_with("/// @static") {
        apply_single_edit(
            &mut out,
            line_start,
            line_start + "/// @static".len(),
            "",
            notes,
        );
    } else {
        apply_single_edit(&mut out, line_start, line_start, "/// @static ", notes);
    }
    Some(out)
}

fn toggle_skip_in_source_with_notes(
    source: &str,
    range: std::ops::Range<usize>,
    notes: &mut Vec<AnchoredNote>,
) -> Option<(String, std::ops::Range<usize>)> {
    let start = range.start.min(source.len());
    let end = range.end.min(source.len());
    if !source.is_char_boundary(start) || !source.is_char_boundary(end) {
        return None;
    }

    if start < end {
        let selected = &source[start..end];
        if let Some(inner) = selected
            .strip_prefix(SKIP_OPEN)
            .and_then(|s| s.strip_suffix(SKIP_CLOSE))
        {
            let inner_len = inner.len();
            let mut out = source.to_string();
            apply_single_edit(&mut out, start, start + SKIP_OPEN.len(), "", notes);
            let close_start = start + inner_len;
            apply_single_edit(
                &mut out,
                close_start,
                close_start + SKIP_CLOSE.len(),
                "",
                notes,
            );
            return Some((out, start..(start + inner_len)));
        }

        if source[..start].ends_with(SKIP_OPEN) && source[end..].starts_with(SKIP_CLOSE) {
            let new_start = start - SKIP_OPEN.len();
            let sel_len = selected.len();
            let mut out = source.to_string();
            apply_single_edit(&mut out, new_start, start, "", notes);
            let close_start = new_start + sel_len;
            apply_single_edit(
                &mut out,
                close_start,
                close_start + SKIP_CLOSE.len(),
                "",
                notes,
            );
            return Some((out, new_start..(new_start + sel_len)));
        }

        let sel_len = selected.len();
        let mut out = source.to_string();
        apply_single_edit(&mut out, start, start, SKIP_OPEN, notes);
        let new_start = start + SKIP_OPEN.len();
        let new_end = new_start + sel_len;
        apply_single_edit(&mut out, new_end, new_end, SKIP_CLOSE, notes);
        return Some((out, new_start..new_end));
    }

    // Collapsed cursor: if inside an existing `/*@skip*/.../*@endskip*/`, unwrap it.
    let before = &source[..start];
    let open_pos = before.rfind(SKIP_OPEN)?;
    let after_open = open_pos + SKIP_OPEN.len();
    if before[after_open..].contains(SKIP_CLOSE) {
        return None;
    }
    let close_rel = source[start..].find(SKIP_CLOSE)?;
    let close_pos = start + close_rel;
    let inner_len = close_pos - after_open;

    let mut out = source.to_string();
    apply_single_edit(&mut out, open_pos, after_open, "", notes);
    let close_after_open_rm = open_pos + inner_len;
    apply_single_edit(
        &mut out,
        close_after_open_rm,
        close_after_open_rm + SKIP_CLOSE.len(),
        "",
        notes,
    );
    let new_cursor = start.saturating_sub(SKIP_OPEN.len());
    Some((out, new_cursor..new_cursor))
}

#[cfg(test)]
fn toggle_skip_in_source(
    source: &str,
    range: std::ops::Range<usize>,
) -> Option<(String, std::ops::Range<usize>)> {
    let mut notes = Vec::new();
    toggle_skip_in_source_with_notes(source, range, &mut notes)
}

fn resolve_clean_note_target(
    clean_source: &str,
    notes: &[AnchoredNote],
    range: std::ops::Range<usize>,
) -> Result<(NoteEditorDraft, TokenNote), String> {
    let start = range.start.min(range.end);
    let end = range.start.max(range.end);
    if end > clean_source.len()
        || !clean_source.is_char_boundary(start)
        || !clean_source.is_char_boundary(end)
    {
        return Err("Invalid cursor or selection range.".to_string());
    }

    if start == end {
        let Some(item) = notes
            .iter()
            .find(|n| n.range.start <= start && start <= n.range.end)
        else {
            return Err(
                "Select target code on a single line or place the cursor inside an existing note."
                    .to_string(),
            );
        };
        let target_preview = clean_source[item.range.clone()]
            .replace(SKIP_OPEN, "")
            .replace(SKIP_CLOSE, "");
        return Ok((
            NoteEditorDraft {
                range: item.range.clone(),
                target_preview,
                is_existing: true,
            },
            item.note.clone(),
        ));
    }

    if let Some(item) = notes
        .iter()
        .find(|n| start >= n.range.start && end <= n.range.end)
    {
        let target_preview = clean_source[item.range.clone()]
            .replace(SKIP_OPEN, "")
            .replace(SKIP_CLOSE, "");
        return Ok((
            NoteEditorDraft {
                range: item.range.clone(),
                target_preview,
                is_existing: true,
            },
            item.note.clone(),
        ));
    }

    if notes
        .iter()
        .any(|n| start < n.range.end && end > n.range.start)
    {
        return Err("Selection overlaps an existing note.".to_string());
    }

    let selected = &clean_source[start..end];
    if selected.contains('\n') || selected.contains('\r') {
        return Err("Notes must stay on a single line.".to_string());
    }
    let clean_preview = selected.replace(SKIP_OPEN, "").replace(SKIP_CLOSE, "");
    if clean_preview.trim().is_empty() {
        return Err("Annotated target cannot be empty.".to_string());
    }

    let line_start = clean_source[..start].rfind('\n').map_or(0, |idx| idx + 1);
    let line_end = clean_source[start..]
        .find('\n')
        .map_or(clean_source.len(), |idx| start + idx);
    let line = &clean_source[line_start..line_end];
    let trimmed = line.trim_start();
    if let Some(rest) = trimmed.strip_prefix("/// @static") {
        let leading_ws = line.len() - trimmed.len();
        let after_static = rest.strip_prefix(' ').unwrap_or(rest);
        let static_end = line_start + leading_ws + (line.len() - leading_ws - after_static.len());
        if start < static_end {
            return Err("Cannot wrap the /// @static prefix inside a note.".to_string());
        }
    }

    Ok((
        NoteEditorDraft {
            range: start..end,
            target_preview: clean_preview,
            is_existing: false,
        },
        TokenNote {
            title: None,
            body: String::new(),
            accent: None,
        },
    ))
}

fn main() {
    if let Some(result) = publish_cli::handle_args() {
        if let Err(err) = result {
            eprintln!("error: {err}");
            std::process::exit(1);
        }
        return;
    }

    application()
        .with_assets(gpui_kit_assets::Assets)
        .run(|cx: &mut App| {
            init_editor_kit(cx);
            let bounds = initial_window_bounds(cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(gpui::size(px(760.0), px(520.0))),
                    titlebar: Some(TitlebarOptions {
                        title: Some("CodeStep Studio".into()),
                        ..Default::default()
                    }),
                    app_id: Some("codestep-studio".into()),
                    ..Default::default()
                },
                |window, cx| {
                    let view = cx.new(|cx| StudioApp::new(window, cx));
                    cx.new(|cx| Root::new(view, window, cx))
                },
            )
            .unwrap();
            cx.activate(true);
        });
}

#[cfg(test)]
mod tests {
    use super::{
        Selection, apply_blank_slate_transition, course_settings_horizontal_split,
        create_inherited_lesson, flush_source_if_present, inheritance_parent_snapshot,
        initial_sidebar_visibility, is_valid_hex_color, lesson_predecessor_label,
        move_lesson_in_course, next_unique_lesson_id, reorder_chapter_in_course,
        reorder_lesson_in_chapter, resolve_clean_note_target, toggle_skip_in_source,
        toggle_skip_in_source_with_notes, toggle_static_in_source_with_notes,
    };
    use codestep::curriculum::{ChapterData, LessonData};
    use codestep::syntax::{embed_notes_into_source, extract_notes_for_editor};
    use std::collections::BTreeMap;

    fn sample_lesson(id: &str, num: &str, title: &str) -> LessonData {
        LessonData {
            id: id.to_string(),
            number: num.to_string(),
            title: title.to_string(),
            subtitle: String::new(),
            active_file: "src/main.rs".to_string(),
            project_files: vec!["src/main.rs".to_string()],
            lore: String::new(),
            source: "fn main() {}".to_string(),
            files: BTreeMap::from([("src/main.rs".to_string(), "fn main() {}".to_string())]),
            blank_slate: false,
        }
    }

    fn sample_chapter(num: &str, title: &str) -> ChapterData {
        ChapterData {
            number: num.to_string(),
            title: title.to_string(),
            lessons: vec![],
        }
    }

    #[test]
    fn toggle_skip_wraps_and_unwraps_selection() {
        let src = "div().bg(rgb(0x0b0e14))";
        let start = src.find("rgb").unwrap();
        let end = start + "rgb(0x0b0e14)".len();

        let (wrapped, sel) = toggle_skip_in_source(src, start..end).unwrap();
        assert_eq!(wrapped, "div().bg(/*@skip*/rgb(0x0b0e14)/*@endskip*/)");
        assert_eq!(&wrapped[sel.clone()], "rgb(0x0b0e14)");

        let (unwrapped, sel2) = toggle_skip_in_source(&wrapped, sel).unwrap();
        assert_eq!(unwrapped, src);
        assert_eq!(&unwrapped[sel2], "rgb(0x0b0e14)");
    }

    #[test]
    fn toggle_skip_unwraps_from_collapsed_cursor_inside() {
        let src = "let s = /*@skip*/\"hello\"/*@endskip*/;";
        let cursor = src.find("hello").unwrap() + 2;
        let (unwrapped, sel) = toggle_skip_in_source(src, cursor..cursor).unwrap();
        assert_eq!(unwrapped, "let s = \"hello\";");
        assert_eq!(sel.start, sel.end);

        // Collapsed cursor outside any skip block is a no-op.
        assert!(toggle_skip_in_source(&unwrapped, 0..0).is_none());
    }

    #[test]
    fn resolve_clean_note_target_handles_selection_existing_and_errors() {
        let raw = "/// @static use gpui::div;\nlet card = /*@note[Card | #c084fc]: Flex box*/div().flex()/*@endnote*/;";
        let (clean, notes) = extract_notes_for_editor(raw);
        assert_eq!(
            clean,
            "/// @static use gpui::div;\nlet card = div().flex();"
        );

        // Collapsed cursor inside existing note opens that note for editing.
        let cursor_inside = clean.find("div().flex()").unwrap() + 4;
        let (draft, note) =
            resolve_clean_note_target(&clean, &notes, cursor_inside..cursor_inside).unwrap();
        assert!(draft.is_existing);
        assert_eq!(draft.target_preview, "div().flex()");
        assert_eq!(note.title.as_deref(), Some("Card"));
        assert_eq!(note.accent, Some(0xc084fc));

        // Collapsed cursor outside any note errors cleanly.
        assert!(resolve_clean_note_target(&clean, &notes, 0..0).is_err());

        // Multi-line selection errors cleanly.
        assert!(resolve_clean_note_target(&clean, &notes, 12..35).is_err());

        // Selection inside /// @static prefix errors cleanly.
        assert!(resolve_clean_note_target(&clean, &notes, 0..10).is_err());

        // Selection on code after /// @static succeeds as a new note draft.
        let use_start = clean.find("gpui").unwrap();
        let use_end = use_start + "gpui::div".len();
        let (new_draft, new_note) =
            resolve_clean_note_target(&clean, &notes, use_start..use_end).unwrap();
        assert!(!new_draft.is_existing);
        assert_eq!(new_draft.target_preview, "gpui::div");
        assert!(new_note.body.is_empty());
    }

    #[test]
    fn toggle_static_and_skip_preserve_anchored_notes_and_reembed_cleanly() {
        let raw = "use /*@note: Std io*/std::io/*@endnote*/;\nlet c = /*@note: Cyan*/rgb(0x22d3ee)/*@endnote*/;";
        let (clean, mut notes) = extract_notes_for_editor(raw);

        // Toggle /// @static on line 0
        let with_static = toggle_static_in_source_with_notes(&clean, 0, &mut notes).unwrap();
        assert!(with_static.starts_with("/// @static use std::io;"));
        assert_eq!(&with_static[notes[0].range.clone()], "std::io");
        assert_eq!(&with_static[notes[1].range.clone()], "rgb(0x22d3ee)");

        // Toggle /*@skip*/ around `rgb(0x22d3ee)` on line 1
        let rgb_start = with_static.find("rgb(0x22d3ee)").unwrap();
        let rgb_end = rgb_start + "rgb(0x22d3ee)".len();
        let (with_skip, new_sel) =
            toggle_skip_in_source_with_notes(&with_static, rgb_start..rgb_end, &mut notes).unwrap();
        assert_eq!(&with_skip[new_sel.clone()], "rgb(0x22d3ee)");
        assert_eq!(&with_skip[notes[1].range.clone()], "rgb(0x22d3ee)");

        let reembedded = embed_notes_into_source(&with_skip, &notes);
        assert_eq!(
            reembedded,
            "/// @static use /*@note: Std io*/std::io/*@endnote*/;\nlet c = /*@skip*//*@note: Cyan*/rgb(0x22d3ee)/*@endnote*//*@endskip*/;"
        );

        // Toggle /*@skip*/ off again and /// @static off again
        let (unskipped, _) =
            toggle_skip_in_source_with_notes(&with_skip, new_sel, &mut notes).unwrap();
        let unstatic = toggle_static_in_source_with_notes(&unskipped, 0, &mut notes).unwrap();
        assert_eq!(embed_notes_into_source(&unstatic, &notes), raw);
    }

    #[test]
    fn reorder_chapter_remaps_selection_and_preserves_fields() {
        let mut chapters = vec![
            sample_chapter("00", "Prologue"),
            sample_chapter("01", "Foundations"),
            sample_chapter("02", "Ownership"),
        ];

        // Self-drop and OOB are no-ops
        assert_eq!(
            reorder_chapter_in_course(&mut chapters, 0, 1, 1, None),
            (false, None)
        );
        assert_eq!(
            reorder_chapter_in_course(&mut chapters, 0, 0, 5, None),
            (false, None)
        );

        // Move chapter 0 down to index 2 while a lesson inside chapter 2 is selected
        let sel = Some(Selection::Lesson {
            course_idx: 0,
            chapter_idx: 2,
            lesson_idx: 1,
        });
        let (changed, next_sel) = reorder_chapter_in_course(&mut chapters, 0, 0, 2, sel);
        assert!(changed);
        assert_eq!(
            chapters
                .iter()
                .map(|ch| ch.number.as_str())
                .collect::<Vec<_>>(),
            vec!["01", "02", "00"]
        );
        assert_eq!(
            next_sel,
            Some(Selection::Lesson {
                course_idx: 0,
                chapter_idx: 1,
                lesson_idx: 1,
            })
        );

        // Move chapter 2 back up to index 0 while chapter 2 itself is selected
        let (changed, next_sel) = reorder_chapter_in_course(
            &mut chapters,
            0,
            2,
            0,
            Some(Selection::Chapter {
                course_idx: 0,
                chapter_idx: 2,
            }),
        );
        assert!(changed);
        assert_eq!(chapters[0].number, "00");
        assert_eq!(chapters[0].title, "Prologue");
        assert_eq!(
            next_sel,
            Some(Selection::Chapter {
                course_idx: 0,
                chapter_idx: 0,
            })
        );
    }

    #[test]
    fn reorder_lesson_remaps_selection_and_preserves_ids() {
        let mut lessons = vec![
            sample_lesson("c1l01", "01", "Hello"),
            sample_lesson("c1l02", "1a", "Borrow"),
            sample_lesson("c1l03", "03", "Slices"),
        ];

        // Self-drop / OOB are no-ops
        assert!(!reorder_lesson_in_chapter(&mut lessons, 0, 0, 2, 2, None).0);
        assert!(!reorder_lesson_in_chapter(&mut lessons, 0, 0, 9, 0, None).0);

        // Drag lesson 0 below lesson 2 while lesson 2 is selected -> selection shifts to 1
        let sel = Some(Selection::Lesson {
            course_idx: 0,
            chapter_idx: 0,
            lesson_idx: 2,
        });
        let (changed, next_sel) = reorder_lesson_in_chapter(&mut lessons, 0, 0, 0, 2, sel);
        assert!(changed);
        assert_eq!(
            lessons.iter().map(|l| l.id.as_str()).collect::<Vec<_>>(),
            vec!["c1l02", "c1l03", "c1l01"]
        );
        assert_eq!(lessons[0].number, "1a");
        assert_eq!(
            next_sel,
            Some(Selection::Lesson {
                course_idx: 0,
                chapter_idx: 0,
                lesson_idx: 1,
            })
        );

        // Selection in a different chapter is untouched
        let other_sel = Some(Selection::Lesson {
            course_idx: 0,
            chapter_idx: 1,
            lesson_idx: 0,
        });
        let (changed, next_sel) = reorder_lesson_in_chapter(&mut lessons, 0, 0, 2, 0, other_sel);
        assert!(changed);
        assert_eq!(next_sel, other_sel);
    }

    #[test]
    fn course_settings_split_breakpoint_guards_narrow_viewports() {
        assert!(!course_settings_horizontal_split(760.0));
        assert!(!course_settings_horizontal_split(1079.0));
        assert!(course_settings_horizontal_split(1080.0));
        assert!(course_settings_horizontal_split(1440.0));
    }

    #[test]
    fn hex_color_validation_accepts_valid_and_rejects_invalid() {
        assert!(is_valid_hex_color("#22d3ee"));
        assert!(is_valid_hex_color("#000000"));
        assert!(is_valid_hex_color("#FFFFFF"));
        assert!(is_valid_hex_color("38bdf8"));
        assert!(!is_valid_hex_color(""));
        assert!(!is_valid_hex_color("#"));
        assert!(!is_valid_hex_color("#12345g"));
        assert!(!is_valid_hex_color("#zzzzzz"));
        assert!(!is_valid_hex_color("not-a-color"));
    }

    #[test]
    fn move_lesson_across_chapters_inserts_appends_and_remaps_selection() {
        let mut ch0 = sample_chapter("01", "Intro");
        ch0.lessons = vec![
            sample_lesson("c1l01", "01", "A"),
            sample_lesson("c1l02", "02", "B"),
            sample_lesson("c1l03", "03", "C"),
        ];
        let mut ch1 = sample_chapter("02", "Core");
        ch1.lessons = vec![
            sample_lesson("c2l01", "01", "X"),
            sample_lesson("c2l02", "02", "Y"),
        ];
        let ch2 = sample_chapter("03", "Empty");
        let mut chapters = vec![ch0, ch1, ch2];

        // No-ops: dropping onto own chapter header, self-drop, or OOB indices.
        assert!(!move_lesson_in_course(&mut chapters, 0, 0, 1, 0, None, None).0);
        assert!(!move_lesson_in_course(&mut chapters, 0, 0, 1, 0, Some(1), None).0);
        assert!(!move_lesson_in_course(&mut chapters, 0, 9, 0, 1, None, None).0);
        assert!(!move_lesson_in_course(&mut chapters, 0, 0, 9, 1, None, None).0);
        assert!(!move_lesson_in_course(&mut chapters, 0, 0, 0, 1, Some(9), None).0);

        // 1. Move B (0, 1) into chapter 1 at index 1 (before Y) while B itself is selected.
        let (changed, next_sel) = move_lesson_in_course(
            &mut chapters,
            0,
            0,
            1,
            1,
            Some(1),
            Some(Selection::Lesson {
                course_idx: 0,
                chapter_idx: 0,
                lesson_idx: 1,
            }),
        );
        assert!(changed);
        assert_eq!(
            chapters[0]
                .lessons
                .iter()
                .map(|l| l.id.as_str())
                .collect::<Vec<_>>(),
            vec!["c1l01", "c1l03"]
        );
        assert_eq!(
            chapters[1]
                .lessons
                .iter()
                .map(|l| l.id.as_str())
                .collect::<Vec<_>>(),
            vec!["c2l01", "c1l02", "c2l02"]
        );
        // Immutable id & number preserved
        assert_eq!(chapters[1].lessons[1].id, "c1l02");
        assert_eq!(chapters[1].lessons[1].number, "02");
        assert_eq!(
            next_sel,
            Some(Selection::Lesson {
                course_idx: 0,
                chapter_idx: 1,
                lesson_idx: 1,
            })
        );

        // 2. Move A (0, 0) into chapter 1 at index 0 while Y (1, 2) is selected -> Y shifts to (1, 3).
        let (changed, next_sel) = move_lesson_in_course(
            &mut chapters,
            0,
            0,
            0,
            1,
            Some(0),
            Some(Selection::Lesson {
                course_idx: 0,
                chapter_idx: 1,
                lesson_idx: 2,
            }),
        );
        assert!(changed);
        assert_eq!(
            next_sel,
            Some(Selection::Lesson {
                course_idx: 0,
                chapter_idx: 1,
                lesson_idx: 3,
            })
        );

        // 3. Append X (1, 1) onto empty chapter 2 header (None) while Y (1, 3) is selected -> Y shifts to (1, 2).
        let (changed, next_sel) = move_lesson_in_course(
            &mut chapters,
            0,
            1,
            1,
            2,
            None,
            Some(Selection::Lesson {
                course_idx: 0,
                chapter_idx: 1,
                lesson_idx: 3,
            }),
        );
        assert!(changed);
        assert_eq!(
            chapters[2]
                .lessons
                .iter()
                .map(|l| l.id.as_str())
                .collect::<Vec<_>>(),
            vec!["c2l01"]
        );
        assert_eq!(
            next_sel,
            Some(Selection::Lesson {
                course_idx: 0,
                chapter_idx: 1,
                lesson_idx: 2,
            })
        );

        // 4. Selection in another course is untouched.
        let other_course_sel = Some(Selection::Lesson {
            course_idx: 1,
            chapter_idx: 0,
            lesson_idx: 0,
        });
        let (changed, next_sel) =
            move_lesson_in_course(&mut chapters, 0, 2, 0, 0, None, other_course_sel);
        assert!(changed);
        assert_eq!(next_sel, other_course_sel);
        assert!(chapters[2].lessons.is_empty());
        assert_eq!(
            chapters[0]
                .lessons
                .iter()
                .map(|l| l.id.as_str())
                .collect::<Vec<_>>(),
            vec!["c1l03", "c2l01"]
        );
    }

    #[test]
    fn next_unique_lesson_id_avoids_collisions_across_chapters() {
        let mut ch0 = sample_chapter("01", "First");
        ch0.lessons = vec![sample_lesson("c2l01", "01", "Moved from Ch2")];
        let ch1 = sample_chapter("02", "Second");
        let chapters = vec![ch0, ch1];

        // Chapter 1 is empty, so naive local check would emit "c2l01", which collides with ch0!
        let (num, id) = next_unique_lesson_id(&chapters, 1);
        assert_eq!(num, 2);
        assert_eq!(id, "c2l02");
    }

    #[test]
    fn add_lesson_clones_predecessor_files_across_chapters() {
        let mut ch0 = sample_chapter("01", "Foundations");
        let mut prev = sample_lesson("c1l01", "01", "Boot");
        prev.files.insert(
            "src/theme.rs".to_string(),
            "pub const BG: u32 = 1;".to_string(),
        );
        prev.active_file = "src/theme.rs".to_string();
        ch0.lessons.push(prev);

        let ch1 = sample_chapter("02", "Widgets");
        let chapters = vec![ch0, ch1];

        let new_lesson = create_inherited_lesson(&chapters, 1);
        assert_eq!(new_lesson.files.len(), 2);
        assert_eq!(
            new_lesson.files.get("src/theme.rs").map(String::as_str),
            Some("pub const BG: u32 = 1;")
        );
        assert_eq!(new_lesson.active_file, "src/theme.rs");
        assert_eq!(new_lesson.source, "pub const BG: u32 = 1;");
        assert_eq!(
            new_lesson.project_files,
            vec!["src/main.rs", "src/theme.rs"]
        );
        assert!(!new_lesson.blank_slate);
    }

    #[test]
    fn blank_slate_keep_vs_reset_and_reattach_transitions() {
        let mut lesson = sample_lesson("c1l02", "02", "Theme");
        lesson.files.insert(
            "src/theme.rs".to_string(),
            "pub const BG: u32 = 2;".to_string(),
        );
        lesson.active_file = "src/theme.rs".to_string();

        // Keep snapshot as blank slate
        apply_blank_slate_transition(&mut lesson, true, false);
        assert!(lesson.blank_slate);
        assert_eq!(lesson.files.len(), 2);
        assert_eq!(lesson.active_file, "src/theme.rs");

        // Re-attach inheritance (non-destructive)
        apply_blank_slate_transition(&mut lesson, false, false);
        assert!(!lesson.blank_slate);
        assert_eq!(lesson.files.len(), 2);

        // Reset to empty starter
        apply_blank_slate_transition(&mut lesson, true, true);
        assert!(lesson.blank_slate);
        assert_eq!(lesson.files.len(), 1);
        assert_eq!(lesson.active_file, "src/main.rs");
        assert!(lesson.source.contains("fn main()"));
    }

    #[test]
    fn drag_reorder_detects_inherited_parent_change() {
        let mut ch0 = sample_chapter("01", "Intro");
        ch0.lessons = vec![
            sample_lesson("c1l01", "01", "A"),
            sample_lesson("c1l02", "02", "B"),
        ];
        let mut chapters = vec![ch0];
        assert_eq!(
            lesson_predecessor_label(&chapters, 0, 1).as_deref(),
            Some("C01 · L01")
        );

        let before = inheritance_parent_snapshot(&chapters);
        let (changed, _) = reorder_lesson_in_chapter(&mut chapters[0].lessons, 0, 0, 1, 0, None);
        assert!(changed);
        let after = inheritance_parent_snapshot(&chapters);
        assert_ne!(before, after);
    }

    #[test]
    fn flush_source_if_present_never_resurrects_deleted_file() {
        let mut lesson = sample_lesson("c1l01", "01", "Boot");
        assert!(!flush_source_if_present(
            &mut lesson,
            "src/deleted.rs",
            "stale buffer from another file"
        ));
        assert!(!lesson.files.contains_key("src/deleted.rs"));
        assert_eq!(lesson.files.len(), 1);

        // Existing file updates cleanly and syncs legacy source
        assert!(flush_source_if_present(
            &mut lesson,
            "src/main.rs",
            "fn main() { println!(\"updated\"); }"
        ));
        assert_eq!(lesson.source, "fn main() { println!(\"updated\"); }");

        // No-op when unchanged
        assert!(!flush_source_if_present(
            &mut lesson,
            "src/main.rs",
            "fn main() { println!(\"updated\"); }"
        ));
    }

    #[test]
    fn initial_sidebar_visibility_respects_narrow_viewports() {
        assert_eq!(initial_sidebar_visibility(800.0), (false, false));
        assert_eq!(initial_sidebar_visibility(960.0), (true, false));
        assert_eq!(initial_sidebar_visibility(1280.0), (true, true));
    }
}
