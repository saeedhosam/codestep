use super::{motions::*, *};
use gpui_component::input::{RangeDecoration, RangeDecorationCollection, RangeDecorationStyle};
use std::collections::HashMap;

#[derive(Default)]
pub(crate) struct Keys {
    count: usize,
    prefix: Option<char>,
    find: Option<(char, char)>,
    visual: Option<(usize, char)>,
    highlight: Option<RangeDecorationCollection>,
    register: Option<char>,
    registers: HashMap<char, (String, bool)>,
    linewise: bool,
    marks: HashMap<char, usize>,
    back: Vec<usize>,
    forward: Vec<usize>,
    query: Option<String>,
    search: String,
    reverse: bool,
    once: bool,
    pub(super) tape: super::replay::Tape,
}
impl Keys {
    pub(super) fn idle(&self) -> bool {
        self.prefix.is_none() && self.query.is_none() && self.visual.is_none() && self.count == 0
    }

    pub(super) fn label(&self) -> Option<String> {
        if let Some(r) = self.tape.recording {
            return Some(format!("REC @{r}"));
        }
        if let Some(q) = &self.query {
            return Some(format!("{}{q}", if self.reverse { '?' } else { '/' }));
        }
        self.visual.map(|(_, c)| {
            match c {
                'V' => "V-LINE",
                'B' => "V-BLOCK",
                _ => "VISUAL",
            }
            .into()
        })
    }
}

fn replace(
    editor: &Entity<EditorState>,
    r: Range<usize>,
    new: &str,
    pos: usize,
    window: &mut Window,
    cx: &mut Context<CodeStepApp>,
) {
    editor.update(cx, |s, cx| {
        let r = s.text().offset_to_offset_utf16(r.start)..s.text().offset_to_offset_utf16(r.end);
        s.replace_text_in_range(Some(r), new, window, cx);
        let pos = pos.min(s.text().len());
        let pos = s.text().to_string().floor_char_boundary(pos);
        move_to_byte(s, pos, window, cx);
    });
}

fn ranges(s: &str, anchor: usize, i: usize, kind: char) -> Vec<Range<usize>> {
    let a = s.floor_char_boundary(anchor.min(s.len()));
    if kind == 'B' {
        let col = |j| s[bol(s, j)..j].chars().count();
        let (x, y) = (col(i).min(col(a)), col(i).max(col(a)));
        let mut start = bol(s, a.min(i));
        let mut out = vec![];
        loop {
            let line = &s[start..eol(s, start)];
            let at = |n| start + line.char_indices().nth(n).map_or(line.len(), |(j, _)| j);
            out.push(at(x)..at(y + 1));
            if eol(s, start) >= a.max(i) {
                break;
            }
            start = eol(s, start) + 1;
        }
        out
    } else {
        std::iter::once(if kind == 'V' {
            extend_lines(s, a, i)
        } else {
            a.min(i)..next(s, a.max(i))
        })
        .collect()
    }
}

pub(super) fn flash(
    editor: &Entity<EditorState>,
    rs: &[Range<usize>],
    accent: u32,
    cx: &mut Context<CodeStepApp>,
) {
    let decorations = paint(editor, rs, accent, cx);
    cx.spawn(async move |_, cx| {
        cx.background_executor()
            .timer(std::time::Duration::from_millis(100))
            .await;
        cx.update(|cx| decorations.dispose(cx));
    })
    .detach();
}
fn paint(
    editor: &Entity<EditorState>,
    rs: &[Range<usize>],
    accent: u32,
    cx: &mut Context<CodeStepApp>,
) -> RangeDecorationCollection {
    editor.update(cx, |state, cx| {
        state.create_range_decorations_collection(
            rs.iter()
                .cloned()
                .map(|r| {
                    RangeDecoration::new(r)
                        .with_style(RangeDecorationStyle::Fill)
                        .with_color(gpui::rgba((accent << 8) | 95).into())
                })
                .collect(),
            cx,
        )
    })
}

pub(super) fn typed(key: &Keystroke) -> Option<char> {
    let k = key.key_char.as_deref().unwrap_or(&key.key);
    if k == "space" {
        return Some(' ');
    }
    let c = k.chars().next()?;
    if k.len() != c.len_utf8() {
        return None;
    }
    Some(if key.modifiers.shift {
        match c {
            '2' => '@',
            '5' => '%',
            '4' => '$',
            '6' => '^',
            '8' => '*',
            '3' => '#',
            '/' => '?',
            '[' => '{',
            ']' => '}',
            ';' => ':',
            ',' => '<',
            '.' => '>',
            '\'' => '"',
            _ => c.to_ascii_uppercase(),
        }
    } else {
        c
    })
}

