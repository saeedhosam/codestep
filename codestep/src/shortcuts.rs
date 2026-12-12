//! Application-wide help for the guided lesson keyboard controls.
use crate::{sandbox::guessing_game::CheckMode, workspace_chrome as chrome};
use gpui::{App, Div, FontWeight, Keystroke, Window, div, prelude::*, px};
use gpui_component::{ActiveTheme, ThemeColor, WindowExt};

pub const RUN_HINT: &str = "Run lesson (Ctrl+Enter)";
pub const CHALLENGE_TEST_HINT: &str = "Run visible tests (Ctrl+Enter)";
pub const CHALLENGE_SUBMIT_HINT: &str =
    "Check visible and any hidden cases, then record a pass (Ctrl+Shift+Enter)";
pub const NEXT_HINT: &str = "Next lesson (Ctrl+.)";
pub const TERMINAL_HINT: &str = "Toggle terminal (Ctrl+`)";
pub const PREVIEW_HINT: &str = "Toggle live preview (Ctrl+Shift+P)";
pub const GUIDE_HINT: &str = "Keyboard shortcuts (Ctrl+/)";

const LESSON: &[(&str, &str)] = &[
    ("Ctrl+Enter", "Run / restart lesson (also in terminal)"),
    ("Ctrl+`", "Toggle terminal"),
    ("Ctrl+Shift+P", "Toggle live preview (GPUI courses)"),
    (
        "1 / 2 / Enter",
        "Workshop popup: choose an answer or read the note",
    ),
    (
        "← / → / R",
        "Workshop popup: step through the model or retry",
    ),
    ("Space", "Borrow popup: move the last read"),
    ("[ / ]   ↓ / ↑", "Slice popup: adjust start and end"),
    ("P", "Workshop popup: replay with motion enabled"),
    (
        "Ctrl+1 / 2 / 3",
        "After coding: first answer, second answer, retry",
    ),
    ("Ctrl+,", "Previous lesson"),
    ("Ctrl+.", "Next lesson"),
];
const CHALLENGE: &[(&str, &str)] = &[
    ("Ctrl+Enter", "Run visible tests"),
    ("Ctrl+Shift+Enter", "Submit challenge"),
    ("F1 / K (Vim Normal)", "Rust docs at the cursor"),
    ("Ctrl+Space", "Request completions in the challenge editor"),
    ("Ctrl+Shift+Space", "Show the signature for this call"),
    (
        "F12 / Shift+F12",
        "Go to definition or find references in the draft",
    ),
    ("gd", "Vim · jump to the local definition"),
    (
        "v / V / Ctrl+V",
        "Vim · select characters, lines or a block",
    ),
    ("dd / yy / p", "Vim · delete a line, yank a line or paste"),
    (
        "Ctrl+W / Ctrl+U",
        "Vim Insert · delete a word or back to line start",
    ),
    ("% / gg / G", "Vim · matching pair, first line or last line"),
    (CHALLENGE_FORMAT_SHORTCUT, "Format the Rust draft"),
];
#[cfg(target_os = "macos")]
const CHALLENGE_FORMAT_SHORTCUT: &str = "Cmd+Shift+I";
#[cfg(target_os = "windows")]
const CHALLENGE_FORMAT_SHORTCUT: &str = "Alt+Shift+F";
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
const CHALLENGE_FORMAT_SHORTCUT: &str = "Ctrl+Shift+I";

