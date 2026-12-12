//! Rust/GPUI syntax highlighting, color palette, and lesson source parser for CodeStep.
//!
//! Lesson files store clean, `rustfmt`-formatted Rust source strings with optional:
//! - `/// @static` line prefixes (pre-filled context lines, never typed)
//! - `/*@skip*/.../*@endskip*/` inline skip markers (auto-completed on `Tab`)
//! - `/*@note...*/.../*@endnote*/` inline single-line contextual token comments
//!
//! [`parse_lesson_source`] converts that source into [`LineSpec`]s with full Rust/GPUI
//! syntax coloring, [`TokenNote`] comments (grouped by per-line `note_group`), and
//! `auto_skip` regions.

pub use course_validate::{
    NOTE_CLOSE, NOTE_OPEN_PREFIX, SKIP_CLOSE, SKIP_OPEN, TokenNote, format_note_open,
    parse_line_markers_lenient, parse_note_open_marker, validate_note_annotations,
};
use std::ops::Range;

#[allow(dead_code)]
pub mod palette {
    pub const BG_WINDOW: u32 = 0x0b0e14;
    pub const BG_CARD: u32 = 0x0f131b;
    pub const BG_BUTTON: u32 = 0x161b26;
    pub const BG_POPUP: u32 = 0x11151ee8;

    pub const BORDER_SUBTLE: u32 = 0x1e2430;
    pub const BORDER_BUTTON: u32 = 0x2a3242;

    pub const TEXT_TYPED: u32 = 0xe6edf3;
    pub const TEXT_MUTED: u32 = 0x9da7b3;
    pub const TEXT_DIM: u32 = 0x8b949e;
    pub const TEXT_FOOTER: u32 = 0x8b949e;
    pub const TEXT_LINE_NUM: u32 = 0x636d7a;
    pub const TEXT_GHOST: u32 = 0x6b7588;
    pub const TEXT_ERROR: u32 = 0xf43f5e;

    pub const ACCENT_CYAN: u32 = 0x22d3ee;
    pub const ACCENT_CYAN_SOFT: u32 = 0x22d3ee26;
    pub const ACCENT_CYAN_HOVER: u32 = 0x22d3ee1a;
    pub const ACCENT_PURPLE: u32 = 0xc084fc;
    pub const ACCENT_SKY: u32 = 0x38bdf8;
    pub const ACCENT_INDIGO: u32 = 0x818cf8;
    pub const ACCENT_EMERALD: u32 = 0x34d399;
    pub const ACCENT_EMERALD_SOFT: u32 = 0x34d39924;
    pub const ACCENT_AMBER: u32 = 0xfbbf24;
    pub const ACCENT_PINK: u32 = 0xf472b6;
}

/// A single styled/annotated slice within a parsed source line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TokenSpan {
    pub text: String,
    pub accent: Option<u32>,
    pub note: Option<TokenNote>,
    pub note_group: Option<u32>,
    pub auto_skip: bool,
}

/// Byte-offset span of a single `/*@note...*/.../*@endnote*/` annotation in raw lesson source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceNoteSpan {
    pub marker_start: usize,
    pub content_start: usize,
    pub content_end: usize,
    pub marker_end: usize,
    pub target_text: String,
    pub note: TokenNote,
}

/// An inline note anchored by UTF-8 byte range inside the note-stripped editor buffer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnchoredNote {
    pub range: Range<usize>,
    pub note: TokenNote,
}

/// Classification of a lesson line for interactive typing and diff rendering.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    /// Unchanged inherited line or explicit `/// @static` — pre-filled, never typed, included in compile.
    Context,
    /// Typed target line — learner types this, included in compile.
    Added,
    /// Deleted vs. previous lesson — faded non-editable `-` strikethrough row, never typed, EXCLUDED from compile.
    Removed,
}

/// A parsed line of a lesson, classified as context, added (typed), or removed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineSpec {
    pub spans: Vec<TokenSpan>,
    pub kind: LineKind,
}

impl LineSpec {
    pub fn is_static(&self) -> bool {
        self.kind != LineKind::Added
    }

    pub fn is_editable(&self) -> bool {
        self.kind == LineKind::Added
    }

    pub fn is_removed(&self) -> bool {
        self.kind == LineKind::Removed
    }
}

