use crate::syntax::palette;
use gpui::{StyleRefinement, div, prelude::*, px, rgb, rgba};
use gpui_component::text::TextView;

/// Speaker / formatting tone assigned to a contiguous Markdown lore segment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoreTone {
    Default,
    StageBeat,
    Vex,
    Sera,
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
    } else if trimmed.starts_with("VEX:") || trimmed.starts_with("VEX (") {
        LoreTone::Vex
    } else if trimmed.starts_with("SERA:") || trimmed.starts_with("SERA (") {
        LoreTone::Sera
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
/// and preserving HELIO-OS dialogue & stage-beat color coding.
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
/// headings, lists, blockquotes, links, tables) with HELIO-OS speaker & stage-beat colors.
pub fn render_lore_markdown(
    id_prefix: &'static str,
    lore: &str,
    compact: bool,
) -> impl IntoElement {
    let segments = split_lore_segments(lore);
    if segments.is_empty() {
        return div()
            .when(compact, |d| d.text_xs())
            .when(!compact, |d| d.text_sm())
            .text_color(rgb(palette::TEXT_DIM))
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
                LoreTone::StageBeat => palette::TEXT_DIM,
                LoreTone::Vex => palette::ACCENT_CYAN,
                LoreTone::Sera => palette::ACCENT_AMBER,
                LoreTone::Default => palette::TEXT_TYPED,
            };
            let inline_code_fg = if seg.tone == LoreTone::Vex {
                palette::TEXT_TYPED
            } else {
                palette::ACCENT_CYAN
            };

            let inline_code = StyleRefinement::default()
                .font_family("JetBrainsMono Nerd Font")
                .bg(rgba(0x22d3ee1c))
                .border_1()
                .border_color(rgba(0x22d3ee30))
                .text_color(rgb(inline_code_fg))
                .rounded(px(4.0))
                .px(px(4.0));

            let blockquote = StyleRefinement::default()
                .border_color(rgb(palette::ACCENT_PURPLE))
                .text_color(rgb(palette::TEXT_MUTED));

            TextView::markdown((id_prefix, idx), seg.markdown)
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
    fn helio_os_dialogue_preserves_stage_beat_vex_and_sera_tones() {
        let src = "[Cryo-Pod 04 hisses open.]\n\nVEX: \"Boot `gpui_platform::application()`.\"\n\nSERA (over static): \"Anyone on the bridge?!\"";
        let segs = split_lore_segments(src);
        assert_eq!(segs.len(), 3);
        assert_eq!(segs[0].tone, LoreTone::StageBeat);
        assert_eq!(segs[1].tone, LoreTone::Vex);
        assert_eq!(segs[2].tone, LoreTone::Sera);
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
    fn dialogue_followed_by_fenced_code_block_with_blank_lines_keeps_code_intact() {
        let src =
            "VEX: \"Try this snippet:\"\n\n```rust\nfn ping() {\n\n    println!(\"ok\");\n}\n```";
        let segs = split_lore_segments(src);
        assert_eq!(segs.len(), 2);
        assert_eq!(segs[0].tone, LoreTone::Vex);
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
