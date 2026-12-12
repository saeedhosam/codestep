//! Record editor keystrokes only. Replaying never dispatches application shortcuts.
use super::{extended::typed, *};
use std::collections::HashMap;
#[derive(Default)]
pub(super) struct Tape {
    macros: HashMap<char, Vec<Keystroke>>,
    pub(super) recording: Option<char>,
    pending: Option<char>,
    last_register: Option<char>,
    edit: Vec<Keystroke>,
    previous: Vec<Keystroke>,
}
impl CodeStepApp {
    pub(super) fn record_or_apply(
        &mut self,
        key: &Keystroke,
        editor: Entity<EditorState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let mode = self.challenge.vim_mode;
        let keys = &mut self.challenge.keys;
        let normal = mode == Mode::Normal && keys.idle();
        let tape = &mut keys.tape;
        let ch = typed(key)
            .filter(|_| !key.modifiers.control && !key.modifiers.platform && !key.modifiers.alt);
        if let Some(p) = tape.pending.take() {
            if let Some(mut r) = ch {
                if p == 'q' && r.is_ascii_alphabetic() {
                    tape.recording = Some(r);
                    tape.macros.insert(r, Vec::new());
                } else if p == '@' {
                    if r == '@' {
                        r = tape.last_register.unwrap_or(r)
                    }
                    let seq = tape.macros.get(&r).cloned().unwrap_or_default();
                    tape.last_register = Some(r);
                    self.play(seq, editor, window, cx);
                }
            }
            cx.notify();
            return true;
        }
        if normal && ch == Some('q') {
            if tape.recording.take().is_none() {
                tape.pending = Some('q');
            }
            cx.notify();
            return true;
        }
        if normal && ch == Some('@') {
            tape.pending = Some('@');
            return true;
        }
        if normal && ch == Some('.') {
            let seq = tape.previous.clone();
            self.play(seq, editor, window, cx);
            return true;
        }
        if let Some(r) = tape.recording {
            let seq = tape.macros.entry(r).or_default();
            if seq.len() < 1024 {
                seq.push(key.clone())
            } else {
                tape.recording = None;
            }
        }
        if normal {
            tape.edit.clear();
        }
        if tape.edit.len() < 1024 {
            tape.edit.push(key.clone());
        }
        let before = editor.read(cx).text().clone();
        let handled = self.apply_vim_key(key, editor.clone(), window, cx);
        if self.challenge.vim_mode == Mode::Normal && self.challenge.keys.idle() {
            let changed = editor.read(cx).text() != &before || mode == Mode::Insert;
            let tape = &mut self.challenge.keys.tape;
            if changed && ch != Some('u') && !(key.modifiers.control && key.key == "r") {
                tape.previous = tape.edit.clone();
            }
        }
        handled
    }
    fn play(
        &mut self,
        seq: Vec<Keystroke>,
        editor: Entity<EditorState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        for key in seq {
            if editor.read(cx).text().len() > crate::sandbox::guessing_game::MAX_SOURCE_BYTES {
                break;
            }
            if !self.apply_vim_key(&key, editor.clone(), window, cx)
                && self.challenge.vim_mode == Mode::Insert
                && !key.modifiers.control
                && !key.modifiers.platform
                && !key.modifiers.alt
            {
                let text = match key.key.as_str() {
                    "enter" => "\n".to_owned(),
                    "tab" => "    ".to_owned(),
                    _ => typed(&key).map(|c| c.to_string()).unwrap_or_default(),
                };
                if !text.is_empty() {
                    editor.update(cx, |e, cx| e.replace_text_in_range(None, &text, window, cx));
                }
            }
        }
        cx.notify();
    }
}