/// Looks up syntax highlight color for a Rust or GPUI token without attaching automatic tooltips.
///
/// Supports:
/// - Rust keywords and std types (`use`, `struct`, `impl`, `fn`, `Vec`, `Duration`, ...)
/// - GPUI core types and traits (`Context`, `Render`, `RenderOnce`, `Entity`, `Window`, ...)
/// - GPUI functions and macros (`div`, `rgb`, `canvas`, `actions!`, `#[derive(IntoElement)]`, ...)
/// - Context/window method pairs (`cx.listener`, `cx.notify`, `window.paint_path`, ...)
/// - Fluent builder methods (`.flex`, `.flex_col`, `.bg`, `.on_mouse_down`, `.occlude`, ...)
pub fn lookup_syntax_color(token: &str) -> Option<u32> {
    let color = match token {
        // -------------------------------------------------------------------
        // Rust Keywords & Core Language
        // -------------------------------------------------------------------
        "use" | "pub" | "struct" | "enum" | "impl" | "for" | "fn" | "let" | "mut" | "if"
        | "else" | "match" | "loop" | "while" | "return" | "async" | "move" | "await"
        | ".await" | "const" | "type" | "trait" | "where" | "in" | "as" | "mod" | "crate"
        | "super" | "break" | "continue" | "static" | "dyn" | "ref" | "vec!" | "println!"
        | "eprintln!" | "format!" => palette::ACCENT_PURPLE,

        "main" | "gpui_platform" | "application" => palette::ACCENT_CYAN,

        ".run" | ".clone" | ".len" | ".map" | ".push" | ".into" | "self" | "Self" => {
            palette::ACCENT_SKY
        }
        ".unwrap" | ".detach" | "true" | "false" => palette::ACCENT_AMBER,

        // -------------------------------------------------------------------
        // Standard Library Types
        // -------------------------------------------------------------------
        "Vec" | "Option" | "Some" | "None" | "Result" | "Ok" | "Err" | "String" | "str"
        | "Duration" | "Arc" | "HashMap" | "HashSet" => palette::ACCENT_SKY,

        // -------------------------------------------------------------------
        // GPUI Core Types, Traits & Contexts
        // -------------------------------------------------------------------
        "prelude::*" | "IntoElement" | "Global" | "WeakEntity" | "Subscription" | "LayoutId"
        | "GlobalElementId" | "InspectorElementId" | "Task" | "MouseButton" | "CursorStyle"
        | "ObjectFit" => palette::ACCENT_INDIGO,

        "Context"
        | "App"
        | "Window"
        | "WindowOptions"
        | "WindowBounds"
        | "WindowBackgroundAppearance"
        | "TitlebarOptions"
        | "Entity"
        | "AnyView"
        | "Bounds"
        | "Timer"
        | "SharedString"
        | "ScrollHandle"
        | "ListState"
        | "ShapedLine"
        | "ClipboardItem"
        | "StyledText"
        | "TextLayout"
        | "ExternalPaths"
        | "SpringConfig"
        | "SystemNotification"
        | "ImageCache" => palette::ACCENT_SKY,

        "Render"
        | "RenderOnce"
        | "Focusable"
        | "EventEmitter"
        | "Element"
        | "EntityInputHandler"
        | "request_layout"
        | "window.request_layout"
        | "prepaint"
        | "paint" => palette::ACCENT_PURPLE,

        "FocusHandle" | "anchored" | "list" | "InteractiveText" => palette::ACCENT_CYAN,

        "PathBuilder" | "Pixels" | "px" | "PaintQuad" | "quad" | "fill" | "outline"
        | "FontWeight" => palette::ACCENT_AMBER,

        "MouseDownEvent" | "KeyDownEvent" | "DragMoveEvent" | "ScrollEvent"
        | "ScrollWheelEvent" | "spring" | "Spring" | "Animation" | "SpringAnimation" => {
            palette::ACCENT_PINK
        }

        "TestAppContext" | "VisualTestContext" | "accesskit" | "LeakDetectorSnapshot" => {
            palette::ACCENT_EMERALD
        }

        // -------------------------------------------------------------------
        // GPUI Element Builders, Functions & Macros
        // -------------------------------------------------------------------
        "div" | "canvas" | "deferred" | "uniform_list" | "svg" | "img" => palette::ACCENT_CYAN,
        "rgb" | "rgba" | "hsla" => palette::ACCENT_AMBER,
        "actions!" | "#[derive(IntoElement)]" | "#[derive(Clone)]" | "#[derive(Debug)]" => {
            palette::ACCENT_PURPLE
        }
        "#[gpui::test]" => palette::ACCENT_EMERALD,

        // -------------------------------------------------------------------
        // Context & Window Methods
        // -------------------------------------------------------------------
        "background_spawn"
        | "cx.background_spawn"
        | "cx.listener"
        | "cx.spawn"
        | "cx.subscribe"
        | "cx.observe"
        | "cx.focus_handle"
        | "window.focus"
        | "cx.write_to_clipboard"
        | ".write_to_clipboard"
        | "write_to_clipboard"
        | "cx.prompt_for_paths"
        | ".prompt_for_paths"
        | "prompt_for_paths"
        | "window.with_element_state"
        | "with_element_state" => palette::ACCENT_CYAN,

        "cx.notify"
        | "window.request_animation_frame"
        | "cx.reduce_motion"
        | "window.reduce_motion"
        | ".reduce_motion"
        | "reduce_motion" => palette::ACCENT_EMERALD,

        "cx.global" | "cx.set_global" | "cx.update_global" | "cx.new" | "cx.entity"
        | "cx.open_window" | "window.bounds" => palette::ACCENT_SKY,

        "cx.emit" | "window.paint_path" | "window.paint_quad" => palette::ACCENT_PINK,
        "window.with_content_mask" | "with_content_mask" => palette::ACCENT_AMBER,

        // -------------------------------------------------------------------
        // Fluent Element Builder Methods (.method)
        // -------------------------------------------------------------------
        ".flex" | ".flex_col" | ".flex_row" | ".flex_1" | ".flex_shrink_0" | ".items_center"
        | ".justify_center" | ".justify_between" | ".gap_1" | ".gap_2" | ".gap_3" | ".gap_4"
        | ".size_full" | ".w_full" | ".h_full" | ".w" | ".h" | ".p_2" | ".p_3" | ".p_4"
        | ".p_6" | ".px_2" | ".px_3" | ".px_4" | ".py_1" | ".py_2" | ".focusable" | ".tab_stop"
        | "tab_stop" | ".tab_index" | "tab_index" | ".absolute" | ".relative" | ".inset_0"
        | ".overflow_hidden" | "overflow_hidden" | ".overflow_y_scroll" | "overflow_y_scroll"
        | ".overflow_x_scroll" | "overflow_x_scroll" | ".container_query" | "container_query"
        | ".grid" | "grid" | ".grid_cols" | "grid_cols" | ".col_span" | "col_span" => {
            palette::ACCENT_EMERALD
        }

        ".bg" | ".text_color" | ".text_xs" | ".text_sm" | ".text_base" | ".text_lg"
        | ".text_xl" | ".font_weight" | ".border_1" | ".border_2" | ".border_b_1"
        | ".border_r_1" | ".border_color" | ".rounded_sm" | ".rounded_md" | ".rounded_lg"
        | ".rounded_full" | ".shadow_sm" | ".shadow_md" | ".shadow_lg" => palette::ACCENT_AMBER,

        ".cursor_pointer" | ".hover" | ".drag_over" | "drag_over" | ".track_focus" | ".tooltip"
        | "tooltip" | ".hoverable_tooltip" | "hoverable_tooltip" | ".group" | "group"
        | ".group_hover" | "group_hover" => palette::ACCENT_CYAN,

        ".on_mouse_down" | ".on_click" | ".on_hover" | ".on_key_down" | ".on_action"
        | ".on_drag" | "on_drag" | ".on_drop" | "on_drop" | ".child" | ".children" | ".occlude"
        | ".with_animation" | ".on_aux_click" | "on_aux_click" | ".on_mouse_down_out"
        | "on_mouse_down_out" | ".on_scroll" | "on_scroll" | "on_scroll_wheel" | ".with_spring"
        | "with_spring" => palette::ACCENT_PINK,

        ".id" | ".when" | ".when_some" | ".into_any_element" => palette::ACCENT_INDIGO,

        // -------------------------------------------------------------------
        // WildAtlas Domain Types
        // -------------------------------------------------------------------
        "Specimen" | "WildAtlas" => palette::ACCENT_SKY,

        // -------------------------------------------------------------------
        // WGSL Attributes, Keywords, Types & Builtins
        // -------------------------------------------------------------------
        "@vertex" | "@fragment" | "@compute" | "@workgroup_size" => palette::ACCENT_PINK,
        "@builtin" | "@location" | "@group" | "@binding" | "@align" | "@size" | "@interpolate"
        | "@invariant" => palette::ACCENT_INDIGO,

        "var" | "uniform" | "storage" | "read_write" | "read" | "override" | "discard"
        | "workgroup" | "private" | "function" | "const_assert" => palette::ACCENT_PURPLE,

        "vec2"
        | "vec3"
        | "vec4"
        | "mat2x2"
        | "mat3x3"
        | "mat4x4"
        | "f32"
        | "u32"
        | "i32"
        | "bool"
        | "array"
        | "texture_2d"
        | "texture_depth_2d"
        | "texture_multisampled_2d"
        | "sampler"
        | "sampler_comparison"
        | "vec2f"
        | "vec3f"
        | "vec4f"
        | "vec2u"
        | "vec3u"
        | "vec4u"
        | "vec2i"
        | "vec3i"
        | "vec4i"
        | "mat2x2f"
        | "mat3x3f"
        | "mat4x4f" => palette::ACCENT_SKY,

        "normalize" | "dot" | "cross" | "reflect" | "mix" | "clamp" | "smoothstep" | "pow"
        | "sin" | "cos" | "atan2" | "sqrt" | "length" | "distance" | "max" | "min" | "abs"
        | "fract" | "floor" | "step" | "select" | "transpose" | "textureSample"
        | "workgroupBarrier" => palette::ACCENT_CYAN,

        _ => return None,
    };

    Some(color)
}

fn plain_span(text: String) -> TokenSpan {
    TokenSpan {
        text,
        accent: None,
        note: None,
        note_group: None,
        auto_skip: false,
    }
}

fn colored_span(text: String, accent: u32) -> TokenSpan {
    TokenSpan {
        text,
        accent: Some(accent),
        note: None,
        note_group: None,
        auto_skip: false,
    }
}

fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_'
}

