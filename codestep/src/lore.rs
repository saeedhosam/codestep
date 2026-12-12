pub mod glossary;
use crate::syntax::palette;
use gpui::{StyleRefinement, div, prelude::*, px, rgb, rgba};
use gpui_component::text::TextView;

/// Speaker / formatting tone assigned to a contiguous Markdown lore segment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoreTone {
    Default,
    StageBeat,
    Tip,
    Note,
}

/// A contiguous block of lesson lore rendered with a consistent base tone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoreSegment {
    pub tone: LoreTone,
    pub markdown: String,
}

fn parse_fence_open(trimmed: &str) -> Option<(char, usize)> {
    let first = trimmed.chars().next()?;
    if first != '`' && first != '~' {
        return None;
    }
    let count = trimmed.chars().take_while(|&c| c == first).count();
    if count >= 3 {
        Some((first, count))
    } else {
        None
    }
}

fn is_fence_close(trimmed: &str, fence_char: char, min_len: usize) -> bool {
    let count = trimmed.chars().take_while(|&c| c == fence_char).count();
    count >= min_len && trimmed.chars().all(|c| c == fence_char)
}

fn classify_block(block: &str) -> LoreTone {
    let trimmed = block.trim();
    if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
        LoreTone::Default
    } else if trimmed.starts_with("Tip:") || trimmed.starts_with("Tip (") {
        LoreTone::Tip
    } else if trimmed.starts_with("Note:") || trimmed.starts_with("Note (") {
        LoreTone::Note
    } else if !trimmed.contains('\n')
        && trimmed.starts_with('[')
        && trimmed.ends_with(']')
        && !trimmed.contains("](")
    {
        LoreTone::StageBeat
    } else {
        LoreTone::Default
    }
}

/// Splits lesson `lore` into Markdown segments while keeping fenced code blocks intact
/// and preserving tip, note, and caption styling.
pub fn split_lore_segments(lore: &str) -> Vec<LoreSegment> {
    let mut raw_blocks: Vec<String> = Vec::new();
    let mut current_lines: Vec<&str> = Vec::new();
    let mut active_fence: Option<(char, usize)> = None;

    for line in lore.lines() {
        let trimmed = line.trim();
        if let Some((fence_char, min_len)) = active_fence {
            current_lines.push(line);
            if is_fence_close(trimmed, fence_char, min_len) {
                active_fence = None;
            }
            continue;
        }

        if trimmed.is_empty() {
            if !current_lines.is_empty() {
                raw_blocks.push(current_lines.join("\n"));
                current_lines.clear();
            }
            continue;
        }

        if let Some(fence) = parse_fence_open(trimmed) {
            active_fence = Some(fence);
        }
        current_lines.push(line);
    }

    if !current_lines.is_empty() {
        raw_blocks.push(current_lines.join("\n"));
    }

    let mut segments: Vec<LoreSegment> = Vec::new();
    for block in raw_blocks {
        let tone = classify_block(&block);
        if tone == LoreTone::Default
            && let Some(last) = segments.last_mut()
            && last.tone == LoreTone::Default
        {
            last.markdown.push_str("\n\n");
            last.markdown.push_str(&block);
            continue;
        }
        segments.push(LoreSegment {
            tone,
            markdown: block,
        });
    }

    segments
}

/// Renders lesson `lore` as rich Markdown (bold, italic, inline code, fenced code blocks,
/// headings, lists, blockquotes, links, tables) with styled tips, notes, and captions.
pub fn render_lore_markdown(
    id_prefix: &'static str,
    lore: &str,
    compact: bool,
) -> impl IntoElement {
    render_lore_with_style(
        id_prefix,
        lore,
        compact,
        LoreStyle {
            text: palette::TEXT_TYPED,
            muted: palette::TEXT_MUTED,
            dim: palette::TEXT_DIM,
            code: palette::ACCENT_CYAN,
            quote: palette::ACCENT_PURPLE,
            warm: palette::ACCENT_AMBER,
            mono: "JetBrainsMono Nerd Font",
            radius: 4.0,
        },
    )
}

/// Appearance overrides for a reader without changing the authored Markdown.
pub struct LoreStyle {
    pub text: u32,
    pub muted: u32,
    pub dim: u32,
    pub code: u32,
    pub quote: u32,
    pub warm: u32,
    pub mono: &'static str,
    pub radius: f32,
}

