//! Motion boundaries are UTF-8 byte offsets, always between scalar values.
use std::ops::Range;
pub fn prior(s: &str, i: usize) -> usize {
    s[..i].char_indices().next_back().map_or(0, |(j, _)| j)
}
pub fn next(s: &str, i: usize) -> usize {
    i + s[i..].chars().next().map_or(0, char::len_utf8)
}
pub fn bol(s: &str, i: usize) -> usize {
    s[..i].rfind('\n').map_or(0, |n| n + 1)
}
pub fn eol(s: &str, i: usize) -> usize {
    s[i..].find('\n').map_or(s.len(), |n| n + i)
}
pub fn first(s: &str, i: usize) -> usize {
    let a = bol(s, i);
    let line = &s[a..eol(s, i)];
    a + line.len() - line.trim_start().len()
}
pub fn at_col(s: &str, a: usize, col: usize) -> usize {
    let line = &s[a..eol(s, a)];
    a + line
        .char_indices()
        .nth(col)
        .or_else(|| line.char_indices().next_back())
        .map_or(0, |(j, _)| j)
}
pub fn line_at(s: &str, n: usize) -> usize {
    if n == 0 {
        0
    } else {
        s.match_indices('\n')
            .nth(n - 1)
            .map_or_else(|| bol(s, s.len()), |(i, _)| i + 1)
    }
}
pub fn extend_lines(s: &str, a: usize, b: usize) -> Range<usize> {
    bol(s, a.min(b))..next(s, eol(s, a.max(b)))
}
pub fn pair(s: &str, i: usize) -> Option<usize> {
    let i = i + s[i..eol(s, i)].find(['(', ')', '[', ']', '{', '}'])?;
    let ch = s.as_bytes()[i];
    let p = b"()[]{}".iter().position(|&c| c == ch)?;
    let other = b"()[]{}"[p ^ 1];
    let mut depth = 0;
    let mut j = i;
    loop {
        let c = s.as_bytes()[j];
        if c == ch {
            depth += 1;
        } else if c == other {
            depth -= 1;
            if depth == 0 {
                return Some(j);
            }
        }
        if p % 2 == 0 {
            j += 1;
            if j >= s.len() {
                return None;
            }
        } else {
            j = j.checked_sub(1)?;
        }
    }
}

pub fn object(s: &str, i: usize, ch: char, inner: bool) -> Option<Range<usize>> {
    let open = match ch {
        '(' | ')' | 'b' => '(',
        '[' | ']' => '[',
        '{' | '}' | 'B' => '{',
        '"' | '\'' | '`' => ch,
        _ => return None,
    };
    let (a, b) = if matches!(open, '"' | '\'' | '`') {
        let start = bol(s, i);
        let mut marks = s[start..eol(s, i)]
            .match_indices(open)
            .map(|(n, _)| n + start)
            .filter(|&n| !s[..n].ends_with('\\'));
        loop {
            let a = marks.next()?;
            let b = marks.next()?;
            if b >= i {
                break (a, b);
            }
        }
    } else {
        let mut nesting = 0;
        let close = match open {
            '(' => ')',
            '[' => ']',
            _ => '}',
        };
        let a = s[..next(s, i)].char_indices().rev().find_map(|(n, c)| {
            if c == close && n != i {
                nesting += 1
            }
            if c == open {
                if nesting == 0 {
                    return Some(n);
                }
                nesting -= 1;
            }
            None
        })?;
        (a, pair(s, a)?)
    };
    Some(if inner { a + 1..b } else { a..b + 1 })
}

pub fn word(s: &str, i: usize, key: char) -> usize {
    let kind = |c: char| {
        if c.is_whitespace() {
            0
        } else if key.is_uppercase() {
            1
        } else {
            super::word_kind(c) + 1
        }
    };
    let mut p = i;
    if key.eq_ignore_ascii_case(&'b') {
        let mut group = 0;
        for (n, c) in s[..i].char_indices().rev() {
            if group != 0 && kind(c) != group {
                break;
            }
            group = kind(c);
            p = n;
        }
    } else if key.eq_ignore_ascii_case(&'e') {
        let mut group = 0;
        for (n, c) in s[i..].char_indices().skip(1) {
            if group != 0 && kind(c) != group {
                break;
            }
            group = kind(c);
            p = i + n;
        }
    } else {
        let mut group = s[i..].chars().next().map_or(0, kind);
        for (n, c) in s[i..].char_indices() {
            if kind(c) != group && kind(c) != 0 {
                return i + n;
            }
            group = kind(c);
        }
        p = s.len();
    }
    p
}

pub fn find(s: &str, i: usize, how: char, c: char) -> Option<usize> {
    if how.is_lowercase() {
        let a = next(s, i);
        let j = a + s.get(a..eol(s, i))?.find(c)?;
        Some(if how == 't' { prior(s, j) } else { j })
    } else {
        let a = bol(s, i);
        let j = a + s[a..i].rfind(c)?;
        Some(if how == 'T' { next(s, j) } else { j })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nested_unicode() {
        let s = "α({x[1]})";
        assert_eq!(pair(s, 2), Some(9));
        assert_eq!(pair(s, 9), Some(2));
        assert_eq!(&s[object(s, 6, '{', true).unwrap()], "x[1]");
        assert_eq!(pair("(", 0), None);
    }
    #[test]
    fn boundaries() {
        let s = "αβ foo\nbar";
        assert_eq!(word(s, 0, 'w'), 5);
        assert_eq!(word(s, 5, 'b'), 0);
        assert_eq!(word(s, 0, 'e'), 2);
        assert_eq!(extend_lines(s, 0, 4), 0..9);
        assert_eq!(find(s, 0, 'f', 'β'), Some(2));
    }
}