const WINDOW: &[(&str, &str)] = &[
    ("Ctrl+scroll", "Zoom the whole app"),
    ("Ctrl+= / Ctrl+-", "Zoom in / out"),
    ("Ctrl+0", "Reset app zoom"),
];
const EDITING: &[(&str, &str)] = &[
    ("Drag + Ctrl+C", "Copy selected typed or prefilled code"),
    ("Tab", "Insert suggested text / indent"),
    ("Enter", "Next editable line"),
    ("Arrow keys", "Move the cursor"),
    ("Home / End", "Start / end of line"),
    ("Backspace / Del", "Delete a character"),
    ("Ctrl+W", "Delete previous word"),
    ("F2", "Read inline explanations for the active file"),
    ("Esc", "Close the current overlay"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LessonNavigation {
    Previous,
    Next,
}

pub(crate) fn lesson_navigation(keystroke: &Keystroke) -> Option<LessonNavigation> {
    let mods = &keystroke.modifiers;
    if !(mods.control || mods.platform) || mods.alt {
        return None;
    }
    match keystroke.key.as_str() {
        "," => Some(LessonNavigation::Previous),
        "." => Some(LessonNavigation::Next),
        _ => None,
    }
}

pub fn is_run_key(keystroke: &Keystroke) -> bool {
    let mods = &keystroke.modifiers;
    (mods.control || mods.platform) && !mods.alt && !mods.shift && keystroke.key == "enter"
}

/// Challenges deliberately use the displayed Control chords on every platform.
/// Keep this separate from lesson run, which also accepts Command on macOS.
pub(crate) fn challenge_action(keystroke: &Keystroke) -> Option<CheckMode> {
    let mods = &keystroke.modifiers;
    if !mods.control || mods.platform || mods.alt || mods.function || keystroke.key != "enter" {
        return None;
    }
    Some(if mods.shift {
        CheckMode::Submit
    } else {
        CheckMode::Test
    })
}

pub(crate) fn is_challenge_docs_key(keystroke: &Keystroke) -> bool {
    !keystroke.modifiers.modified() && keystroke.key == "f1"
}

pub(crate) fn is_challenge_format_key(keystroke: &Keystroke) -> bool {
    let (target, control, alt, platform) = if cfg!(target_os = "macos") {
        ("i", false, false, true)
    } else if cfg!(target_os = "windows") {
        ("f", false, true, false)
    } else {
        ("i", true, false, false)
    };
    let mods = &keystroke.modifiers;
    mods.shift
        && mods.control == control
        && mods.alt == alt
        && mods.platform == platform
        && !mods.function
        && keystroke.key.eq_ignore_ascii_case(target)
}

pub(crate) fn is_preview_toggle_key(keystroke: &Keystroke) -> bool {
    let mods = &keystroke.modifiers;
    (mods.control || mods.platform)
        && mods.shift
        && !mods.alt
        && keystroke.key.eq_ignore_ascii_case("p")
}

fn is_guide_key(keystroke: &Keystroke) -> bool {
    let mods = &keystroke.modifiers;
    (mods.control || mods.platform) && !mods.alt && !mods.shift && keystroke.key.as_str() == "/"
}

pub fn register(cx: &mut App) {
    // Intercept before embedded text editors can claim the shortcut.
    cx.intercept_keystrokes(|event, window, cx| {
        if is_guide_key(&event.keystroke) {
            show_guide(window, cx);
            cx.stop_propagation();
        }
    })
    .detach();
}

pub fn show_guide(window: &mut Window, cx: &mut App) {
    // Never replace another dialog or stack copies if the shortcut repeats.
    if window.has_active_dialog(cx) {
        return;
    }
    let font = chrome::workspace_font(cx);
    window.open_dialog(cx, move |dialog, window, cx| {
        let colors = &cx.theme().colors;
        let width = (window.rem_size() * 44.0).min(window.viewport_size().width - px(32.0));
        dialog
            .title("Keyboard shortcuts")
            .width(width)
            .font_family(font)
            .centered()
            .rounded_none()
            .bg(colors.popover)
            .border_1()
            .border_color(colors.border)
            .text_color(colors.foreground)
            .child(
                div()
                    .text_xs()
                    .text_color(colors.muted_foreground)
                    .mb_3()
                    .child("Ctrl+/ (Cmd+/ on macOS) opens this guide from any screen."),
            )
            .child(
                div()
                    .mb_4()
                    .child(shortcut_section("APP ZOOM", WINDOW, colors)),
            )
            .child(
                div()
                    .flex()
                    .gap_5()
                    .child(shortcut_section("LESSON", LESSON, colors))
                    .child(shortcut_section("TYPING", EDITING, colors)),
            )
            .child(
                div()
                    .mt_4()
                    .child(shortcut_section("CHALLENGE", CHALLENGE, colors)),
            )
    });
}

fn shortcut_section(
    title: &'static str,
    entries: &'static [(&str, &str)],
    colors: &ThemeColor,
) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap_1()
        .child(
            div()
                .mb_1()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(colors.primary)
                .child(title),
        )
        .children(entries.iter().map(|&(keys, action)| {
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .min_h(px(25.0))
                .text_xs()
                .child(div().min_w_0().child(action))
                .child(
                    div()
                        .flex_shrink_0()
                        .whitespace_nowrap()
                        .px_1()
                        .py_0p5()
                        .border_1()
                        .border_color(colors.border)
                        .bg(colors.background)
                        .text_color(colors.foreground)
                        .child(keys),
                )
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lesson_navigation_uses_only_modified_comma_and_period() {
        for (key, expected) in [
            ("ctrl-,", Some(LessonNavigation::Previous)),
            ("ctrl-.", Some(LessonNavigation::Next)),
            ("cmd-,", Some(LessonNavigation::Previous)),
            (",", None),
            (".", None),
            ("ctrl-alt-.", None),
            ("enter", None),
            ("esc", None),
            ("ctrl-enter", None),
        ] {
            assert_eq!(
                lesson_navigation(&Keystroke::parse(key).unwrap()),
                expected,
                "{key}",
            );
        }
    }

    #[test]
    fn run_chord_does_not_capture_terminal_input() {
        for input in ["ctrl-enter", "cmd-enter"] {
            assert!(is_run_key(&Keystroke::parse(input).unwrap()), "{input}");
        }
        for input in [
            "enter",
            "shift-enter",
            "alt-enter",
            "ctrl-alt-enter",
            "ctrl-shift-enter",
            "ctrl-/",
        ] {
            assert!(!is_run_key(&Keystroke::parse(input).unwrap()), "{input}");
        }
    }

    #[test]
    fn challenge_chords_distinguish_test_from_submit_and_leave_plain_enter_alone() {
        for (input, action) in [
            ("ctrl-enter", Some(CheckMode::Test)),
            ("ctrl-shift-enter", Some(CheckMode::Submit)),
            ("enter", None),
            ("shift-enter", None),
            ("ctrl-alt-enter", None),
            ("ctrl-alt-shift-enter", None),
            ("ctrl-cmd-enter", None),
            ("fn-ctrl-enter", None),
            ("cmd-enter", None),
            ("cmd-shift-enter", None),
            ("ctrl-shift-p", None),
        ] {
            assert_eq!(
                challenge_action(&Keystroke::parse(input).unwrap()),
                action,
                "{input}"
            );
        }
    }

    #[test]
    fn help_key_accepts_control_or_command_slash_without_conflicting_modifiers() {
        assert!(is_guide_key(&Keystroke::parse("ctrl-/").unwrap()));
        assert!(is_guide_key(&Keystroke::parse("cmd-/").unwrap()));
        for input in [
            "/",
            "alt-/",
            "ctrl-alt-/",
            "cmd-alt-/",
            "ctrl-shift-/",
            "ctrl-enter",
        ] {
            assert!(!is_guide_key(&Keystroke::parse(input).unwrap()), "{input}");
        }
    }

    #[test]
    fn challenge_tools_use_only_their_own_shortcuts() {
        assert!(is_challenge_docs_key(&Keystroke::parse("f1").unwrap()));
        assert!(!is_challenge_docs_key(
            &Keystroke::parse("shift-f1").unwrap()
        ));
        let host_binding = if cfg!(target_os = "macos") {
            "cmd-shift-i"
        } else if cfg!(target_os = "windows") {
            "alt-shift-f"
        } else {
            "ctrl-shift-i"
        };
        for input in [
            "f",
            "alt-f",
            "shift-f",
            "ctrl-alt-shift-f",
            "alt-shift-g",
            "ctrl-shift-i",
            "alt-shift-f",
            "cmd-shift-i",
            "fn-alt-shift-f",
        ] {
            assert_eq!(
                is_challenge_format_key(&Keystroke::parse(input).unwrap()),
                input == host_binding,
                "{input}",
            );
        }
    }

    #[test]
    fn preview_toggle_requires_ctrl_shift_p() {
        for input in ["ctrl-shift-p", "cmd-shift-p"] {
            assert!(
                is_preview_toggle_key(&Keystroke::parse(input).unwrap()),
                "{input}"
            );
        }
        for input in ["p", "ctrl-p", "shift-p", "ctrl-alt-shift-p", "ctrl-shift-r"] {
            assert!(
                !is_preview_toggle_key(&Keystroke::parse(input).unwrap()),
                "{input}"
            );
        }
    }
}