impl CodeStepApp {
    pub(super) fn extended(
        &mut self,
        key: &Keystroke,
        editor: &Entity<EditorState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if key.modifiers.alt || key.modifiers.platform || key.modifiers.function {
            return false;
        }
        let ctrl = key.modifiers.control;
        let name = key.key.as_str();
        let k = typed(key).unwrap_or('\0');
        let mode = self.challenge.vim_mode;
        let mut v = std::mem::take(&mut self.challenge.keys);
        let handled = self.sequence(&mut v, (name, k, ctrl), editor, window, cx);
        if v.once
            && mode != Mode::Insert
            && handled
            && v.prefix.is_none()
            && self.challenge.vim_mode == Mode::Normal
        {
            self.challenge.vim_mode = Mode::Insert;
            v.once = false
        }
        self.challenge.keys = v;
        if handled {
            cx.notify();
        }
        handled
    }

    fn sequence(
        &mut self,
        v: &mut Keys,
        (name, k, ctrl): (&str, char, bool),
        editor: &Entity<EditorState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let mode = self.challenge.vim_mode;
        if mode == Mode::Insert && !ctrl && v.prefix.is_none() {
            return false;
        }
        let state = editor.read(cx);
        let i = state.cursor();
        let s = state.text().to_string();
        let s = s.as_str();
        let a = bol(s, i);
        let b = eol(s, i);
        let row = state.cursor_position().line as usize;
        let lines = state.text().lines_len();
        let focus = state.focus_handle(cx);
        let prefix = v.prefix.take();
        if mode == Mode::Insert {
            if prefix == Some('r') {
                let value = if k == '"' {
                    self.challenge.vim_word_register.clone()
                } else {
                    v.registers.get(&k).map_or(String::new(), |r| r.0.clone())
                };
                replace(editor, i..i, &value, i + value.len(), window, cx);
                return true;
            }
            use gpui_component::input::*;
            match name {
                "w" => {
                    let mut p = i;
                    while p > a && s[..p].ends_with(char::is_whitespace) {
                        p = prior(s, p)
                    }
                    if p > a {
                        let group = word_kind(s[..p].chars().next_back().unwrap());
                        while p > a && word_kind(s[..p].chars().next_back().unwrap()) == group {
                            p = prior(s, p)
                        }
                    }
                    if i == a {
                        p = prior(s, i)
                    }
                    replace(editor, p..i, "", p, window, cx);
                }
                "u" => replace(editor, a..i, "", a, window, cx),
                "h" => focus.dispatch_action(&Backspace, window, cx),
                "j" | "m" => replace(editor, i..i, "\n", i + 1, window, cx),
                "t" => focus.dispatch_action(&Indent, window, cx),
                "d" => focus.dispatch_action(&Outdent, window, cx),
                "n" | "p" => editor.update(cx, |s, cx| {
                    if s.completion_menu_state().open {
                        let action: Box<dyn gpui::Action> = if name == "n" {
                            Box::new(MoveDown)
                        } else {
                            Box::new(MoveUp)
                        };
                        s.route_overlay_action(action, window, cx);
                    } else {
                        s.show_completions(window, cx)
                    }
                }),
                "r" => v.prefix = Some('r'),
                "o" => {
                    self.challenge.vim_mode = Mode::Normal;
                    v.once = true;
                }
                _ => return false,
            }
            return true;
        }
        if name == "escape" || ctrl && matches!(name, "[" | "c") {
            v.visual = None;
            v.query = None;
            v.count = 0;
            v.register = None;
            if let Some(h) = v.highlight.take() {
                h.dispose(cx)
            }
            self.challenge.vim_mode = Mode::Normal;
            return true;
        }
        let mut search_now = false;
        if let Some(q) = &mut v.query {
            if name == "enter" {
                if !q.is_empty() {
                    v.search = q.clone()
                }
                v.query = None;
                search_now = true
            } else {
                if name == "backspace" {
                    q.pop();
                } else if k != '\0' {
                    q.push(k)
                }
                return true;
            }
        }
        if !ctrl && prefix.is_none() && k.is_ascii_digit() && (k != '0' || v.count > 0) {
            v.count = (v.count * 10 + k.to_digit(10).unwrap() as usize).min(10000);
            return true;
        }
        let count = std::mem::take(&mut v.count);
        let n = count.max(1);
        let mut dest = i;
        let mut inclusive = false;
        let mut linewise = false;
        let mut explicit = None;
        let mut op = match mode {
            Mode::OperatorPending(o, p) | Mode::WordObjectPending(o, _, p) if p == i => Some(o),
            _ => None,
        };
        if let Mode::WordObjectPending(_, scope, _) = mode {
            if matches!(k, 'w' | 'W') {
                v.linewise = false;
                return false;
            }
            explicit = object(s, i, k, scope == WordScope::Inner);
            if explicit.is_none() {
                self.challenge.vim_mode = Mode::Normal;
                return true;
            }
        } else if ctrl {
            let rows = state.visible_row_range().map_or(20, |r| r.len());
            match name {
                "v" => v.visual = Some((i, 'B')),
                "o" | "i" => {
                    let (from, to) = if name == "o" {
                        (&mut v.back, &mut v.forward)
                    } else {
                        (&mut v.forward, &mut v.back)
                    };
                    if let Some(j) = from.pop() {
                        to.push(i);
                        dest = s.floor_char_boundary(j.min(s.len()))
                    }
                }
                "d" | "u" | "f" | "b" => {
                    let delta = if count != 0 {
                        count
                    } else if matches!(name, "d" | "u") {
                        rows / 2
                    } else {
                        rows.saturating_sub(2)
                    };
                    dest = first(
                        s,
                        line_at(
                            s,
                            if matches!(name, "d" | "f") {
                                row + delta
                            } else {
                                row.saturating_sub(delta)
                            },
                        ),
                    );
                }
                "e" | "y" => {
                    let delta = if name == "e" { -1. } else { 1. }
                        * self.scaled_code_font()
                        * 1.5
                        * n as f32;
                    editor.update(cx, |s, cx| s.scroll_by_y_f64(delta as f64, cx));
                    return true;
                }
                _ => return false,
            }
        } else if let Some(pre) = prefix {
            match pre {
                '>' | '<' if k == pre => {
                    let end = line_at(s, row + n - 1);
                    let r = extend_lines(s, i, end);
                    let value = s[r.clone()]
                        .split_inclusive('\n')
                        .map(|l| {
                            if pre == '>' {
                                format!("    {l}")
                            } else {
                                l.strip_prefix("    ")
                                    .unwrap_or_else(|| l.trim_start_matches([' ', '\t']))
                                    .to_string()
                            }
                        })
                        .collect::<String>();
                    replace(editor, r, &value, a, window, cx);
                    return true;
                }
                'g' if k == 'g' => {
                    dest = first(s, line_at(s, n - 1));
                    linewise = true;
                }
                'g' if k == 'r' => {
                    self.inspect_symbol(true, window, cx);
                    return true;
                }
                'g' if k == 'd' => {
                    focus.dispatch_action(&gpui_component::input::GoToDefinition, window, cx);
                    return true;
                }
                'z' => {
                    let visible = state.visible_row_range().unwrap_or(0..20);
                    let line = match k {
                        'z' => visible.len() / 2,
                        'b' => visible.len().saturating_sub(1),
                        _ => 0,
                    };
                    let dy = (visible.start as f64 + line as f64 - row as f64)
                        * f64::from(self.scaled_code_font() * 1.5);
                    editor.update(cx, |s, cx| s.scroll_by_y_f64(dy, cx));
                    return true;
                }
                'f' | 'F' | 't' | 'T' => {
                    v.find = Some((pre, k));
                    for _ in 0..n {
                        let Some(j) = find(s, dest, pre, k) else {
                            self.challenge.vim_mode = Mode::Normal;
                            return true;
                        };
                        dest = j;
                    }
                    inclusive = pre.is_lowercase();
                }
                'm' => {
                    v.marks.insert(k, i);
                    return true;
                }
                '\'' | '`' => {
                    if let Some(&j) = v.marks.get(&k) {
                        dest = s.floor_char_boundary(j.min(s.len()));
                        if pre == '\'' {
                            dest = first(s, dest)
                        }
                    }
                }
                '"' => {
                    v.register = Some(k);
                    return true;
                }
                'r' if i < b && k != '\0' => {
                    replace(editor, i..next(s, i), &k.to_string(), i, window, cx);
                    return true;
                }
                _ => return true,
            }
        } else if search_now || matches!(k, 'n' | 'N' | '*' | '#') {
            if matches!(k, '*' | '#')
                && let Some(r) = word_object(&s[a..b], i - a, WordScope::Inner, false)
            {
                v.search = s[a + r.start..a + r.end].to_string();
                v.reverse = k == '#';
            }
            if !v.search.is_empty() {
                for _ in 0..n {
                    dest = if v.reverse ^ (k == 'N') {
                        s[..dest].rfind(&v.search).or_else(|| s.rfind(&v.search))
                    } else {
                        let start = next(s, dest);
                        s[start..]
                            .find(&v.search)
                            .map(|j| j + start)
                            .or_else(|| s.find(&v.search))
                    }
                    .unwrap_or(dest);
                }
            }
        } else {
            match k {
                '>' | '<' => {
                    v.prefix = Some(k);
                    v.count = count;
                    return true;
                }
                '~' if i < b => {
                    let end = next(s, i);
                    let letter = &s[i..end];
                    let value = if letter.chars().next().is_some_and(char::is_uppercase) {
                        letter.to_lowercase()
                    } else {
                        letter.to_uppercase()
                    };
                    replace(editor, i..end, &value, i + value.len(), window, cx);
                    return true;
                }
                'J' if b < s.len() => {
                    let j = first(s, b + 1);
                    replace(editor, b..j, " ", b, window, cx);
                    return true;
                }
                '/' | '?' => {
                    v.query = Some(String::new());
                    v.reverse = k == '?';
                    return true;
                }
                'v' | 'V' => {
                    if v.visual.is_some_and(|(_, kind)| kind == k) {
                        v.visual = None;
                    } else {
                        v.visual = Some((v.visual.map_or(i, |x| x.0), k));
                    }
                }
                'd' | 'y' | 'c' => {
                    let wanted = match k {
                        'd' => Operator::Delete,
                        'y' => Operator::Yank,
                        _ => Operator::Change,
                    };
                    if v.visual.is_some() {
                        op = Some(wanted);
                    } else if op == Some(wanted) {
                        linewise = true;
                        dest = line_at(s, row + n - 1);
                    } else {
                        v.count = count;
                        return false;
                    }
                }
                'g' | 'z' | 'm' | '\'' | '`' | '"' | 'f' | 'F' | 't' | 'T' | 'r' => {
                    v.prefix = Some(k);
                    v.count = count;
                    return true;
                }
                ';' | ',' => {
                    if let Some((mut how, c)) = v.find {
                        if k == ',' {
                            how = if how.is_uppercase() {
                                how.to_ascii_lowercase()
                            } else {
                                how.to_ascii_uppercase()
                            }
                        }
                        dest = find(s, i, how, c).unwrap_or(i);
                        inclusive = how.is_lowercase();
                    }
                }
                'G' => {
                    linewise = true;
                    dest = first(s, line_at(s, if count == 0 { lines - 1 } else { n - 1 }));
                }
                'H' | 'M' | 'L' => {
                    let view = state.visible_row_range().unwrap_or(0..lines);
                    dest = first(
                        s,
                        line_at(
                            s,
                            match k {
                                'H' => view.start,
                                'L' => view.end.saturating_sub(1),
                                _ => view.start + view.len() / 2,
                            },
                        ),
                    );
                }
                '%' => {
                    if count == 0 {
                        let Some(j) = pair(s, i) else {
                            self.challenge.vim_mode = Mode::Normal;
                            return true;
                        };
                        dest = j;
                        inclusive = true;
                    } else if n <= 100 {
                        dest = first(s, line_at(s, (n * lines).div_ceil(100) - 1));
                    }
                }
                '^' | '_' => dest = first(s, i),
                '0' => dest = a,
                '$' => {
                    dest = prior(s, b).max(a);
                    inclusive = true;
                }
                'h' | 'l' => {
                    for _ in 0..n {
                        dest = if k == 'h' {
                            prior(s, dest).max(a)
                        } else {
                            next(s, dest).min(b)
                        }
                    }
                }
                'j' | 'k' => {
                    linewise = true;
                    let row = if k == 'j' {
                        row + n
                    } else {
                        row.saturating_sub(n)
                    };
                    dest = at_col(s, line_at(s, row), s[a..i].chars().count());
                }
                'w' | 'W' | 'b' | 'B' | 'e' | 'E' => {
                    inclusive = matches!(k, 'e' | 'E');
                    for _ in 0..n {
                        let j = word(s, dest, k);
                        if j == dest {
                            break;
                        }
                        dest = j;
                    }
                }
                '{' | '}' => {
                    dest = if k == '{' {
                        s[..i].rfind("\n\n").map_or(0, |j| j + 1)
                    } else {
                        s[i..].find("\n\n").map_or(s.len(), |j| i + j + 1)
                    };
                }
                'o' | 'O' if v.visual.is_none() => {
                    let indent = &s[a..first(s, i)];
                    let (j, value, pos) = if k == 'o' {
                        (b, format!("\n{indent}"), b + 1 + indent.len())
                    } else {
                        (a, format!("{indent}\n"), a + indent.len())
                    };
                    replace(editor, j..j, &value, pos, window, cx);
                    self.challenge.vim_mode = Mode::Insert;
                    return true;
                }
                'p' | 'P' if v.linewise || v.register.is_some() => {
                    let (text, line) = v
                        .register
                        .take()
                        .and_then(|r| v.registers.get(&r).cloned())
                        .unwrap_or_else(|| (self.challenge.vim_word_register.clone(), v.linewise));
                    let j = if line {
                        if k == 'P' { a } else { next(s, b) }
                    } else if k == 'P' {
                        i
                    } else {
                        next(s, i).min(b)
                    };
                    let mut data = text.repeat(n.min(65536 / text.len().max(1)));
                    if line && k == 'p' && b == s.len() {
                        data = format!("\n{}", data.trim_end_matches('\n'));
                    }
                    replace(
                        editor,
                        j..j,
                        &data,
                        if line && k == 'p' && b == s.len() {
                            j + 1
                        } else {
                            j
                        },
                        window,
                        cx,
                    );
                    return true;
                }
                _ => return false,
            }
        }
        if let Some(operator) = op {
            self.challenge.vim_mode = Mode::Normal;
            let rs = if let Some((anchor, kind)) = v.visual.take() {
                linewise = kind == 'V';
                ranges(s, anchor, i, kind)
            } else if let Some(r) = explicit {
                std::iter::once(r).collect()
            } else if linewise {
                ranges(s, i, dest, 'V')
            } else {
                std::iter::once(
                    i.min(dest)..if inclusive {
                        next(s, i.max(dest))
                    } else {
                        i.max(dest)
                    },
                )
                .collect()
            };
            if let Some(h) = v.highlight.take() {
                h.dispose(cx)
            }
            let mut value = rs
                .iter()
                .map(|r| &s[r.clone()])
                .collect::<Vec<_>>()
                .join("\n");
            if linewise && !value.ends_with('\n') {
                value.push('\n');
            }
            v.linewise = linewise;
            if let Some(r) = v.register.take() {
                v.registers.insert(r, (value.clone(), linewise));
            }
            if operator == Operator::Yank {
                v.registers.insert('0', (value.clone(), linewise));
            }
            self.challenge.vim_word_register = value;
            if operator == Operator::Yank {
                flash(editor, &rs, self.app_palette().accent, cx);
                let pos = rs[0].start;
                editor.update(cx, |s, cx| move_to_byte(s, pos, window, cx));
            } else {
                for mut r in rs.into_iter().rev() {
                    if linewise
                        && operator == Operator::Delete
                        && r.end == s.len()
                        && !s.ends_with('\n')
                        && r.start > 0
                    {
                        r.start -= 1;
                    }
                    if linewise && operator == Operator::Change && s[r.clone()].ends_with('\n') {
                        r.end -= 1;
                    }
                    let pos = if linewise && operator == Operator::Delete && r.end == s.len() {
                        bol(s, r.start)
                    } else {
                        r.start
                    };
                    replace(editor, r, "", pos, window, cx);
                }
                if operator == Operator::Change {
                    self.challenge.vim_mode = Mode::Insert;
                }
            }
            return true;
        }
        if matches!(k, 'G' | '%' | '*' | '#' | 'n' | 'N') || search_now || prefix == Some('g') {
            v.back.push(i);
            v.forward.clear();
        }
        if dest == eol(s, dest) && dest > bol(s, dest) {
            dest = prior(s, dest);
        }
        editor.update(cx, |s, cx| move_to_byte(s, dest, window, cx));
        if let Some(h) = v.highlight.take() {
            h.dispose(cx)
        }
        if let Some((anchor, kind)) = v.visual {
            v.highlight = Some(paint(
                editor,
                &ranges(s, anchor, dest, kind),
                self.app_palette().accent,
                cx,
            ));
        }
        true
    }
}
