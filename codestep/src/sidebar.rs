use crate::CodeStepApp;
use crate::curriculum::LessonData;
use crate::diff::FileDiffStatus;
use crate::glossary::palette;
use crate::layout::{LayoutMetrics, ScreenTier};
use gpui::{Context, FontWeight, IntoElement, SharedString, div, prelude::*, px, rgb, rgba};
use gpui_component::scroll::ScrollableElement as _;
use gpui_component::{Icon, IconName, Sizable as _};
use std::collections::BTreeSet;

impl CodeStepApp {
    pub(crate) fn render_sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let course = self.active_course();
        let project_root = course.project_root_name().to_string();
        let lesson = self.current_lesson();
        let viewed_file = self
            .viewing_file
            .as_deref()
            .unwrap_or(self.active_typing_file.as_str());
        let root_open = !self.collapsed_dirs.contains(&project_root);
        let src_open = !self.collapsed_dirs.contains("src");
        let tests_open = !self.collapsed_dirs.contains("tests");

        let mut all_files: BTreeSet<String> = lesson.project_files.iter().cloned().collect();
        for path in lesson.resolved_files().into_keys() {
            all_files.insert(path);
        }
        for (path, status) in &self.file_diff_statuses {
            if *status == FileDiffStatus::Deleted {
                all_files.insert(path.clone());
            }
        }
        let all_files: Vec<String> = all_files.into_iter().collect();

        let src_files: Vec<&str> = all_files
            .iter()
            .map(String::as_str)
            .filter(|f| f.starts_with("src/"))
            .collect();
        let test_files: Vec<&str> = all_files
            .iter()
            .map(String::as_str)
            .filter(|f| f.starts_with("tests/"))
            .collect();
        let root_files: Vec<&str> = all_files
            .iter()
            .map(String::as_str)
            .filter(|f| !f.contains('/'))
            .collect();
        let other_files: Vec<&str> = all_files
            .iter()
            .map(String::as_str)
            .filter(|f| f.contains('/') && !f.starts_with("src/") && !f.starts_with("tests/"))
            .collect();

        let file_count = all_files.len();