fn is_ident_cont(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Strips `/// @static` line prefixes, `/*@skip*/`/`/*@endskip*/`, and
/// `/*@note...*/`/`/*@endnote*/` inline markers from each line, returning the
/// exact per-line vector without losing trailing blank lines or `/// @static`
/// spacers on join/re-split.
pub fn strip_source_annotations_lines(source: &str) -> Vec<String> {
    let mut in_skip = false;
    source
        .lines()
        .map(|raw_line| {
            let trimmed = raw_line.trim_start();
            let (is_static, code) = if let Some(rest) = trimmed.strip_prefix("/// @static") {
                let stripped = rest.strip_prefix(' ').unwrap_or(rest);
                (true, stripped)
            } else {
                (false, raw_line)
            };
            let parsed = parse_line_markers_lenient(code, &mut in_skip);
            if is_static && parsed.clean.trim().is_empty() {
                String::new()
            } else {
                parsed.clean
            }
        })
        .collect()
}

/// Strips `/// @static`, `/*@skip*/.../*@endskip*/`, and `/*@note...*/.../*@endnote*/`
/// markers to produce the clean, compilable Rust source that the learner sees and runs.
pub fn strip_source_annotations(source: &str) -> String {
    strip_source_annotations_lines(source).join("\n")
}

/// Parses an annotated source string into [`LineSpec`]s with Rust/GPUI syntax
/// coloring, inline `/*@skip*/.../*@endskip*/` skip ranges, and inline
/// `/*@note...*/.../*@endnote*/` contextual token comments.
pub fn parse_lesson_source(source: &str) -> Vec<LineSpec> {
    let mut in_skip = false;
    source
        .lines()
        .map(|l| parse_line(l, &mut in_skip))
        .collect()
}

fn apply_ranges(
    spans: Vec<TokenSpan>,
    skip_ranges: &[Range<usize>],
    note_ranges: &[(Range<usize>, TokenNote)],
) -> Vec<TokenSpan> {
    if skip_ranges.is_empty() && note_ranges.is_empty() {
        return spans;
    }

    let mut out = Vec::with_capacity(spans.len());
    let mut offset = 0usize;

    for span in spans {
        let span_start = offset;
        let span_end = offset + span.text.len();
        offset = span_end;

        let mut cuts = Vec::new();
        for r in skip_ranges {
            if r.start > span_start
                && r.start < span_end
                && span.text.is_char_boundary(r.start - span_start)
            {
                cuts.push(r.start);
            }
            if r.end > span_start
                && r.end < span_end
                && span.text.is_char_boundary(r.end - span_start)
            {
                cuts.push(r.end);
            }
        }
        for (r, _) in note_ranges {
            if r.start > span_start
                && r.start < span_end
                && span.text.is_char_boundary(r.start - span_start)
            {
                cuts.push(r.start);
            }
            if r.end > span_start
                && r.end < span_end
                && span.text.is_char_boundary(r.end - span_start)
            {
                cuts.push(r.end);
            }
        }
        cuts.sort_unstable();
        cuts.dedup();

        let mut prev = span_start;
        for cut in cuts.into_iter().chain(std::iter::once(span_end)) {
            if cut > prev {
                let auto_skip = skip_ranges.iter().any(|r| r.start <= prev && prev < r.end);
                let note_match = note_ranges
                    .iter()
                    .enumerate()
                    .find(|(_, (r, _))| r.start <= prev && prev < r.end);
                let note = note_match.map(|(_, (_, n))| n.clone());
                let note_group = note_match.map(|(idx, _)| idx as u32);
                out.push(TokenSpan {
                    text: span.text[(prev - span_start)..(cut - span_start)].to_string(),
                    accent: span.accent,
                    note,
                    note_group,
                    auto_skip,
                });
                prev = cut;
            }
        }
    }

    out
}

fn parse_line(raw_line: &str, in_skip: &mut bool) -> LineSpec {
    let trimmed = raw_line.trim_start();
    let (is_static, code) = if let Some(rest) = trimmed.strip_prefix("/// @static") {
        let stripped = rest.strip_prefix(' ').unwrap_or(rest);
        (true, stripped)
    } else {
        (false, raw_line)
    };

    let parsed = parse_line_markers_lenient(code, in_skip);

    if is_static && parsed.clean.trim().is_empty() {
        return LineSpec {
            spans: Vec::new(),
            kind: LineKind::Context,
        };
    }

    let spans = tokenize_rust_line(&parsed.clean);
    let skip_slice = if is_static {
        &[]
    } else {
        parsed.skip_ranges.as_slice()
    };
    let spans = apply_ranges(spans, skip_slice, &parsed.note_ranges);

    LineSpec {
        spans,
        kind: if is_static {
            LineKind::Context
        } else {
            LineKind::Added
        },
    }
}

/// Tokenizes a clean (annotation-stripped) Rust line into syntax-colored [`TokenSpan`]s
/// with `note: None`, `note_group: None`, and `auto_skip: false`.
pub fn tokenize_rust_line(line: &str) -> Vec<TokenSpan> {
    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    let mut spans = Vec::new();

    while i < len {
        // 1. Whitespace (including leading indentation) -> plain
        if bytes[i].is_ascii_whitespace() {
            let start = i;
            while i < len && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            spans.push(plain_span(line[start..i].to_string()));
            continue;
        }

        // 2. Line comments `//...` -> plain
        if bytes[i] == b'/' && i + 1 < len && bytes[i + 1] == b'/' {
            spans.push(plain_span(line[i..].to_string()));
            break;
        }

        // 2b. Char literals `'a'`, `'\''`, `'"'`, `'\u{...}'` -> plain (distinguished from lifetimes `'a` / `'static`)
        if bytes[i] == b'\'' && i + 1 < len {
            let start = i;
            let mut j = i + 1;
            let is_char_lit = if bytes[j] == b'\\' && j + 1 < len {
                j += 2;
                while j < len && bytes[j] != b'\'' && j - start <= 12 {
                    j += 1;
                }
                j < len && bytes[j] == b'\''
            } else if bytes[j] != b'\'' {
                let ch_len = line[j..].chars().next().map_or(1, char::len_utf8);
                j += ch_len;
                j < len && bytes[j] == b'\''
            } else {
                false
            };
            if is_char_lit {
                i = j + 1;
                spans.push(plain_span(line[start..i].to_string()));
                continue;
            }
        }

        // 3. String literals `"..."` -> ACCENT_EMERALD
        if bytes[i] == b'"' {
            let start = i;
            i += 1;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    i += 2;
                    continue;
                }
                if bytes[i] == b'"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            spans.push(colored_span(
                line[start..i].to_string(),
                palette::ACCENT_EMERALD,
            ));
            continue;
        }

        // 4. Attributes `#[...]` -> lookup_syntax_color
        if bytes[i] == b'#' && i + 1 < len && bytes[i + 1] == b'[' {
            let start = i;
            let mut depth = 0usize;
            while i < len {
                if bytes[i] == b'[' {
                    depth += 1;
                } else if bytes[i] == b']' {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        i += 1;
                        break;
                    }
                }
                i += 1;
            }
            let text = line[start..i].to_string();
            if let Some(accent) = lookup_syntax_color(&text) {
                spans.push(colored_span(text, accent));
            } else {
                spans.push(plain_span(text));
            }
            continue;
        }

        // 4b. WGSL attributes (`@vertex`, `@location`, `@group`, `@binding`, `@builtin`, `@workgroup_size`)
        if bytes[i] == b'@' && i + 1 < len && is_ident_start(bytes[i + 1]) {
            let start = i;
            let mut j = i + 1;
            while j < len && is_ident_cont(bytes[j]) {
                j += 1;
            }
            let at_ident = &line[start..j];
            if let Some(accent) = lookup_syntax_color(at_ident) {
                spans.push(colored_span(at_ident.to_string(), accent));
                i = j;
                continue;
            }
        }

        // 5. Hex literals `0x...` / `0X...` -> ACCENT_AMBER
        if bytes[i] == b'0'
            && i + 1 < len
            && (bytes[i + 1] == b'x' || bytes[i + 1] == b'X')
            && i + 2 < len
            && (bytes[i + 2].is_ascii_hexdigit() || bytes[i + 2] == b'_')
        {
            let start = i;
            i += 2;
            while i < len && (bytes[i].is_ascii_hexdigit() || bytes[i] == b'_') {
                i += 1;
            }
            spans.push(colored_span(
                line[start..i].to_string(),
                palette::ACCENT_AMBER,
            ));
            continue;
        }

        // 6. Numeric literals -> plain
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            if i + 1 < len && bytes[i] == b'.' && bytes[i + 1].is_ascii_digit() {
                i += 1;
                while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                    i += 1;
                }
            }
            spans.push(plain_span(line[start..i].to_string()));
            continue;
        }

        // 7. `.method` (dot followed by identifier) -> lookup_syntax_color
        if bytes[i] == b'.' && i + 1 < len && is_ident_start(bytes[i + 1]) {
            let start = i;
            i += 1;
            while i < len && is_ident_cont(bytes[i]) {
                i += 1;
            }
            let dot_ident = &line[start..i];
            if let Some(accent) = lookup_syntax_color(dot_ident) {
                spans.push(colored_span(dot_ident.to_string(), accent));
            } else {
                spans.push(plain_span(".".to_string()));
                let ident = &dot_ident[1..];
                if let Some(accent) = lookup_syntax_color(ident) {
                    spans.push(colored_span(ident.to_string(), accent));
                } else {
                    spans.push(plain_span(ident.to_string()));
                }
            }
            continue;
        }

        // 8. Identifiers, `cx.method` / `window.method`, `actions!`, `prelude::*`
        if is_ident_start(bytes[i]) {
            let start = i;
            while i < len && is_ident_cont(bytes[i]) {
                i += 1;
            }
            let ident = &line[start..i];

            // Check `ident.method` (e.g. `cx.listener`, `window.paint_path`)
            if i + 1 < len && bytes[i] == b'.' && is_ident_start(bytes[i + 1]) {
                let mut j = i + 1;
                while j < len && is_ident_cont(bytes[j]) {
                    j += 1;
                }
                let compound = &line[start..j];
                if let Some(accent) = lookup_syntax_color(compound) {
                    spans.push(colored_span(compound.to_string(), accent));
                    i = j;
                    continue;
                }
            }

            // Check `prelude::*`
            if ident == "prelude" && line[i..].starts_with("::*") {
                let end = i + 3;
                let compound = &line[start..end];
                if let Some(accent) = lookup_syntax_color(compound) {
                    spans.push(colored_span(compound.to_string(), accent));
                    i = end;
                    continue;
                }
            }

            // Check macro `ident!` (e.g. `actions!`)
            if i < len && bytes[i] == b'!' {
                let macro_tok = &line[start..=i];
                if let Some(accent) = lookup_syntax_color(macro_tok) {
                    spans.push(colored_span(macro_tok.to_string(), accent));
                    i += 1;
                    continue;
                }
            }

            if let Some(accent) = lookup_syntax_color(ident) {
                spans.push(colored_span(ident.to_string(), accent));
            } else {
                spans.push(plain_span(ident.to_string()));
            }
            continue;
        }

        // 9. Punctuation / delimiters -> plain
        let start = i;
        while i < len {
            let b = bytes[i];
            if b == b'.' && i + 1 < len && bytes[i + 1] == b'.' {
                i += 2;
                if i < len && bytes[i] == b'=' {
                    i += 1;
                }
                continue;
            }
            if b.is_ascii_whitespace()
                || b == b'"'
                || (b == b'\'' && i > start)
                || b.is_ascii_digit()
                || is_ident_start(b)
                || (b == b'/' && i + 1 < len && bytes[i + 1] == b'/')
                || (b == b'#' && i + 1 < len && bytes[i + 1] == b'[')
                || (b == b'.' && i + 1 < len && is_ident_start(bytes[i + 1]))
                || (b == b'@' && i > start && i + 1 < len && is_ident_start(bytes[i + 1]))
            {
                break;
            }
            let ch_len = line[i..].chars().next().map_or(1, char::len_utf8);
            i += ch_len;
        }
        spans.push(plain_span(line[start..i].to_string()));
    }

    spans
}

