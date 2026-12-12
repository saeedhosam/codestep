use super::*;
use gpui::{Entity, Focusable, Subscription, Window};
use gpui_component::input::{Input, InputEvent, InputState};

#[derive(Default)]
pub(crate) struct Search {
    input: Option<Entity<InputState>>,
    subscription: Option<Subscription>,
    results: Vec<usize>,
}

fn matches(query: &str) -> Vec<usize> {
    static INDEX: LazyLock<Vec<String>> = LazyLock::new(|| {
        BOOK.iter()
            .map(|(_, _, body)| body.to_lowercase())
            .collect()
    });
    let q = query.trim().to_lowercase();
    let mut found = Vec::new();
    for (index, text) in INDEX.iter().enumerate() {
        let heading = text.lines().next().unwrap_or_default();
        if heading.contains(&q) {
            found.push((false, index));
        } else if text.contains(&q) {
            found.push((true, index));
        }
    }
    found.sort_unstable();
    found.into_iter().map(|(_, i)| i).collect()
}

impl CodeStepApp {
    fn open_index(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let input = codestep::editor_kit::new_single_line_input("Search the Rust Book", window, cx);
        self.book_search.results = matches("");
        self.book_search.subscription =
            Some(cx.subscribe(&input, |this, input, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.book_search.results = matches(&input.read(cx).value());
                    cx.notify();
                }
            }));
        window.focus(&input.read(cx).focus_handle(cx), cx);
        self.book_search.input = Some(input);
    }
    pub(crate) fn searching_book(&self) -> bool {
        self.book_search.input.is_some()
    }
    pub(crate) fn close_index(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.book_search = Search::default();
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }
    pub(crate) fn index_toggle(&self, cx: &mut Context<Self>) -> impl IntoElement {
        Button::new("book-index")
            .small()
            .ghost()
            .label(if self.searching_book() {
                "Close search"
            } else {
                "Search book"
            })
            .on_click(cx.listener(|this, _, window, cx| {
                if this.searching_book() {
                    this.close_index(window, cx)
                } else {
                    this.open_index(window, cx);
                    cx.notify()
                }
            }))
    }
    pub(crate) fn book_index(&self, cx: &mut Context<Self>) -> Option<Div> {
        let input = self.book_search.input.as_ref()?;
        let c = self.app_palette();
        let query = input.read(cx).value();
        let results = &self.book_search.results;
        let rows = results.iter().take(60).map(|&i| {
            let (file, _, text) = &BOOK[i];
            let title = text
                .lines()
                .next()
                .unwrap_or_default()
                .trim_start_matches('#')
                .replace('`', "");
            let chapter = if file.starts_with("appendix-") {
                "App."
            } else {
                &file[2..4]
            };
            div()
                .id(("book-result", i))
                .cursor_pointer()
                .p_2()
                .rounded_md()
                .hover(|s| s.bg(rgb(c.canvas)))
                .text_sm()
                .child(format!("{}  {}", chapter, title.trim()))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.reading_page = Some(i);
                    this.close_index(window, cx);
                }))
        });
        Some(div().flex().flex_col().gap_2()
            .child(Input::new(input).small())
            .child(div().text_xs().text_color(rgb(c.muted)).child(format!("{} sections",results.len())))
            .children(rows)
            .when(results.len()>60,|d|d.child(format!("Showing the first 60 results for “{query}”. Refine your search to see more."))))
    }
}

#[test]
fn ranks_heading_matches() {
    let hits = matches("ownership");
    assert!(!hits.is_empty());
    assert!(
        BOOK[hits[0]]
            .2
            .lines()
            .next()
            .unwrap()
            .to_lowercase()
            .contains("ownership")
    );
}