        div()
            .id("project-sidebar")
            .size_full()
            .p_3()
            .rounded_xl()
            .bg(rgb(palette::BG_CARD))
            .border_1()
            .border_color(rgb(palette::BORDER_SUBTLE))
            .flex()
            .flex_col()
            .gap_2()
            .overflow_y_scrollbar()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .px_1()
                    .pb_2()
                    .border_b_1()
                    .border_color(rgb(palette::BORDER_SUBTLE))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette::TEXT_MUTED))
                            .child("PROJECT"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(palette::TEXT_DIM))
                            .child(format!("{file_count} files")),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_0p5()
                    .child(self.render_tree_dir_row(
                        &project_root,
                        &project_root,
                        root_open,
                        true,
                        cx,
                    ))
                    .when(root_open, |el| {
                        el.child(
                            div()
                                .ml_2p5()
                                .pl_2()
                                .border_l_1()
                                .border_color(rgb(palette::BORDER_SUBTLE))
                                .flex()
                                .flex_col()
                                .gap_0p5()
                                .when(!src_files.is_empty(), |el| {
                                    el.child(
                                        self.render_tree_dir_row("src", "src", src_open, false, cx),
                                    )
                                    .when(src_open, |el| {
                                        el.child(
                                            div()
                                                .ml_2p5()
                                                .pl_2()
                                                .border_l_1()
                                                .border_color(rgb(palette::BORDER_SUBTLE))
                                                .flex()
                                                .flex_col()
                                                .gap_0p5()
                                                .children(src_files.iter().map(|&file| {
                                                    let name =
                                                        file.strip_prefix("src/").unwrap_or(file);
                                                    self.render_tree_file_row(
                                                        file,
                                                        name,
                                                        viewed_file == file,
                                                        self.file_sessions.contains_key(file),
                                                        cx,
                                                    )
                                                })),
                                        )
                                    })
                                })
                                .when(!test_files.is_empty(), |el| {
                                    el.child(self.render_tree_dir_row(
                                        "tests", "tests", tests_open, false, cx,
                                    ))
                                    .when(tests_open, |el| {
                                        el.child(
                                            div()
                                                .ml_2p5()
                                                .pl_2()
                                                .border_l_1()
                                                .border_color(rgb(palette::BORDER_SUBTLE))
                                                .flex()
                                                .flex_col()
                                                .gap_0p5()
                                                .children(test_files.iter().map(|&file| {
                                                    let name =
                                                        file.strip_prefix("tests/").unwrap_or(file);
                                                    self.render_tree_file_row(
                                                        file,
                                                        name,
                                                        viewed_file == file,
                                                        self.file_sessions.contains_key(file),
                                                        cx,
                                                    )
                                                })),
                                        )
                                    })
                                })
                                .children(other_files.iter().map(|&file| {
                                    self.render_tree_file_row(
                                        file,
                                        file,
                                        viewed_file == file,
                                        self.file_sessions.contains_key(file),
                                        cx,
                                    )
                                }))
                                .children(root_files.iter().map(|&file| {
                                    self.render_tree_file_row(
                                        file,
                                        file,
                                        viewed_file == file,
                                        self.file_sessions.contains_key(file),
                                        cx,
                                    )
                                })),
                        )
                    }),
            )
    }

    fn render_tree_dir_row(
        &self,
        dir_key: &str,
        label: &str,
        is_open: bool,
        is_root: bool,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let id: SharedString = format!("tree-dir-{dir_key}").into();
        let dir_key_owned = dir_key.to_string();
        let label_owned = label.to_string();

        div()
            .id(id)
            .h(px(24.0))
            .px_1p5()
            .rounded_md()
            .cursor_pointer()
            .hover(|s| s.bg(rgba(0xffffff0a)))
            .on_click(cx.listener(move |this, _, window, cx| {
                if !this.collapsed_dirs.remove(&dir_key_owned) {
                    this.collapsed_dirs.insert(dir_key_owned.clone());
                }
                window.focus(&this.focus_handle, cx);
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
                Icon::new(if is_open {
                    IconName::FolderOpen
                } else {
                    IconName::Folder
                })
                .xsmall()
                .text_color(rgb(if is_root {
                    palette::ACCENT_CYAN
                } else {
                    palette::ACCENT_SKY
                })),
            )
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .truncate()
                    .text_xs()
                    .font_weight(if is_root {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .text_color(rgb(if is_root {
                        palette::TEXT_TYPED
                    } else {
                        palette::TEXT_MUTED
                    }))
                    .child(label_owned),
            )
            .into_any_element()
    }

    fn render_tree_file_row(
        &self,
        full_path: &str,
        label: &str,
        is_viewed: bool,
        is_editable_file: bool,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let row_id: SharedString = format!("tree-file-{full_path}").into();
        let full_path_owned = full_path.to_string();
        let label_owned = label.to_string();
        let diff_status = self.file_diff_statuses.get(full_path).copied();
        let is_deleted = diff_status == Some(FileDiffStatus::Deleted);
        let has_compiler_err = self
            .compiler_error_map
            .get(full_path)
            .is_some_and(|v| !v.is_empty());
        let is_file_complete = self
            .file_sessions
            .get(full_path)
            .is_some_and(|s| s.stats().is_complete);
        let (icon_name, icon_color) = if label.ends_with(".rs") {
            (IconName::FileText, 0xf97316u32)
        } else if label.ends_with(".toml") {
            (IconName::Settings, palette::ACCENT_AMBER)
        } else {
            (IconName::File, palette::TEXT_DIM)
        };
        let badge = match diff_status {
            Some(FileDiffStatus::Added) => Some(("A", palette::ACCENT_EMERALD)),
            Some(FileDiffStatus::Modified) => Some(("M", palette::ACCENT_AMBER)),
            Some(FileDiffStatus::Deleted) => Some(("D", palette::TEXT_ERROR)),
            Some(FileDiffStatus::Unchanged) | None => None,
        };

        div()
            .id(row_id)
            .h(px(26.0))
            .px_2()
            .rounded_md()
            .cursor_pointer()
            .border_l_2()
            .border_color(if is_viewed {
                rgb(if is_editable_file {
                    palette::ACCENT_CYAN
                } else {
                    palette::ACCENT_AMBER
                })
            } else {
                rgba(0x00000000)
            })
            .bg(if is_viewed {
                rgba(palette::ACCENT_CYAN_HOVER)
            } else {
                rgba(0x00000000)
            })
            .hover(|s| if is_viewed { s } else { s.bg(rgba(0xffffff08)) })
            .on_click(cx.listener(move |this, _, window, cx| {
                this.open_project_file(&full_path_owned, window, cx);
            }))
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap_1p5()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .min_w_0()
                    .flex_1()
                    .gap_2()
                    .child(Icon::new(icon_name).xsmall().text_color(rgb(icon_color)))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_xs()
                            .when(is_deleted, |el| el.line_through())
                            .font_weight(if is_viewed {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            })
                            .text_color(rgb(if has_compiler_err {
                                palette::TEXT_ERROR
                            } else if is_deleted {
                                palette::TEXT_DIM
                            } else if is_viewed {
                                palette::TEXT_TYPED
                            } else {
                                palette::TEXT_MUTED
                            }))
                            .child(label_owned),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .flex_shrink_0()
                    .gap_1()
                    .when(has_compiler_err, |el| {
                        el.child(
                            div()
                                .w(px(6.0))
                                .h(px(6.0))
                                .rounded_full()
                                .bg(rgb(palette::TEXT_ERROR)),
                        )
                    })
                    .when_some(badge, |el, (letter, color)| {
                        el.child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(color))
                                .child(letter),
                        )
                    })
                    .when(is_editable_file && !has_compiler_err, |el| {
                        el.child(div().w(px(6.0)).h(px(6.0)).rounded_full().bg(rgb(
                            if is_file_complete {
                                palette::ACCENT_EMERALD
                            } else {
                                palette::ACCENT_CYAN
                            },
                        )))
                    }),
            )
            .into_any_element()
    }

    pub(crate) fn render_lore_sidebar(
        &self,
        lesson: &LessonData,
        metrics: &LayoutMetrics,
    ) -> impl IntoElement {
        let lore_pad = if metrics.tier == ScreenTier::Compact {
            px(12.0)
        } else {
            px(16.0)
        };
        div()
            .id("lore-sidebar")
            .size_full()
            .p(lore_pad)
            .rounded_xl()
            .bg(rgb(palette::BG_CARD))
            .border_1()
            .border_color(rgb(palette::BORDER_SUBTLE))
            .flex()
            .flex_col()
            .gap_3()
            .overflow_y_scrollbar()
            .child(
                div()
                    .pb_2()
                    .border_b_1()
                    .border_color(rgb(palette::BORDER_SUBTLE))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(
                        Icon::new(IconName::BookOpen)
                            .small()
                            .text_color(rgb(palette::ACCENT_PURPLE)),
                    )
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette::ACCENT_PURPLE))
                            .child("BRIDGE COMMS"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2p5()
                    .children(lesson.lore.split("\n\n").map(|para| {
                        let color = if para.starts_with('[') {
                            palette::TEXT_DIM
                        } else if para.starts_with("VEX:") {
                            palette::ACCENT_CYAN
                        } else if para.starts_with("SERA") {
                            palette::ACCENT_AMBER
                        } else {
                            palette::TEXT_TYPED
                        };
                        div()
                            .text_sm()
                            .text_color(rgb(color))
                            .child(para.to_string())
                    })),
            )
    }
}