/// Finds all `/*@note...*/.../*@endnote*/` annotations in `source` with exact byte offsets.
pub fn find_notes_in_source(source: &str) -> Vec<SourceNoteSpan> {
    let mut out = Vec::new();
    let mut in_skip = false;
    let mut line_offset = 0usize;

    for raw_chunk in source.split_inclusive('\n') {
        let line = raw_chunk.trim_end_matches('\n').trim_end_matches('\r');
        let trimmed = line.trim_start();
        let (code, code_offset) = if let Some(rest) = trimmed.strip_prefix("/// @static") {
            let leading_ws = line.len() - trimmed.len();
            let after_static = rest.strip_prefix(' ').unwrap_or(rest);
            let static_len = line.len() - leading_ws - after_static.len();
            (after_static, line_offset + leading_ws + static_len)
        } else {
            (line, line_offset)
        };

        let parsed = parse_line_markers_lenient(code, &mut in_skip);
        for rn in parsed.raw_notes {
            let marker_start = code_offset + rn.marker_start;
            let content_start = code_offset + rn.content_start;
            let content_end = code_offset + rn.content_end;
            let marker_end = code_offset + rn.marker_end;
            let target_text = source[content_start..content_end]
                .replace(SKIP_OPEN, "")
                .replace(SKIP_CLOSE, "");
            out.push(SourceNoteSpan {
                marker_start,
                content_start,
                content_end,
                marker_end,
                target_text,
                note: rn.note,
            });
        }
        line_offset += raw_chunk.len();
    }

    out
}

/// Inserts a new `/*@note...*/.../*@endnote*/` annotation around `range` in `source`,
/// or updates the existing annotation when `range` falls inside or matches one.
///
/// Returns `(updated_source, updated_content_range)`.
pub fn upsert_note_in_source(
    source: &str,
    range: Range<usize>,
    note: &TokenNote,
) -> Result<(String, Range<usize>), String> {
    if note.body.trim().is_empty() {
        return Err("Note body cannot be empty.".to_string());
    }
    let start = range.start.min(range.end);
    let end = range.start.max(range.end);
    if end > source.len() || !source.is_char_boundary(start) || !source.is_char_boundary(end) {
        return Err("Invalid byte selection range for note annotation.".to_string());
    }

    let open_str = format_note_open(note);
    let existing = find_notes_in_source(source);

    if start == end {
        let Some(span) = existing
            .iter()
            .find(|s| s.marker_start <= start && start <= s.marker_end)
        else {
            return Err(
                "Select target code on a single line or place the cursor inside an existing note."
                    .to_string(),
            );
        };
        let mut out = String::with_capacity(
            source.len() - (span.content_start - span.marker_start) + open_str.len(),
        );
        out.push_str(&source[..span.marker_start]);
        out.push_str(&open_str);
        out.push_str(&source[span.content_start..]);
        validate_note_annotations(&out)?;
        let new_content_start = span.marker_start + open_str.len();
        let new_content_end = new_content_start + (span.content_end - span.content_start);
        return Ok((out, new_content_start..new_content_end));
    }

    // Exact match on an existing note's content or full marker span -> update in place.
    if let Some(span) = existing.iter().find(|s| {
        (start == s.content_start && end == s.content_end)
            || (start == s.marker_start && end == s.marker_end)
    }) {
        let mut out = String::with_capacity(
            source.len() - (span.content_start - span.marker_start) + open_str.len(),
        );
        out.push_str(&source[..span.marker_start]);
        out.push_str(&open_str);
        out.push_str(&source[span.content_start..]);
        validate_note_annotations(&out)?;
        let new_content_start = span.marker_start + open_str.len();
        let new_content_end = new_content_start + (span.content_end - span.content_start);
        return Ok((out, new_content_start..new_content_end));
    }

    // Reject partial overlaps with existing notes.
    if existing
        .iter()
        .any(|s| start < s.marker_end && end > s.marker_start)
    {
        return Err("Selection overlaps an existing /*@note...*/ annotation.".to_string());
    }

    let selected = &source[start..end];
    if selected.contains('\n') || selected.contains('\r') {
        return Err("Note annotations must stay on a single physical line.".to_string());
    }
    if selected
        .replace(SKIP_OPEN, "")
        .replace(SKIP_CLOSE, "")
        .trim()
        .is_empty()
    {
        return Err("Annotated target cannot be empty.".to_string());
    }

    // Prevent splitting `/// @static` prefix on the line.
    let line_start = source[..start].rfind('\n').map_or(0, |idx| idx + 1);
    let line_end = source[start..]
        .find('\n')
        .map_or(source.len(), |idx| start + idx);
    let line = &source[line_start..line_end];
    let trimmed = line.trim_start();
    if let Some(rest) = trimmed.strip_prefix("/// @static") {
        let leading_ws = line.len() - trimmed.len();
        let after_static = rest.strip_prefix(' ').unwrap_or(rest);
        let static_end = line_start + leading_ws + (line.len() - leading_ws - after_static.len());
        if start < static_end {
            return Err("Cannot wrap the /// @static prefix inside a note.".to_string());
        }
    }

    let mut out = String::with_capacity(source.len() + open_str.len() + NOTE_CLOSE.len());
    out.push_str(&source[..start]);
    out.push_str(&open_str);
    out.push_str(selected);
    out.push_str(NOTE_CLOSE);
    out.push_str(&source[end..]);

    validate_note_annotations(&out)?;
    let new_content_start = start + open_str.len();
    let new_content_end = new_content_start + selected.len();
    Ok((out, new_content_start..new_content_end))
}

