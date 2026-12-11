//! Optional local Rust tooling for the free-code challenge editor.
use crate::{CodeStepApp, shortcuts, vim_edit::Mode};
use codestep::rust_tools::RustTools;
use gpui::{
    Context, Div, EntityInputHandler as _, Focusable as _, ImageSource, KeyDownEvent, Keystroke,
    ScrollHandle, Task, Window, div, prelude::*, px,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::input::RopeExt as _;
use gpui_component::notification::Notification;
use gpui_component::scroll::ScrollableElement as _;
use gpui_component::text::{MarkdownExtensions, TextView};
use gpui_component::{Disableable as _, Sizable as _, WindowExt as _};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tool {
    Docs,
    Format,
}

pub(super) struct EditorJob {
    tool: Tool,
    _task: Task<()>,
}

impl CodeStepApp {
    pub(crate) fn route_challenge_tool_key(
        &mut self,
        key: &Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(editor) = self.challenge.editor.as_ref() else {
            return false;
        };
        if self.settings_open
            || self.selector_open
            || window.has_active_dialog(cx)
            || !editor.read(cx).focus_handle(cx).is_focused(window)
        {
            return false;
        }
        if shortcuts::is_challenge_docs_key(key) {
            self.open_challenge_docs(window, cx);
        } else if shortcuts::is_challenge_format_key(key) {
            self.start_editor_tool(Tool::Format, window, cx);
        } else {
            return false;
        }
        true
    }

    pub(crate) fn open_challenge_docs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.start_editor_tool(Tool::Docs, window, cx);
    }

    pub(super) fn render_editor_tools(&self, cx: &mut Context<Self>) -> Div {
        let busy = self.challenge.editor_job.as_ref().map(|job| job.tool);
        let disabled = busy.is_some() || self.terminal_running;
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap_1()
            .child(
                Button::new("challenge-docs")
                    .rounded(px(0.0))
                    .ghost()
                    .xsmall()
                    .disabled(disabled)
                    .label(if busy == Some(Tool::Docs) {
                        "Looking up…"
                    } else {
                        "Docs"
                    })
                    .accessibility_label("Show Rust documentation at the cursor")
                    .tooltip("Rust documentation at the cursor (F1 or K in Vim Normal mode)")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_challenge_docs(window, cx);
                    })),
            )
            .child(
                Button::new("challenge-format")
                    .rounded(px(0.0))
                    .ghost()
                    .xsmall()
                    .disabled(disabled)
                    .label(if busy == Some(Tool::Format) {
                        "Formatting…"
                    } else {
                        "Format"
                    })
                    .accessibility_label("Format the Rust draft")
                    .tooltip("Format with rustfmt (Alt+Shift+F)")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.start_editor_tool(Tool::Format, window, cx);
                    })),
            )
    }

    fn start_editor_tool(&mut self, tool: Tool, window: &mut Window, cx: &mut Context<Self>) {
        if self.settings_open
            || self.selector_open
            || self.terminal_running
            || self.challenge.editor_job.is_some()
            || window.has_active_dialog(cx)
        {
            return;
        }
        if tool == Tool::Format
            && self.challenge_vim_enabled()
            && self.challenge.vim_mode != Mode::Normal
        {
            window.push_notification(
                Notification::info("Return to Vim Normal mode before formatting."),
                cx,
            );
            return;
        }
        let Some(editor) = self.challenge.editor.as_ref() else {
            return;
        };
        let state = editor.read(cx);
        let source = state.value().to_string();
        if source.trim().is_empty() {
            window.push_notification(Notification::info("Write some Rust in main.rs first."), cx);
            return;
        }
        let cursor = state.cursor();
        let editor_id = editor.entity_id();
        window.focus(&state.focus_handle(cx), cx);
        let input = source.clone();
        let task = cx.spawn_in(window, async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    match tool {
                        Tool::Docs => RustTools::hover(input, cursor),
                        Tool::Format => RustTools::format(input).map(Some),
                    }
                })
                .await;
            let _ = this.update_in(cx, |view, window, cx| {
                view.challenge.editor_job = None;
                cx.notify();
                let Some(editor) = view
                    .challenge
                    .editor
                    .clone()
                    .filter(|editor| editor.entity_id() == editor_id)
                else {
                    return;
                };
                if view.settings_open
                    || view.selector_open
                    || view.terminal_running
                    || window.has_active_dialog(cx)
                {
                    return;
                }
                let state = editor.read(cx);
                if !state.focus_handle(cx).is_focused(window)
                    || state.value().as_ref() != source.as_str()
                    || (tool == Tool::Docs && state.cursor() != cursor)
                    || (tool == Tool::Format
                        && view.challenge_vim_enabled()
                        && view.challenge.vim_mode != Mode::Normal)
                {
                    return;
                }
                match (tool, result) {
                    (Tool::Docs, Ok(Some(markdown))) if !markdown.trim().is_empty() => {
                        show_docs(markdown, window, cx);
                    }
                    (Tool::Docs, Ok(_)) => window.push_notification(
                        Notification::info("No Rust documentation at this cursor position."),
                        cx,
                    ),
                    (Tool::Format, Ok(Some(formatted))) if formatted != source => {
                        editor.update(cx, |state, cx| {
                            // Use a native edit so one Undo restores the draft.
                            // Keep the cursor near the same line/column after spacing changes.
                            let mut pos = state.cursor_position();
                            let whole = 0..state.text().len_utf16();
                            state.set_cursor_position(pos, window, cx);
                            state.replace_text_in_range(Some(whole), &formatted, window, cx);
                            pos.line = pos
                                .line
                                .min(state.text().lines_len().saturating_sub(1) as u32);
                            let offset = state.text().position_to_offset(&pos);
                            let pos = state.text().offset_to_position(offset);
                            state.set_cursor_position(pos, window, cx);
                        });
                        window.push_notification(
                            Notification::success("Formatted with rustfmt."),
                            cx,
                        );
                    }
                    (Tool::Format, Ok(_)) => window.push_notification(
                        Notification::info("The draft is already formatted."),
                        cx,
                    ),
                    (_, Err(error)) => {
                        window.push_notification(Notification::warning(error), cx);
                    }
                }
            });
        });
        self.challenge.editor_job = Some(EditorJob { tool, _task: task });
        cx.notify();
    }
}