pub fn render_lore_with_style(
    id_prefix: &'static str,
    lore: &str,
    compact: bool,
    theme: LoreStyle,
) -> impl IntoElement {
    let segments = split_lore_segments(lore);
    if segments.is_empty() {
        return div()
            .when(compact, |d| d.text_xs())
            .when(!compact, |d| d.text_sm())
            .text_color(rgb(theme.dim))
            .child("No lore or context written yet.")
            .into_any_element();
    }

    div()
        .w_full()
        .flex()
        .flex_col()
        .when(compact, |d| d.gap_2())
        .when(!compact, |d| d.gap_2p5())
        .children(segments.into_iter().enumerate().map(|(idx, seg)| {
            let color = match seg.tone {
                LoreTone::StageBeat => theme.dim,
                LoreTone::Tip => theme.code,
                LoreTone::Note => theme.warm,
                LoreTone::Default => theme.text,
            };
            let inline_code_fg = if seg.tone == LoreTone::Tip {
                theme.text
            } else {
                theme.code
            };

            // Match the surrounding type size instead of Markdown's smaller
            // code default. Explicit vertical padding makes GPUI paint the
            // tint over the full font ascent and descent.
            let inline_code = StyleRefinement::default()
                .font_family(theme.mono)
                .text_size(gpui::rems(if compact { 0.75 } else { 0.875 }))
                .py(px(1.0))
                .bg(rgba((theme.code << 8) | 0x1c))
                .border_1()
                .border_color(rgba((theme.code << 8) | 0x30))
                .text_color(rgb(inline_code_fg))
                .rounded(px(theme.radius))
                .px(px(4.0));

            let blockquote = StyleRefinement::default()
                .border_color(rgb(theme.quote))
                .text_color(rgb(theme.muted));

            let reader = id_prefix == "lore-sidebar";
            let markdown = if reader {
                glossary::decorate(&seg.markdown)
            } else {
                seg.markdown
            };
            TextView::markdown((id_prefix, idx), markdown)
                .when(reader, |view| {
                    view.link(|link, _| link.url.starts_with("term:").then(|| link.clone()))
                        .link_tooltip(|url, window, cx| {
                            gpui_component::tooltip::Tooltip::new(glossary::definition(url))
                                .build(window, cx)
                        })
                        .on_link_click(|_, _, _, cx| cx.stop_propagation())
                })
                .w_full()
                .selectable(true)
                .text_color(rgb(color))
                .when(compact, |el| el.text_xs())
                .when(!compact, |el| el.text_sm())
                .inline_code_style(inline_code)
                .blockquote_style(blockquote)
        }))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pure_markdown_merges_into_single_segment_and_preserves_blank_lines_in_fences() {
        let src = "\
# Heading

Paragraph with **bold**, *italic*, and `inline_code`.

- Item one
- Item two

```rust
fn main() {
    let x = 1;

    println!(\"{x}\");
}
```

Closing note.";
        let segs = split_lore_segments(src);
        assert_eq!(segs.len(), 1);
        assert_eq!(segs[0].tone, LoreTone::Default);
        assert!(segs[0].markdown.contains("let x = 1;\n\n    println!"));
        assert!(segs[0].markdown.contains("Closing note."));
    }

    #[test]
    fn rust_book_lore_separates_stage_beat_and_markdown_body() {
        let src = "[Rust Book Ch. 1]\n\nEvery Rust executable starts in `fn main()`.";
        let segs = split_lore_segments(src);
        assert_eq!(
            segs,
            vec![
                LoreSegment {
                    tone: LoreTone::StageBeat,
                    markdown: "[Rust Book Ch. 1]".into(),
                },
                LoreSegment {
                    tone: LoreTone::Default,
                    markdown: "Every Rust executable starts in `fn main()`.".into(),
                },
            ]
        );
    }

    #[test]
    fn markdown_preserves_caption_tip_and_note_tones() {
        let src = "[Window setup]\n\nTip: \"Boot `gpui_platform::application()`.\"\n\nNote: \"The main loop remains responsive.\"";
        let segs = split_lore_segments(src);
        assert_eq!(segs.len(), 3);
        assert_eq!(segs[0].tone, LoreTone::StageBeat);
        assert_eq!(segs[1].tone, LoreTone::Tip);
        assert_eq!(segs[2].tone, LoreTone::Note);
    }

    #[test]
    fn markdown_link_is_not_misclassified_as_stage_beat() {
        let src = "[Rust docs](https://doc.rust-lang.org)";
        let segs = split_lore_segments(src);
        assert_eq!(
            segs,
            vec![LoreSegment {
                tone: LoreTone::Default,
                markdown: "[Rust docs](https://doc.rust-lang.org)".into(),
            }]
        );
    }

    #[test]
    fn tip_followed_by_fenced_code_block_with_blank_lines_keeps_code_intact() {
        let src =
            "Tip: \"Try this snippet:\"\n\n```rust\nfn ping() {\n\n    println!(\"ok\");\n}\n```";
        let segs = split_lore_segments(src);
        assert_eq!(segs.len(), 2);
        assert_eq!(segs[0].tone, LoreTone::Tip);
        assert_eq!(segs[1].tone, LoreTone::Default);
        assert_eq!(
            segs[1].markdown,
            "```rust\nfn ping() {\n\n    println!(\"ok\");\n}\n```"
        );
    }

    #[test]
    fn empty_or_whitespace_lore_returns_empty_segments() {
        assert!(split_lore_segments("").is_empty());
        assert!(split_lore_segments("   \n\n  \t ").is_empty());
    }
}