/// Removes the `/*@note...*/.../*@endnote*/` annotation matching or containing `range`,
/// preserving the annotated target code.
///
/// Returns `Some((updated_source, unwrapped_content_range))` if a matching note was found.
pub fn remove_note_in_source(source: &str, range: Range<usize>) -> Option<(String, Range<usize>)> {
    let start = range.start.min(range.end);
    let end = range.start.max(range.end);
    if end > source.len() {
        return None;
    }

    let existing = find_notes_in_source(source);
    let span = if start == end {
        existing
            .into_iter()
            .find(|s| s.marker_start <= start && start <= s.marker_end)?
    } else {
        existing
            .into_iter()
            .find(|s| start < s.marker_end && end > s.marker_start)?
    };

    let content = &source[span.content_start..span.content_end];
    let mut out =
        String::with_capacity(source.len() - (span.marker_end - span.marker_start) + content.len());
    out.push_str(&source[..span.marker_start]);
    out.push_str(content);
    out.push_str(&source[span.marker_end..]);

    let new_start = span.marker_start;
    let new_end = new_start + content.len();
    Some((out, new_start..new_end))
}

/// Strips ONLY `/*@note...*/` and `/*@endnote*/` markers from `raw_source`, preserving
/// `/// @static`, `/*@skip*/`, `/*@endskip*/`, and exact line endings untouched.
///
/// Returns `(clean_editor_source, anchored_notes)` where each [`AnchoredNote::range`]
/// holds the exact UTF-8 byte range of the annotated code inside `clean_editor_source`.
/// Any malformed or unclosed note markers are passed through verbatim.
pub fn extract_notes_for_editor(raw_source: &str) -> (String, Vec<AnchoredNote>) {
    let mut clean = String::with_capacity(raw_source.len());
    let mut notes = Vec::new();

    for raw_chunk in raw_source.split_inclusive('\n') {
        let (line_body, line_ending) = if let Some(stripped) = raw_chunk.strip_suffix("\r\n") {
            (stripped, "\r\n")
        } else if let Some(stripped) = raw_chunk.strip_suffix('\n') {
            (stripped, "\n")
        } else {
            (raw_chunk, "")
        };

        let mut i = 0usize;
        let mut active_note: Option<(usize, usize, usize, TokenNote)> = None;

        while i < line_body.len() {
            let rest = &line_body[i..];
            if rest.starts_with(NOTE_OPEN_PREFIX) {
                if let Some((raw_start, _, clean_checkpoint, _)) = active_note.take() {
                    // Malformed nested note: roll back clean output to raw_start and pass through verbatim.
                    clean.truncate(clean_checkpoint);
                    let next_i = i;
                    clean.push_str(&line_body[raw_start..next_i]);
                }
                match parse_note_open_marker(line_body, i) {
                    Ok((note, after_open)) => {
                        active_note = Some((i, after_open, clean.len(), note));
                        i = after_open;
                    }
                    Err(_) => {
                        if let Some(ch) = rest.chars().next() {
                            clean.push(ch);
                            i += ch.len_utf8();
                        } else {
                            break;
                        }
                    }
                }
            } else if rest.starts_with(NOTE_CLOSE) {
                if let Some((raw_start, _, clean_start, note)) = active_note.take() {
                    let target_clean = &clean[clean_start..];
                    if target_clean
                        .replace(SKIP_OPEN, "")
                        .replace(SKIP_CLOSE, "")
                        .trim()
                        .is_empty()
                    {
                        clean.truncate(clean_start);
                        clean.push_str(&line_body[raw_start..(i + NOTE_CLOSE.len())]);
                    } else {
                        notes.push(AnchoredNote {
                            range: clean_start..clean.len(),
                            note,
                        });
                    }
                } else {
                    clean.push_str(NOTE_CLOSE);
                }
                i += NOTE_CLOSE.len();
            } else if let Some(ch) = rest.chars().next() {
                clean.push(ch);
                i += ch.len_utf8();
            } else {
                break;
            }
        }

        if let Some((raw_start, _, clean_checkpoint, _)) = active_note.take() {
            clean.truncate(clean_checkpoint);
            clean.push_str(&line_body[raw_start..]);
        }

        clean.push_str(line_ending);
    }

    (clean, notes)
}

/// Re-embeds `notes` into `clean_source` as `/*@note...*/.../*@endnote*/` markers.
///
/// Sorts notes by `(start, end)` and skips any empty, out-of-bounds, non-char-boundary,
/// overlapping, or multi-line ranges so the emitted source always stays valid.
pub fn embed_notes_into_source(clean_source: &str, notes: &[AnchoredNote]) -> String {
    if notes.is_empty() {
        return clean_source.to_string();
    }

    let mut valid: Vec<&AnchoredNote> = notes
        .iter()
        .filter(|n| {
            let r = &n.range;
            !n.note.body.trim().is_empty()
                && r.start < r.end
                && r.end <= clean_source.len()
                && clean_source.is_char_boundary(r.start)
                && clean_source.is_char_boundary(r.end)
                && {
                    let slice = &clean_source[r.start..r.end];
                    !slice.contains('\n')
                        && !slice.contains('\r')
                        && !slice
                            .replace(SKIP_OPEN, "")
                            .replace(SKIP_CLOSE, "")
                            .trim()
                            .is_empty()
                }
        })
        .collect();

    valid.sort_by_key(|n| (n.range.start, n.range.end));

    let mut out = String::with_capacity(clean_source.len() + valid.len() * 48);
    let mut cursor = 0usize;

    for item in valid {
        let r = &item.range;
        if r.start < cursor {
            continue;
        }
        out.push_str(&clean_source[cursor..r.start]);
        out.push_str(&format_note_open(&item.note));
        out.push_str(&clean_source[r.start..r.end]);
        out.push_str(NOTE_CLOSE);
        cursor = r.end;
    }

    out.push_str(&clean_source[cursor..]);
    out
}

