//! Offline excerpts indexed by the original mdBook file and section.
mod branch;
mod search;
mod trace;
use crate::CodeStepApp;
use gpui::{
    Context, Div, HighlightStyle, InteractiveText, StyledText, UnderlineStyle, div, prelude::*, px,
    rgb,
};
use gpui_component::{
    Sizable as _,
    button::{Button, ButtonVariants as _},
    tooltip::Tooltip,
};
pub(crate) use search::Search;
use std::sync::LazyLock;

type Page = (String, String, String);
static BOOK: LazyLock<Vec<Page>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("reader/sections.json")).expect("valid bundled book")
});
const PREFIX: &str = "https://doc.rust-lang.org/book/";

pub fn local_text(lore: &str) -> String {
    let mut text = lore.to_owned();
    while let Some(pos) = text.find(PREFIX) {
        let Some(end) = text[pos..].find(')') else {
            text.truncate(pos);
            break;
        };
        let start = text[..pos]
            .rfind('[')
            .filter(|&i| text[i..pos].ends_with("]("))
            .unwrap_or(pos);
        let replacement = text[start..pos]
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix("]("))
            .filter(|s| !s.starts_with("Adapted") && !s.starts_with("Read "))
            .unwrap_or("")
            .to_string();
        text.replace_range(start..=pos + end, &replacement);
    }
    text.trim().into()
}

fn locate(lore: &str, fallback: &str) -> usize {
    let link = lore
        .split_once(PREFIX)
        .and_then(|(_, s)| s.split_once(')'))
        .map_or(fallback, |(link, _)| link);
    let (file, anchor) = link.split_once('#').unwrap_or((link, ""));
    let file = match file {
        "ch21-03-graceful-shutdown.html" => "ch21-03-graceful-shutdown-and-cleanup.html",
        other => other,
    };
    BOOK.iter()
        .position(|(f, a, _)| f == file && a == anchor)
        .or_else(|| BOOK.iter().position(|(f, _, _)| f == file))
        .or_else(|| BOOK.iter().position(|(f, _, _)| f == fallback))
        .unwrap_or(0)
}

impl CodeStepApp {
    pub(crate) fn reading_controls(&self, fallback: &str, cx: &mut Context<Self>) -> Div {
        let c = self.app_palette();
        let page = self.reading_page;
        let mut row = div()
            .flex()
            .items_center()
            .flex_wrap()
            .gap_1()
            .text_xs()
            .text_color(rgb(c.muted));
        row = row.child(self.index_toggle(cx));
        if self.searching_book() {
            return row;
        }
        if let Some(index) = page {
            for (id, label, to) in [
                ("prev-page", "Previous", index.checked_sub(1)),
                (
                    "next-page",
                    "Next",
                    (index + 1 < BOOK.len()).then_some(index + 1),
                ),
                ("close-page", "Back to notes", None),
            ] {
                if to.is_none() && id != "close-page" {
                    continue;
                }
                row = row.child(Button::new(id).xsmall().ghost().label(label).on_click(
                    cx.listener(move |this, _, _, cx| {
                        this.reading_page = to;
                        cx.notify()
                    }),
                ));
            }
            row.child(format!("{} / {}", index + 1, BOOK.len()))
        } else {
            let index = locate(&self.current_lesson().lore, fallback);
            row.child(
                Button::new("open-reference")
                    .small()
                    .ghost()
                    .label("Read in depth")
                    .tooltip("Open the relevant section of The Rust Programming Language offline")
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.reading_page = Some(index);
                        cx.notify()
                    })),
            )
        }
    }
    pub(crate) fn reference_text(&self) -> Option<&'static str> {
        self.reading_page.map(|i| BOOK[i].2.as_str())
    }
}

use crate::lore::glossary::terms;
/// Checkpoint prose uses inline backticks. Keep complete Markdown in the long reader.
pub fn annotated(note: &str, accent: u32) -> Option<InteractiveText> {
    if note.contains("```") || note.contains("](") || note.contains("**") {
        return None;
    }
    let mut plain = String::new();
    let mut styles = Vec::new();
    for (i, part) in note.split('`').enumerate() {
        let start = plain.len();
        plain.push_str(part);
        if i % 2 == 1 {
            styles.push((
                start..plain.len(),
                HighlightStyle {
                    color: Some(rgb(accent).into()),
                    ..Default::default()
                },
            ));
        }
    }
    let hits = terms(&plain);
    if hits.is_empty() {
        return None;
    }
    for (range, _) in &hits {
        if styles.iter().any(|(r, _)| r.contains(&range.start)) {
            continue;
        }
        styles.push((
            range.clone(),
            HighlightStyle {
                underline: Some(UnderlineStyle {
                    thickness: px(1.),
                    color: Some(rgb(accent).into()),
                    wavy: false,
                }),
                ..Default::default()
            },
        ));
    }
    styles.sort_by_key(|(r, _)| r.start);
    Some(
        InteractiveText::new("note-terms", StyledText::new(plain).with_highlights(styles)).tooltip(
            move |offset, window, cx| {
                hits.iter()
                    .find(|(r, _)| r.contains(&offset))
                    .map(|(_, meaning)| Tooltip::new(*meaning).build(window, cx))
            },
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn coverage() {
        for n in 1..=21 {
            assert!(
                BOOK.iter()
                    .any(|(f, _, _)| f.starts_with(&format!("ch{n:02}-")))
            );
        }
        let text = "α buffer, buffers; buffered.";
        let hits = terms(text);
        assert_eq!(hits.len(), 2);
        assert_eq!(&text[hits[0].0.clone()], "buffer");
        for lesson in crate::courses::bundled_courses()[0]
            .chapters
            .iter()
            .flat_map(|c| &c.lessons)
        {
            assert!(!local_text(&lesson.lore).contains(PREFIX));
            if lesson.lore.contains(PREFIX) {
                assert_ne!(
                    locate(&lesson.lore, ""),
                    0,
                    "No local page for {}",
                    lesson.id
                );
            }
        }
    }
}