fn show_docs(markdown: String, window: &mut Window, cx: &mut Context<CodeStepApp>) {
    let scroll = ScrollHandle::new();
    let focus = cx.focus_handle();
    let startup_focus = focus.clone();
    window.open_dialog(cx, move |dialog, window, _| {
        let width = (window.rem_size() * 42.).min(window.viewport_size().width - px(32.));
        let max_height = window.viewport_size().height * 0.52;
        dialog
            .title("Rust documentation")
            .width(width)
            .rounded_none()
            .centered()
            .child(
                div()
                    .id("challenge-rust-docs")
                    .min_w_0()
                    .max_h(max_height)
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    .vertical_scrollbar(&scroll)
                    .track_focus(&focus)
                    .tab_index(0)
                    .on_key_down({
                        let scroll = scroll.clone();
                        move |event: &KeyDownEvent, window, cx| {
                            let delta = match event.keystroke.key.as_str() {
                                "up" => px(28.),
                                "down" => px(-28.),
                                "pageup" => max_height,
                                "pagedown" => -max_height,
                                _ => return,
                            };
                            let mut offset = scroll.offset();
                            offset.y = (offset.y + delta).clamp(-scroll.max_offset().y, px(0.));
                            scroll.set_offset(offset);
                            window.refresh();
                            cx.stop_propagation();
                        }
                    })
                    .child(
                        TextView::markdown("rust-doc", markdown.clone())
                            .markdown_extensions(MarkdownExtensions::default().raw_html(false))
                            .image_source(|_| ImageSource::Custom(Arc::new(|_, _| None))),
                    ),
            )
    });
    window.defer(cx, move |window, cx| window.focus(&startup_focus, cx));
}