/// Adjusts anchored note byte ranges after an edit replacing `start_byte..old_end_byte`
/// with `start_byte..new_end_byte` in `new_text`.
pub fn adjust_anchored_notes_for_edit(
    notes: &mut Vec<AnchoredNote>,
    start_byte: usize,
    old_end_byte: usize,
    new_end_byte: usize,
    new_text: &str,
) {
    let delta = new_end_byte as isize - old_end_byte as isize;
    let shift = |pos: usize| -> usize { (pos as isize + delta).max(0) as usize };

    notes.retain_mut(|item| {
        let s = item.range.start;
        let e = item.range.end;

        if e <= start_byte {
            // Strictly before edit (or pure insertion at right edge): unchanged.
        } else if s >= old_end_byte {
            // Strictly after edit (or pure insertion at left edge): shift both.
            item.range.start = shift(s);
            item.range.end = shift(e);
        } else if start_byte <= s && e <= old_end_byte {
            // Completely covered by replaced/deleted region: drop.
            return false;
        } else if s <= start_byte && old_end_byte <= e {
            // Edit strictly inside note: expand or shrink end.
            item.range.end = shift(e);
        } else if start_byte <= s && old_end_byte < e {
            // Partial left overlap: trim left edge to end of inserted text.
            item.range.start = new_end_byte;
            item.range.end = shift(e);
        } else {
            // Partial right overlap (s < start_byte && e <= old_end_byte): trim right edge.
            item.range.end = start_byte;
        }

        let ns = item.range.start;
        let ne = item.range.end;
        if ns >= ne
            || ne > new_text.len()
            || !new_text.is_char_boundary(ns)
            || !new_text.is_char_boundary(ne)
        {
            return false;
        }

        // Clamp before any newline inserted inside a noted span.
        if let Some(nl) = new_text[ns..ne].find(['\n', '\r']) {
            item.range.end = ns + nl;
        }

        let fs = item.range.start;
        let fe = item.range.end;
        fs < fe
            && fe <= new_text.len()
            && new_text.is_char_boundary(fs)
            && new_text.is_char_boundary(fe)
            && !new_text[fs..fe]
                .replace(SKIP_OPEN, "")
                .replace(SKIP_CLOSE, "")
                .trim()
                .is_empty()
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reconstruct(lines: &[LineSpec]) -> Vec<String> {
        lines
            .iter()
            .map(|l| l.spans.iter().map(|s| s.text.as_str()).collect::<String>())
            .collect()
    }

    #[test]
    fn parses_static_lines_and_spacers() {
        let src = "/// @static use gpui::{div, prelude::*, rgb};\n/// @static\nstruct WildAtlas;";
        let parsed = parse_lesson_source(src);
        assert_eq!(parsed.len(), 3);

        assert!(parsed[0].is_static());
        assert_eq!(parsed[0].kind, LineKind::Context);
        assert_eq!(
            reconstruct(&parsed[0..1])[0],
            "use gpui::{div, prelude::*, rgb};"
        );
        assert!(parsed[0].spans.iter().any(|s| s.text == "use"
            && s.accent == Some(palette::ACCENT_PURPLE)
            && s.note.is_none()));
        assert!(
            parsed[0]
                .spans
                .iter()
                .any(|s| s.text == "prelude::*" && s.accent == Some(palette::ACCENT_INDIGO))
        );

        assert!(parsed[1].is_static());
        assert_eq!(parsed[1].kind, LineKind::Context);
        assert!(parsed[1].spans.is_empty());

        assert!(!parsed[2].is_static());
        assert!(parsed[2].is_editable());
        assert_eq!(parsed[2].kind, LineKind::Added);
        assert_eq!(reconstruct(&parsed[2..3])[0], "struct WildAtlas;");
    }

    #[test]
    fn tokenizes_builder_chain_strings_and_hex_without_auto_notes() {
        let src = r#"    div().flex().bg(rgb(0x0b0e14)).child("WildAtlas")"#;
        let parsed = parse_lesson_source(src);
        assert_eq!(reconstruct(&parsed)[0], src);

        let spans = &parsed[0].spans;
        assert_eq!(spans[0], plain_span("    ".to_string()));
        assert!(
            spans
                .iter()
                .all(|s| s.note.is_none() && s.note_group.is_none())
        );
        assert!(
            spans
                .iter()
                .any(|s| s.text == "div" && s.accent == Some(palette::ACCENT_CYAN))
        );
        assert!(
            spans
                .iter()
                .any(|s| s.text == ".flex" && s.accent == Some(palette::ACCENT_EMERALD))
        );
        assert!(
            spans
                .iter()
                .any(|s| s.text == ".bg" && s.accent == Some(palette::ACCENT_AMBER))
        );
        assert!(
            spans
                .iter()
                .any(|s| s.text == "rgb" && s.accent == Some(palette::ACCENT_AMBER))
        );
        assert!(spans.iter().any(|s| s.text == "0x0b0e14"
            && !s.auto_skip
            && s.accent == Some(palette::ACCENT_AMBER)));
        assert!(
            spans
                .iter()
                .any(|s| s.text == ".child" && s.accent == Some(palette::ACCENT_PINK))
        );
        assert!(spans.iter().any(|s| s.text == "\"WildAtlas\""
            && !s.auto_skip
            && s.accent == Some(palette::ACCENT_EMERALD)));
    }

    #[test]
    fn manual_skip_markers_work_for_any_span_and_multiline() {
        let src = concat!(
            "    div().bg(/*@skip*/rgb(0x0b0e14)/*@endskip*/).child(\"/*@skip*/SERVICE/*@endskip*/-STATUS\")\n",
            "    /*@skip*/let a = 1;\n",
            "    let b = 2;/*@endskip*/"
        );
        let parsed = parse_lesson_source(src);
        assert_eq!(
            reconstruct(&parsed),
            vec![
                r#"    div().bg(rgb(0x0b0e14)).child("SERVICE-STATUS")"#,
                "    let a = 1;",
                "    let b = 2;",
            ]
        );
        assert_eq!(
            strip_source_annotations(src),
            reconstruct(&parsed).join("\n")
        );

        let line0 = &parsed[0].spans;
        assert!(line0.iter().any(|s| s.text == "div" && !s.auto_skip));
        assert!(
            line0
                .iter()
                .any(|s| s.text == "rgb" && s.auto_skip && s.accent == Some(palette::ACCENT_AMBER))
        );
        assert!(line0.iter().any(|s| s.text == "0x0b0e14"
            && s.auto_skip
            && s.accent == Some(palette::ACCENT_AMBER)));
        assert!(line0.iter().any(|s| s.text == "SERVICE"
            && s.auto_skip
            && s.accent == Some(palette::ACCENT_EMERALD)));
        assert!(line0.iter().any(|s| s.text == "-STATUS\""
            && !s.auto_skip
            && s.accent == Some(palette::ACCENT_EMERALD)));

        assert!(
            parsed[1]
                .spans
                .iter()
                .any(|s| s.text == "let" && s.auto_skip)
        );
        assert!(parsed[2].spans.iter().all(|s| s.auto_skip));
    }

    #[test]
    fn note_markers_split_spans_preserve_syntax_colors_and_compose_with_skip_and_static() {
        let src = concat!(
            "/// @static /*@note[Import]: Brings div into scope*/use gpui::div;/*@endnote*/\n",
            "    /*@note[Container | #38bdf8]: Builds a flex row*//*@skip*/div()/*@endskip*/./*@endnote*//*@note[#f472b6]: Flex layout*/flex()/*@endnote*/"
        );
        let parsed = parse_lesson_source(src);
        assert_eq!(
            reconstruct(&parsed),
            vec!["use gpui::div;", "    div().flex()"]
        );
        assert_eq!(
            strip_source_annotations(src),
            reconstruct(&parsed).join("\n")
        );

        // Static line keeps note and note_group
        assert_eq!(parsed[0].kind, LineKind::Context);
        let use_span = parsed[0].spans.iter().find(|s| s.text == "use").unwrap();
        assert_eq!(use_span.accent, Some(palette::ACCENT_PURPLE));
        assert_eq!(use_span.note_group, Some(0));
        assert_eq!(
            use_span.note.as_ref().and_then(|n| n.title.as_deref()),
            Some("Import")
        );

        // Line 1 has two distinct note groups: group 0 (`div().`) and group 1 (`flex()`)
        let l1 = &parsed[1].spans;
        let div_span = l1.iter().find(|s| s.text == "div").unwrap();
        assert!(div_span.auto_skip);
        assert_eq!(div_span.accent, Some(palette::ACCENT_CYAN));
        assert_eq!(div_span.note_group, Some(0));
        assert_eq!(div_span.note.as_ref().unwrap().accent, Some(0x38bdf8));

        let dot_span = l1.iter().find(|s| s.text == ".").unwrap();
        assert!(!dot_span.auto_skip);
        assert_eq!(dot_span.note_group, Some(0));

        let flex_span = l1.iter().find(|s| s.text == "flex").unwrap();
        assert!(!flex_span.auto_skip);
        assert_eq!(flex_span.accent, Some(palette::ACCENT_EMERALD));
        assert_eq!(flex_span.note_group, Some(1));
        assert_eq!(flex_span.note.as_ref().unwrap().title, None);
        assert_eq!(flex_span.note.as_ref().unwrap().accent, Some(0xf472b6));
    }

    #[test]
    fn studio_note_helpers_find_upsert_and_remove_round_trip() {
        let base =
            "/// @static fn main() {\n    let color = /*@skip*/rgb(0x22d3ee)/*@endskip*/;\n}";
        let start = base.find("/*@skip*/").unwrap();
        let end = base.find(';').unwrap();

        let note1 = TokenNote {
            title: Some("Accent".to_string()),
            body: "Cyan */ primary\nLine 2 \\ here".to_string(),
            accent: Some(0x22d3ee),
        };
        let (with_note, content_range) = upsert_note_in_source(base, start..end, &note1).unwrap();
        assert_eq!(
            strip_source_annotations(&with_note),
            strip_source_annotations(base)
        );

        let found = find_notes_in_source(&with_note);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].note, note1);
        assert_eq!(found[0].target_text, "rgb(0x22d3ee)");
        assert_eq!(content_range, found[0].content_start..found[0].content_end);

        // Update via collapsed cursor inside the note
        let note2 = TokenNote {
            title: None,
            body: "Updated body".to_string(),
            accent: None,
        };
        let cursor = found[0].content_start + 2;
        let (updated, _) = upsert_note_in_source(&with_note, cursor..cursor, &note2).unwrap();
        let found2 = find_notes_in_source(&updated);
        assert_eq!(found2.len(), 1);
        assert_eq!(found2[0].note, note2);

        // Remove via cursor inside the note
        let (removed, unwrapped_range) =
            remove_note_in_source(&updated, found2[0].content_start..found2[0].content_start)
                .unwrap();
        assert_eq!(removed, base);
        assert_eq!(unwrapped_range, start..end);
    }

    #[test]
    fn tokenizes_attributes_macros_and_cx_methods() {
        let src = "#[derive(IntoElement)]\nactions!(atlas, [NextSpecimen]);\ncx.listener(|this, _, _, cx| cx.notify())";
        let parsed = parse_lesson_source(src);
        assert_eq!(
            reconstruct(&parsed),
            vec![
                "#[derive(IntoElement)]",
                "actions!(atlas, [NextSpecimen]);",
                "cx.listener(|this, _, _, cx| cx.notify())",
            ]
        );
        assert!(parsed[0].spans[0].accent.is_some());
        assert!(parsed[1].spans[0].text == "actions!" && parsed[1].spans[0].accent.is_some());
        assert!(parsed[2].spans[0].text == "cx.listener" && parsed[2].spans[0].accent.is_some());
        assert!(
            parsed[2]
                .spans
                .iter()
                .any(|s| s.text == "cx.notify" && s.accent.is_some())
        );
    }

    #[test]
    fn covers_all_chapters_1_to_7_syntax_tokens() {
        let required = [
            "anchored",
            "on_aux_click",
            "on_mouse_down_out",
            "tooltip",
            "hoverable_tooltip",
            "ScrollHandle",
            "overflow_y_scroll",
            "overflow_x_scroll",
            "overflow_hidden",
            "list",
            "ListState",
            "container_query",
            "grid",
            "grid_cols",
            "col_span",
            "EntityInputHandler",
            "ShapedLine",
            "ClipboardItem",
            "write_to_clipboard",
            "StyledText",
            "InteractiveText",
            "TextLayout",
            "on_scroll",
            "ScrollEvent",
            "ExternalPaths",
            "prompt_for_paths",
            "on_drag",
            "on_drop",
            "drag_over",
            "CursorStyle",
            "SpringConfig",
            "SpringAnimation",
            "with_spring",
            "reduce_motion",
            "Element",
            "request_layout",
            "prepaint",
            "paint",
            "with_element_state",
            "SystemNotification",
            "tab_stop",
            "tab_index",
            "with_content_mask",
            "TestAppContext",
            "LeakDetectorSnapshot",
            "ObjectFit",
            "ImageCache",
            "group",
            "group_hover",
            ".rounded_md",
            ".p_4",
            ".p_3",
            ".border_1",
            ".gap_2",
            ".gap_3",
            ".w",
            ".detach",
            ".clone",
            "gpui_platform",
            "application",
            ".run",
        ];

        for tok in required {
            assert!(
                lookup_syntax_color(tok).is_some(),
                "missing syntax color entry for {tok}"
            );
        }
    }

    #[test]
    fn all_lessons_round_trip_cleanly() {
        for course in crate::courses::bundled_courses() {
            for chapter in &course.chapters {
                for lesson in &chapter.lessons {
                    for src in lesson.resolved_files().values() {
                        let parsed = parse_lesson_source(src);
                        assert!(!parsed.is_empty(), "empty parsed source for {}", lesson.id);
                        let expected: Vec<String> = strip_source_annotations(src)
                            .lines()
                            .map(String::from)
                            .collect();
                        assert_eq!(
                            reconstruct(&parsed),
                            expected,
                            "round-trip mismatch in {} ({})",
                            lesson.id,
                            course.slug
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn editor_note_round_trip_preserves_all_bundled_lessons_and_markers() {
        for course in crate::courses::bundled_courses() {
            for chapter in &course.chapters {
                for lesson in &chapter.lessons {
                    for src in lesson.resolved_files().values() {
                        let (clean, anchored) = extract_notes_for_editor(src);
                        assert!(
                            !clean.contains(NOTE_OPEN_PREFIX) && !clean.contains(NOTE_CLOSE),
                            "note markers leaked into clean editor source for {}",
                            lesson.id
                        );
                        let reembedded = embed_notes_into_source(&clean, &anchored);
                        assert_eq!(
                            validate_note_annotations(&reembedded),
                            Ok(()),
                            "re-embedded source failed validation for {}",
                            lesson.id
                        );
                        assert_eq!(
                            parse_lesson_source(&reembedded),
                            parse_lesson_source(src),
                            "parsed LineSpecs changed after round-trip in {}",
                            lesson.id
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn editor_note_extract_embed_handles_static_skip_and_malformed_markers() {
        let src = concat!(
            "/// @static /*@note[Import]: Std io*/use std::io;/*@endnote*/\r\n",
            "/*@skip*//*@note: Outside skip*/rgb(0x22d3ee)/*@endnote*//*@endskip*/\n",
            "/*@note[Title | #38bdf8]: Inside skip*//*@skip*/div()/*@endskip*//*@endnote*/\n",
            "let broken = /*@note: unclosed;"
        );
        let (clean, notes) = extract_notes_for_editor(src);
        assert_eq!(
            clean,
            concat!(
                "/// @static use std::io;\r\n",
                "/*@skip*/rgb(0x22d3ee)/*@endskip*/\n",
                "/*@skip*/div()/*@endskip*/\n",
                "let broken = /*@note: unclosed;"
            )
        );
        assert_eq!(notes.len(), 3);
        assert_eq!(&clean[notes[0].range.clone()], "use std::io;");
        assert_eq!(&clean[notes[1].range.clone()], "rgb(0x22d3ee)");
        assert_eq!(&clean[notes[2].range.clone()], "/*@skip*/div()/*@endskip*/");

        let reembedded = embed_notes_into_source(&clean, &notes);
        assert_eq!(reembedded, src);
    }

    #[test]
    fn adjust_anchored_notes_tracks_insertions_deletions_and_newlines() {
        let base = "let alpha = beta + gamma;";
        let alpha_s = base.find("alpha").unwrap();
        let beta_s = base.find("beta").unwrap();
        let gamma_s = base.find("gamma").unwrap();
        let note_a = TokenNote {
            title: None,
            body: "A".to_string(),
            accent: None,
        };
        let note_b = TokenNote {
            title: None,
            body: "B".to_string(),
            accent: None,
        };
        let note_c = TokenNote {
            title: None,
            body: "C".to_string(),
            accent: None,
        };
        let mut notes = vec![
            AnchoredNote {
                range: alpha_s..(alpha_s + 5),
                note: note_a,
            },
            AnchoredNote {
                range: beta_s..(beta_s + 4),
                note: note_b,
            },
            AnchoredNote {
                range: gamma_s..(gamma_s + 5),
                note: note_c,
            },
        ];

        // 1. Insert "mut " before alpha (does not grow alpha's left edge)
        let after_ins = "let mut alpha = beta + gamma;";
        adjust_anchored_notes_for_edit(&mut notes, alpha_s, alpha_s, alpha_s + 4, after_ins);
        assert_eq!(&after_ins[notes[0].range.clone()], "alpha");
        assert_eq!(&after_ins[notes[1].range.clone()], "beta");
        assert_eq!(&after_ins[notes[2].range.clone()], "gamma");

        // 2. Edit strictly inside "beta" -> "beta_val"
        let beta2 = after_ins.find("beta").unwrap();
        let after_inner = "let mut alpha = beta_val + gamma;";
        adjust_anchored_notes_for_edit(&mut notes, beta2 + 4, beta2 + 4, beta2 + 4, after_ins);
        // Right edge insertion at beta2+4 did NOT grow note_b:
        assert_eq!(&after_ins[notes[1].range.clone()], "beta");
        // Strictly inside (at beta2+2): grows note_b
        let after_mid = "let mut alpha = be_X_ta + gamma;";
        adjust_anchored_notes_for_edit(&mut notes, beta2 + 2, beta2 + 2, beta2 + 5, after_mid);
        assert_eq!(&after_mid[notes[1].range.clone()], "be_X_ta");
        assert_eq!(&after_mid[notes[2].range.clone()], "gamma");
        let _ = after_inner;

        // 3. Delete across note_b completely -> note_b is removed, note_c shifts back
        let del_start = after_mid.find("be_X_ta").unwrap();
        let after_del = "let mut alpha =  + gamma;";
        adjust_anchored_notes_for_edit(
            &mut notes,
            del_start,
            del_start + "be_X_ta".len(),
            del_start,
            after_del,
        );
        assert_eq!(notes.len(), 2);
        assert_eq!(&after_del[notes[0].range.clone()], "alpha");
        assert_eq!(&after_del[notes[1].range.clone()], "gamma");

        // 4. Insert newline inside note_c ("ga\nmma") -> clamped to "ga"
        let g_start = after_del.find("gamma").unwrap();
        let after_nl = "let mut alpha =  + ga\nmma;";
        adjust_anchored_notes_for_edit(&mut notes, g_start + 2, g_start + 2, g_start + 3, after_nl);
        assert_eq!(notes.len(), 2);
        assert_eq!(&after_nl[notes[1].range.clone()], "ga");
    }

    #[test]
    fn covers_all_wgsl_attributes_keywords_types_and_builtins() {
        let required = [
            "@vertex",
            "@fragment",
            "@compute",
            "@builtin",
            "@location",
            "@group",
            "@binding",
            "@workgroup_size",
            "var",
            "uniform",
            "storage",
            "read_write",
            "override",
            "discard",
            "workgroup",
            "private",
            "function",
            "const_assert",
            "vec2",
            "vec3",
            "vec4",
            "mat2x2",
            "mat3x3",
            "mat4x4",
            "f32",
            "u32",
            "i32",
            "bool",
            "array",
            "texture_2d",
            "texture_depth_2d",
            "sampler",
            "vec2f",
            "vec3f",
            "vec4f",
            "mat4x4f",
            "normalize",
            "dot",
            "cross",
            "reflect",
            "mix",
            "clamp",
            "smoothstep",
            "pow",
            "sin",
            "cos",
            "length",
            "distance",
            "max",
            "min",
            "abs",
            "fract",
            "floor",
            "textureSample",
            "workgroupBarrier",
        ];

        for tok in required {
            assert!(
                lookup_syntax_color(tok).is_some(),
                "missing WGSL syntax color entry for {tok}"
            );
        }
    }

    #[test]
    fn parses_wgsl_with_static_notes_attributes_generics_and_builtins() {
        let src = concat!(
            "/// @static @group(0) @binding(0) var<uniform> u_scene: mat4x4<f32>;\n",
            "/// @static\n",
            "/*@note[Vertex | #22d3ee]: Clip-space stage*/@vertex/*@endnote*/ fn vs_main(@location(0) pos: vec3<f32>) -> @builtin(position) vec4<f32> {\n",
            "    return u_scene * vec4<f32>(pos, 1.0);\n",
            "}\n",
            "@fragment fn fs_main(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {\n",
            "    return textureSample(t_diffuse, s_diffuse, uv);\n",
            "}"
        );
        let parsed = parse_lesson_source(src);
        assert_eq!(parsed.len(), 8);
        assert_eq!(parsed[0].kind, LineKind::Context);
        assert!(parsed[1].spans.is_empty());
        assert_eq!(parsed[2].kind, LineKind::Added);

        assert_eq!(
            strip_source_annotations(src),
            reconstruct(&parsed).join("\n")
        );

        let l0 = &parsed[0].spans;
        assert!(
            l0.iter()
                .any(|s| s.text == "@group" && s.accent == Some(palette::ACCENT_INDIGO))
        );
        assert!(
            l0.iter()
                .any(|s| s.text == "@binding" && s.accent == Some(palette::ACCENT_INDIGO))
        );
        assert!(
            l0.iter()
                .any(|s| s.text == "var" && s.accent == Some(palette::ACCENT_PURPLE))
        );
        assert!(
            l0.iter()
                .any(|s| s.text == "uniform" && s.accent == Some(palette::ACCENT_PURPLE))
        );
        assert!(
            l0.iter()
                .any(|s| s.text == "mat4x4" && s.accent == Some(palette::ACCENT_SKY))
        );
        assert!(
            l0.iter()
                .any(|s| s.text == "f32" && s.accent == Some(palette::ACCENT_SKY))
        );

        let l2 = &parsed[2].spans;
        let vertex_span = l2.iter().find(|s| s.text == "@vertex").unwrap();
        assert_eq!(vertex_span.accent, Some(palette::ACCENT_PINK));
        assert_eq!(
            vertex_span.note.as_ref().and_then(|n| n.title.as_deref()),
            Some("Vertex")
        );
        assert!(
            l2.iter()
                .any(|s| s.text == "@location" && s.accent == Some(palette::ACCENT_INDIGO))
        );
        assert!(
            l2.iter()
                .any(|s| s.text == "vec4" && s.accent == Some(palette::ACCENT_SKY))
        );

        let l6 = &parsed[6].spans;
        assert!(
            l6.iter()
                .any(|s| s.text == "textureSample" && s.accent == Some(palette::ACCENT_CYAN))
        );
    }

    #[test]
    fn tokenizes_unrecognized_and_partial_at_identifiers_without_looping() {
        let line = "@v @unknown foo@bar (@vertex)";
        let spans = tokenize_rust_line(line);
        let reconstructed: String = spans.iter().map(|s| s.text.as_str()).collect();
        assert_eq!(reconstructed, line);
        assert!(
            spans
                .iter()
                .any(|s| s.text == "@vertex" && s.accent == Some(palette::ACCENT_PINK))
        );
    }
}
