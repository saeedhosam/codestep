use crate::{Selection, StudioApp};
use codestep::curriculum::{LessonData, validate_lesson_file_path, validate_lesson_file_set};
use codestep::diff::{FileDiffStatus, diff_file_statuses};
use codestep::glossary::palette;
use gpui::{
    Context, FontWeight, IntoElement, Render, SharedString, Window, div, prelude::*, px, rgb, rgba,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::scroll::ScrollableElement as _;
use gpui_component::{Icon, IconName, Sizable as _};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FileGitStatus {
    Added,
    Modified,
    Deleted,
    Inherited,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FileTreeEntry {
    pub path: String,
    pub name: String,
    pub status: FileGitStatus,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct FileTreeDir {
    pub full_path: String,
    pub dirs: BTreeMap<String, FileTreeDir>,
    pub files: Vec<FileTreeEntry>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ResolvedFileTree {
    pub root: FileTreeDir,
    pub file_count: usize,
    pub changed_count: usize,
    pub statuses: BTreeMap<String, FileGitStatus>,
}

#[derive(Clone)]
struct DragLessonFile {
    path: String,
    label: SharedString,
}

struct DragFileGhost {
    label: SharedString,
}

impl Render for DragFileGhost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .px_2p5()
            .py_1()
            .rounded_md()
            .bg(rgb(palette::BG_CARD))
            .border_1()
            .border_color(rgb(palette::ACCENT_CYAN))
            .shadow_md()
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(palette::TEXT_TYPED))
            .whitespace_nowrap()
            .child(self.label.clone())
    }
}

/// Keeps legacy single-file fields (`source`, `project_files`) in lockstep with `lesson.files`
/// and `lesson.active_file`.
pub(crate) fn sync_lesson_legacy_fields(lesson: &mut LessonData) {
    if lesson.files.is_empty() {
        let active = if lesson.active_file.trim().is_empty() {
            "src/main.rs".to_string()
        } else {
            lesson.active_file.clone()
        };
        lesson.files.insert(active.clone(), lesson.source.clone());
        lesson.active_file = active;
    }

    if !lesson.files.contains_key(&lesson.active_file) {
        if lesson.files.contains_key("src/main.rs") {
            lesson.active_file = "src/main.rs".to_string();
        } else if let Some(first) = lesson.files.keys().next().cloned() {
            lesson.active_file = first;
        }
    }

    lesson.source = lesson
        .files
        .get(&lesson.active_file)
        .cloned()
        .unwrap_or_default();
    lesson.project_files = lesson.files.keys().cloned().collect();
}

pub(crate) fn add_lesson_file(
    lesson: &mut LessonData,
    raw_path: &str,
    content: String,
) -> Result<String, String> {
    let clean = validate_lesson_file_path(raw_path)?;
    let mut candidate = lesson.resolved_files();
    if candidate.contains_key(&clean) {
        return Err(format!("File '{clean}' already exists in this lesson."));
    }
    candidate.insert(clean.clone(), content);
    validate_lesson_file_set(&candidate)?;
    lesson.files = candidate;
    sync_lesson_legacy_fields(lesson);
    Ok(clean)
}

pub(crate) fn rename_lesson_file(
    lesson: &mut LessonData,
    old_path: &str,
    new_raw_path: &str,
) -> Result<String, String> {
    let new_path = validate_lesson_file_path(new_raw_path)?;
    if new_path == old_path {
        return Ok(new_path);
    }
    let mut candidate = lesson.resolved_files();
    let Some(content) = candidate.remove(old_path) else {
        return Err(format!("File '{old_path}' does not exist."));
    };
    if candidate.contains_key(&new_path) {
        return Err(format!("File '{new_path}' already exists in this lesson."));
    }
    candidate.insert(new_path.clone(), content);
    validate_lesson_file_set(&candidate)?;
    lesson.files = candidate;
    if lesson.active_file == old_path {
        lesson.active_file = new_path.clone();
    }
    sync_lesson_legacy_fields(lesson);
    Ok(new_path)
}

pub(crate) fn delete_lesson_file(lesson: &mut LessonData, path: &str) -> Result<String, String> {
    let mut candidate = lesson.resolved_files();
    if !candidate.contains_key(path) {
        return Err(format!("File '{path}' does not exist."));
    }
    if candidate.len() <= 1 {
        return Err("A lesson must keep at least one file.".to_string());
    }
    candidate.remove(path);
    lesson.files = candidate;
    if lesson.active_file == path {
        if lesson.files.contains_key("src/main.rs") {
            lesson.active_file = "src/main.rs".to_string();
        } else if let Some(first) = lesson.files.keys().next().cloned() {
            lesson.active_file = first;
        }
    }
    sync_lesson_legacy_fields(lesson);
    Ok(lesson.active_file.clone())
}

pub(crate) fn move_lesson_file_to_folder(
    lesson: &mut LessonData,
    file_path: &str,
    target_folder: &str,
) -> Result<String, String> {
    let filename = file_path.rsplit('/').next().unwrap_or(file_path);
    let trimmed_folder = target_folder.trim_matches('/');
    let dest = if trimmed_folder.is_empty() {
        filename.to_string()
    } else {
        format!("{trimmed_folder}/{filename}")
    };
    rename_lesson_file(lesson, file_path, &dest)
}

pub(crate) fn set_lesson_target_file(lesson: &mut LessonData, path: &str) -> Result<(), String> {
    let resolved = lesson.resolved_files();
    if !resolved.contains_key(path) {
        return Err(format!("File '{path}' does not exist in this lesson."));
    }
    lesson.files = resolved;
    lesson.active_file = path.to_string();
    sync_lesson_legacy_fields(lesson);
    Ok(())
}

pub(crate) fn build_resolved_file_tree(
    current: &BTreeMap<String, String>,
    previous: &BTreeMap<String, String>,
    blank_slate: bool,
) -> ResolvedFileTree {
    let raw_statuses = diff_file_statuses(previous, current, blank_slate);
    let mut statuses: BTreeMap<String, FileGitStatus> = BTreeMap::new();
    let mut changed_count = 0usize;

    for (path, diff_status) in raw_statuses {
        let status = match diff_status {
            FileDiffStatus::Added => {
                changed_count += 1;
                FileGitStatus::Added
            }
            FileDiffStatus::Modified => {
                changed_count += 1;
                FileGitStatus::Modified
            }
            FileDiffStatus::Deleted => {
                changed_count += 1;
                FileGitStatus::Deleted
            }
            FileDiffStatus::Unchanged => FileGitStatus::Inherited,
        };
        statuses.insert(path, status);
    }

    let mut root = FileTreeDir::default();
    for (path, &status) in &statuses {
        let parts: Vec<&str> = path.split('/').collect();
        let mut cursor = &mut root;
        let mut prefix = String::new();
        for (i, part) in parts.iter().enumerate() {
            if i + 1 == parts.len() {
                cursor.files.push(FileTreeEntry {
                    path: path.clone(),
                    name: (*part).to_string(),
                    status,
                });
            } else {
                if !prefix.is_empty() {
                    prefix.push('/');
                }
                prefix.push_str(part);
                let dir_full = prefix.clone();
                cursor = cursor
                    .dirs
                    .entry((*part).to_string())
                    .or_insert_with(|| FileTreeDir {
                        full_path: dir_full,
                        ..Default::default()
                    });
            }
        }
    }

    ResolvedFileTree {
        root,
        file_count: current.len(),
        changed_count,
        statuses,
    }
}

fn file_icon_glyph(name: &str) -> (&'static str, u32) {
    if name.ends_with(".rs") {
        ("\u{e7a8}", 0xf97316)
    } else if name.ends_with(".toml") {
        ("\u{e615}", palette::ACCENT_AMBER)
    } else if name.ends_with(".md") {
        ("\u{e73e}", palette::ACCENT_SKY)
    } else if name.ends_with(".json") {
        ("\u{e60b}", palette::ACCENT_AMBER)
    } else {
        ("\u{f15b}", palette::TEXT_DIM)
    }
}

fn status_badge(status: FileGitStatus) -> (&'static str, u32) {
    match status {
        FileGitStatus::Added => ("A", palette::ACCENT_EMERALD),
        FileGitStatus::Modified => ("M", palette::ACCENT_AMBER),
        FileGitStatus::Deleted => ("D", palette::TEXT_ERROR),
        FileGitStatus::Inherited => ("·", palette::TEXT_DIM),
    }
}

impl StudioApp {
    pub(crate) fn render_lesson_file_tree(
        &self,
        course_idx: usize,
        chapter_idx: usize,
        lesson_idx: usize,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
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

        let project_root = course.bundle.project_root_name().to_string();
        let tree = self.cached_file_tree(course_idx, chapter_idx, lesson_idx);
        let active_target = lesson.active_file.clone();
        let editing_file = self
            .active_edit_file
            .clone()
            .unwrap_or_else(|| lesson.active_file.clone());
        let root_open = !self.collapsed_file_dirs.contains("");

        let children_els = self.render_dir_contents(
            &tree.root,
            &editing_file,
            &active_target,
            course_idx,
            chapter_idx,
            lesson_idx,
            cx,
        );

        let root_row = div()
            .id("st-ft-root")
            .h(px(24.0))
            .px_1p5()
            .rounded_md()
            .border_1()
            .border_color(rgba(0x00000000))
            .cursor_pointer()
            .hover(|s| s.bg(rgba(0xffffff0a)))
            .can_drop(|any, _, _| {
                any.downcast_ref::<DragLessonFile>()
                    .is_some_and(|d| d.path.contains('/'))
            })
            .drag_over::<DragLessonFile>(|style, _, _, _| {
                style
                    .bg(rgba(palette::ACCENT_CYAN_HOVER))
                    .border_1()
                    .border_color(rgb(palette::ACCENT_CYAN))
            })
            .on_drop(cx.listener(move |this, d: &DragLessonFile, _, cx| {
                this.move_file_to_folder(course_idx, chapter_idx, lesson_idx, &d.path, "", cx);
            }))
            .on_click(cx.listener(|this, _, _, cx| {
                if !this.collapsed_file_dirs.remove("") {
                    this.collapsed_file_dirs.insert(String::new());
                }
                cx.notify();
            }))
            .flex()
            .flex_row()
            .items_center()
            .gap_1p5()
            .child(
                Icon::new(if root_open {
                    IconName::ChevronDown
                } else {
                    IconName::ChevronRight
                })
                .xsmall()
                .text_color(rgb(palette::TEXT_DIM)),
            )
            .child(
                div()
                    .font_family("JetBrainsMono Nerd Font")
                    .text_xs()
                    .text_color(rgb(palette::ACCENT_CYAN))
                    .whitespace_nowrap()
                    .flex_shrink_0()
                    .child(if root_open { "\u{f07c}" } else { "\u{f07b}" }),
            )
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .truncate()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(palette::TEXT_TYPED))
                    .child(project_root),
            );

        div()
            .id("studio-file-tree")
            .size_full()
            .p_3()
            .rounded_xl()
            .bg(rgb(palette::BG_CARD))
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
                    .pb_2()
                    .border_b_1()
                    .border_color(rgb(palette::BORDER_SUBTLE))
                    .flex_shrink_0()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette::TEXT_MUTED))
                                    .child(format!("FILES ({})", tree.file_count)),
                            )
                            .child(div().text_xs().text_color(rgb(palette::TEXT_DIM)).child(
                                if tree.changed_count == 0 {
                                    "No changes vs prev".to_string()
                                } else {
                                    format!("{} changed · drag to move", tree.changed_count)
                                },
                            )),
                    )
                    .child(
                        Button::new("st-add-file-btn")
                            .success()
                            .xsmall()
                            .icon(IconName::Plus)
                            .label("File")
                            .tooltip("Create a new file in this lesson")
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.open_add_file_dialog(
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
                    .id("studio-file-tree-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scrollbar()
                    .flex()
                    .flex_col()
                    .gap_0p5()
                    .child(root_row)
                    .when(root_open, |col| {
                        col.child(
                            div()
                                .ml_2()
                                .pl_1p5()
                                .border_l_1()
                                .border_color(rgb(palette::BORDER_SUBTLE))
                                .flex()
                                .flex_col()
                                .gap_0p5()
                                .children(children_els),
                        )
                    }),
            )
            .into_any_element()
    }

    #[allow(clippy::too_many_arguments)]
    fn render_dir_contents(
        &self,
        dir: &FileTreeDir,
        editing_file: &str,
        active_target: &str,
        course_idx: usize,
        chapter_idx: usize,
        lesson_idx: usize,
        cx: &mut Context<Self>,
    ) -> Vec<gpui::AnyElement> {
        let mut rows = Vec::new();

        for (dir_name, child_dir) in &dir.dirs {
            let full_path = child_dir.full_path.clone();
            let is_open = !self.collapsed_file_dirs.contains(&full_path);
            let row_id: SharedString = format!("st-ft-dir-{full_path}").into();
            let toggle_path = full_path.clone();
            let drop_folder = full_path.clone();
            let drop_folder_check = full_path.clone();
            let label = dir_name.clone();

            let nested = if is_open {
                self.render_dir_contents(
                    child_dir,
                    editing_file,
                    active_target,
                    course_idx,
                    chapter_idx,
                    lesson_idx,
                    cx,
                )
            } else {
                Vec::new()
            };

            rows.push(
                div()
                    .flex()
                    .flex_col()
                    .gap_0p5()
                    .child(
                        div()
                            .id(row_id)
                            .h(px(24.0))
                            .px_1p5()
                            .rounded_md()
                            .border_1()
                            .border_color(rgba(0x00000000))
                            .cursor_pointer()
                            .hover(|s| s.bg(rgba(0xffffff0a)))
                            .can_drop(move |any, _, _| {
                                any.downcast_ref::<DragLessonFile>().is_some_and(|d| {
                                    let current_parent =
                                        d.path.rsplit_once('/').map(|(p, _)| p).unwrap_or("");
                                    current_parent != drop_folder_check
                                })
                            })
                            .drag_over::<DragLessonFile>(|style, _, _, _| {
                                style
                                    .bg(rgba(palette::ACCENT_CYAN_HOVER))
                                    .border_1()
                                    .border_color(rgb(palette::ACCENT_CYAN))
                            })
                            .on_drop(cx.listener(move |this, d: &DragLessonFile, _, cx| {
                                this.move_file_to_folder(
                                    course_idx,
                                    chapter_idx,
                                    lesson_idx,
                                    &d.path,
                                    &drop_folder,
                                    cx,
                                );
                            }))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if !this.collapsed_file_dirs.remove(&toggle_path) {
                                    this.collapsed_file_dirs.insert(toggle_path.clone());
                                }
                                cx.notify();
                            }))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_1p5()
                            .child(
                                Icon::new(if is_open {
                                    IconName::ChevronDown
                                } else {
                                    IconName::ChevronRight
                                })
                                .xsmall()
                                .text_color(rgb(palette::TEXT_DIM)),
                            )
                            .child(
                                div()
                                    .font_family("JetBrainsMono Nerd Font")
                                    .text_xs()
                                    .text_color(rgb(palette::ACCENT_SKY))
                                    .whitespace_nowrap()
                                    .flex_shrink_0()
                                    .child(if is_open { "\u{f07c}" } else { "\u{f07b}" }),
                            )
                            .child(
                                div()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(palette::TEXT_MUTED))
                                    .child(label),
                            ),
                    )
                    .when(is_open, |col| {
                        col.child(
                            div()
                                .ml_2()
                                .pl_1p5()
                                .border_l_1()
                                .border_color(rgb(palette::BORDER_SUBTLE))
                                .flex()
                                .flex_col()
                                .gap_0p5()
                                .children(nested),
                        )
                    })
                    .into_any_element(),
            );
        }

        for entry in &dir.files {
            rows.push(self.render_file_row(
                entry,
                entry.path == editing_file,
                entry.path == active_target,
                course_idx,
                chapter_idx,
                lesson_idx,
                cx,
            ));
        }

        rows
    }

    #[allow(clippy::too_many_arguments)]
    fn render_file_row(
        &self,
        entry: &FileTreeEntry,
        is_selected: bool,
        is_target: bool,
        course_idx: usize,
        chapter_idx: usize,
        lesson_idx: usize,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let is_deleted = entry.status == FileGitStatus::Deleted;
        let row_id: SharedString = format!("st-ft-file-{}", entry.path).into();
        let group_id: SharedString = format!("st-ft-fg-{}", entry.path).into();
        let target_btn_id: SharedString = format!("st-ft-tgt-{}", entry.path).into();
        let rename_btn_id: SharedString = format!("st-ft-ren-{}", entry.path).into();
        let delete_btn_id: SharedString = format!("st-ft-del-{}", entry.path).into();
        let restore_btn_id: SharedString = format!("st-ft-rst-{}", entry.path).into();

        let (glyph, glyph_color) = file_icon_glyph(&entry.name);
        let (badge_txt, badge_color) = status_badge(entry.status);
        let has_compile_err = self.compile_error_map.contains_key(&entry.path);

        let click_path = entry.path.clone();
        let target_path = entry.path.clone();
        let rename_path = entry.path.clone();
        let delete_path = entry.path.clone();
        let restore_path = entry.path.clone();

        let mut row = div()
            .id(row_id)
            .group(group_id.clone())
            .relative()
            .h(px(26.0))
            .px_1p5()
            .rounded_md()
            .cursor_pointer()
            .border_l_2()
            .border_color(if is_selected && !is_deleted {
                rgb(palette::ACCENT_CYAN)
            } else {
                rgba(0x00000000)
            })
            .bg(if is_selected && !is_deleted {
                rgba(palette::ACCENT_CYAN_HOVER)
            } else {
                rgba(0x00000000)
            })
            .hover(|s| {
                if is_selected && !is_deleted {
                    s
                } else {
                    s.bg(rgba(0xffffff08))
                }
            });

        if !is_deleted {
            let drag = DragLessonFile {
                path: entry.path.clone(),
                label: entry.path.clone().into(),
            };
            row = row.cursor_grab().on_drag(drag, |d, _, _, cx| {
                cx.new(|_| DragFileGhost {
                    label: d.label.clone(),
                })
            });
        }

        row.on_click(cx.listener(move |this, _, window, cx| {
            if is_deleted {
                this.open_deleted_file_diff(&click_path, window, cx);
            } else {
                this.switch_edit_file(&click_path, window, cx);
            }
        }))
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_1()
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .min_w_0()
                .flex_1()
                .gap_1p5()
                .child(
                    div()
                        .font_family("JetBrainsMono Nerd Font")
                        .text_xs()
                        .text_color(rgb(if is_deleted {
                            palette::TEXT_ERROR
                        } else {
                            glyph_color
                        }))
                        .whitespace_nowrap()
                        .flex_shrink_0()
                        .child(glyph),
                )
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .truncate()
                        .text_xs()
                        .when(is_deleted, |el| el.line_through())
                        .font_weight(if is_selected && !is_deleted {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(rgb(if is_deleted || has_compile_err {
                            palette::TEXT_ERROR
                        } else if is_selected {
                            palette::TEXT_TYPED
                        } else {
                            palette::TEXT_MUTED
                        }))
                        .child(entry.name.clone()),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .flex_shrink_0()
                .gap_1()
                .when(is_target && !is_deleted, |el| {
                    el.child(
                        div()
                            .px_1()
                            .py(px(1.0))
                            .rounded_sm()
                            .bg(rgba(0x22d3ee24))
                            .border_1()
                            .border_color(rgb(palette::ACCENT_CYAN))
                            .text_color(rgb(palette::ACCENT_CYAN))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(9.0))
                            .whitespace_nowrap()
                            .flex_shrink_0()
                            .child("TARGET"),
                    )
                })
                .child(
                    div()
                        .font_family("JetBrainsMono Nerd Font")
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(badge_color))
                        .whitespace_nowrap()
                        .flex_shrink_0()
                        .child(badge_txt),
                ),
        )
        .child(
            div()
                .absolute()
                .right_1()
                .top_0()
                .bottom_0()
                .flex()
                .flex_row()
                .items_center()
                .gap_0p5()
                .px_0p5()
                .rounded_md()
                .bg(rgb(if is_selected && !is_deleted {
                    0x132936
                } else {
                    0x141a28
                }))
                .invisible()
                .group_hover(group_id, |s| s.visible())
                .when(is_deleted, |bar| {
                    bar.child(
                        Button::new(restore_btn_id)
                            .ghost()
                            .xsmall()
                            .icon(IconName::RefreshCw)
                            .tooltip("Restore file from predecessor")
                            .on_click(cx.listener(move |this, _, window, cx| {
                                cx.stop_propagation();
                                this.restore_deleted_file(
                                    course_idx,
                                    chapter_idx,
                                    lesson_idx,
                                    &restore_path,
                                    window,
                                    cx,
                                );
                            })),
                    )
                })
                .when(!is_deleted, |bar| {
                    bar.when(!is_target, |b| {
                        b.child(
                            Button::new(target_btn_id)
                                .ghost()
                                .xsmall()
                                .icon(IconName::Check)
                                .tooltip("Set as Learner Target")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.set_target_file(
                                        course_idx,
                                        chapter_idx,
                                        lesson_idx,
                                        &target_path,
                                        cx,
                                    );
                                })),
                        )
                    })
                    .child(
                        Button::new(rename_btn_id)
                            .ghost()
                            .xsmall()
                            .icon(IconName::FileText)
                            .tooltip("Rename / Move file")
                            .on_click(cx.listener(move |this, _, window, cx| {
                                cx.stop_propagation();
                                this.open_rename_file_dialog(
                                    course_idx,
                                    chapter_idx,
                                    lesson_idx,
                                    &rename_path,
                                    window,
                                    cx,
                                );
                            })),
                    )
                    .child(
                        Button::new(delete_btn_id)
                            .ghost()
                            .xsmall()
                            .icon(IconName::Close)
                            .tooltip("Delete file")
                            .on_click(cx.listener(move |this, _, window, cx| {
                                cx.stop_propagation();
                                this.confirm_delete_file(
                                    course_idx,
                                    chapter_idx,
                                    lesson_idx,
                                    &delete_path,
                                    window,
                                    cx,
                                );
                            })),
                    )
                }),
        )
        .into_any_element()
    }

    pub(crate) fn selected_lesson_indices(&self) -> Option<(usize, usize, usize)> {
        match self.selection {
            Some(Selection::Lesson {
                course_idx,
                chapter_idx,
                lesson_idx,
            }) => Some((course_idx, chapter_idx, lesson_idx)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_lesson() -> LessonData {
        LessonData {
            id: "c1l01".to_string(),
            number: "01".to_string(),
            title: "Boot".to_string(),
            subtitle: String::new(),
            active_file: "src/main.rs".to_string(),
            project_files: vec!["src/main.rs".to_string()],
            lore: String::new(),
            source: "fn main() {}".to_string(),
            files: BTreeMap::from([("src/main.rs".to_string(), "fn main() {}".to_string())]),
            blank_slate: false,
        }
    }

    #[test]
    fn add_rename_move_delete_lesson_files_keep_legacy_fields_in_sync() {
        let mut lesson = sample_lesson();

        // Add valid file
        let added = add_lesson_file(&mut lesson, "src/ui.rs", "pub fn ui() {}".to_string())
            .expect("valid add");
        assert_eq!(added, "src/ui.rs");
        assert_eq!(lesson.files.len(), 2);
        assert_eq!(lesson.project_files, vec!["src/main.rs", "src/ui.rs"]);

        // Reject invalid path / traversal / reserved Cargo.toml
        assert!(add_lesson_file(&mut lesson, "../evil.rs", String::new()).is_err());
        assert!(add_lesson_file(&mut lesson, "Cargo.toml", String::new()).is_err());
        assert!(add_lesson_file(&mut lesson, "src/UI.rs", String::new()).is_err());

        // Set target file
        set_lesson_target_file(&mut lesson, "src/ui.rs").unwrap();
        assert_eq!(lesson.active_file, "src/ui.rs");
        assert_eq!(lesson.source, "pub fn ui() {}");

        // Rename active target updates active_file
        let renamed = rename_lesson_file(&mut lesson, "src/ui.rs", "src/view.rs").unwrap();
        assert_eq!(renamed, "src/view.rs");
        assert_eq!(lesson.active_file, "src/view.rs");
        assert!(lesson.files.contains_key("src/view.rs"));
        assert!(!lesson.files.contains_key("src/ui.rs"));

        // Drag-to-move into subfolder
        let moved = move_lesson_file_to_folder(&mut lesson, "src/view.rs", "src/widgets").unwrap();
        assert_eq!(moved, "src/widgets/view.rs");
        assert_eq!(lesson.active_file, "src/widgets/view.rs");

        // Delete active target falls back to src/main.rs
        let fallback = delete_lesson_file(&mut lesson, "src/widgets/view.rs").unwrap();
        assert_eq!(fallback, "src/main.rs");
        assert_eq!(lesson.active_file, "src/main.rs");
        assert_eq!(lesson.source, "fn main() {}");

        // Cannot delete last remaining file
        assert!(delete_lesson_file(&mut lesson, "src/main.rs").is_err());
    }

    #[test]
    fn resolved_file_tree_classifies_added_modified_deleted_and_inherited() {
        let prev = BTreeMap::from([
            ("src/main.rs".to_string(), "fn main() {}".to_string()),
            ("src/old.rs".to_string(), "pub fn old() {}".to_string()),
            (
                "src/keep.rs".to_string(),
                "pub const K: u8 = 1;".to_string(),
            ),
        ]);
        let cur = BTreeMap::from([
            (
                "src/main.rs".to_string(),
                "fn main() { println!(\"hi\"); }".to_string(),
            ),
            (
                "src/keep.rs".to_string(),
                "pub const K: u8 = 1;".to_string(),
            ),
            ("src/new/mod.rs".to_string(), "pub fn n() {}".to_string()),
        ]);

        let tree = build_resolved_file_tree(&cur, &prev, false);
        assert_eq!(tree.file_count, 3);
        assert_eq!(tree.changed_count, 3);
        assert_eq!(
            tree.statuses.get("src/main.rs"),
            Some(&FileGitStatus::Modified)
        );
        assert_eq!(
            tree.statuses.get("src/keep.rs"),
            Some(&FileGitStatus::Inherited)
        );
        assert_eq!(
            tree.statuses.get("src/new/mod.rs"),
            Some(&FileGitStatus::Added)
        );
        assert_eq!(
            tree.statuses.get("src/old.rs"),
            Some(&FileGitStatus::Deleted)
        );
    }
}
