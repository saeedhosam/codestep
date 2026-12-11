use super::{LivePreviewSnapshot, PreviewCheckStatus};
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayoutDirection {
    Row,
    Column,
}

impl LayoutDirection {
    pub fn label(self) -> &'static str {
        match self {
            Self::Row => "flex_row",
            Self::Column => "flex_col",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiveColorToken {
    pub hex: u32,
    pub alpha: Option<u8>,
    pub label: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LiveSpacing {
    pub padding_px: Option<f32>,
    pub gap_px: Option<f32>,
    pub radius_px: Option<f32>,
    pub layout_direction: Option<LayoutDirection>,
    pub justify: Option<String>,
    pub items: Option<String>,
    pub tokens: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct LiveProps {
    pub signature: u64,
    pub has_live_code: bool,
    pub is_incomplete: bool,
    pub has_syntax_issues: bool,
    pub syntax_note: Option<String>,
    pub completion_ratio: f32,
    pub check_status: PreviewCheckStatus,
    pub error_count: usize,
    pub colors: Vec<LiveColorToken>,
    pub spacing: LiveSpacing,
    pub headings: Vec<String>,
    pub button_labels: Vec<String>,
    pub string_literals: Vec<String>,
    pub dropdown_options: Vec<String>,
    pub numeric_series: Vec<f32>,
    pub row_count: Option<usize>,
    pub authored_structural_labels: Vec<String>,
}

impl LiveProps {
    pub fn from_snapshot(snapshot: &LivePreviewSnapshot) -> Self {
        let mut props = Self {
            check_status: snapshot.check_status,
            error_count: snapshot.error_count,
            completion_ratio: compute_completion_ratio(
                snapshot.typed_chars,
                snapshot.target_chars,
                &snapshot.files,
            ),
            ..Self::default()
        };

        let ordered_live = ordered_sources(&snapshot.files, &snapshot.active_file);
        props.has_live_code = ordered_live.iter().any(|(_, src)| !src.trim().is_empty());

        for (path, src) in &ordered_live {
            if src.trim().is_empty() {
                continue;
            }
            extract_colors(src, &mut props.colors);
            extract_spacing(src, &mut props.spacing);
            extract_strings(
                src,
                &mut props.headings,
                &mut props.button_labels,
                &mut props.string_literals,
            );
            extract_arrays(src, &mut props.dropdown_options, &mut props.numeric_series);
            if props.row_count.is_none() {
                props.row_count = extract_row_count(src);
            }
            if let Some(delim_issue) = check_delimiter_balance(src)
                && props.syntax_note.is_none()
            {
                props.has_syntax_issues = true;
                props.syntax_note = Some(format!("{delim_issue} in {path}"));
            }
        }

        if snapshot.error_count > 0 {
            props.has_syntax_issues = true;
            if props.syntax_note.is_none() {
                props.syntax_note = Some(format!(
                    "{} typing {} in buffer",
                    snapshot.error_count,
                    if snapshot.error_count == 1 {
                        "error"
                    } else {
                        "errors"
                    }
                ));
            }
        }

        if !props.has_live_code {
            props.is_incomplete = true;
            let ordered_authored = ordered_sources(&snapshot.authored_files, &snapshot.active_file);
            for (_, src) in &ordered_authored {
                let mut h = Vec::new();
                let mut b = Vec::new();
                let mut s = Vec::new();
                extract_strings(src, &mut h, &mut b, &mut s);
                for label in h.into_iter().chain(s) {
                    push_unique(&mut props.authored_structural_labels, label, 8);
                }
            }
            if props.syntax_note.is_none() {
                props.syntax_note = Some("Buffer empty — showing structural shell".to_string());
            }
        } else {
            props.is_incomplete =
                snapshot.target_chars > 0 && snapshot.typed_chars < snapshot.target_chars;
        }

        props.signature = compute_signature(snapshot, &props);
        props
    }

    pub fn accent_color(&self, default: u32) -> u32 {
        self.colors
            .iter()
            .find(|c| {
                let lower = c.label.to_ascii_lowercase();
                lower.contains("accent") || lower.contains("primary") || lower.contains("nominal")
            })
            .or_else(|| self.colors.first())
            .map(|c| c.hex)
            .unwrap_or(default)
    }

    pub fn color_at(&self, idx: usize, default: u32) -> u32 {
        self.colors.get(idx).map(|c| c.hex).unwrap_or(default)
    }

    pub fn live_heading(&self, default: &str) -> String {
        if let Some(h) = self.headings.first() {
            return h.clone();
        }
        if let Some(s) = self.string_literals.first() {
            return s.clone();
        }
        if !self.has_live_code
            && let Some(structural) = self.authored_structural_labels.first()
        {
            return structural.clone();
        }
        default.to_string()
    }

    pub fn live_button_label(&self, idx: usize, default: &str) -> String {
        if let Some(label) = self.button_labels.get(idx) {
            return label.clone();
        }
        default.to_string()
    }

    pub fn live_padding(&self, default_px: f32) -> f32 {
        self.spacing.padding_px.unwrap_or(default_px)
    }

    pub fn live_gap(&self, default_px: f32) -> f32 {
        self.spacing.gap_px.unwrap_or(default_px)
    }

    pub fn live_radius(&self, default_px: f32) -> f32 {
        self.spacing.radius_px.unwrap_or(default_px)
    }

    pub fn status_summary(&self) -> String {
        if !self.has_live_code {
            return "Empty buffer (structural shell)".to_string();
        }
        if let Some(note) = &self.syntax_note {
            if self.error_count > 0 && !note.contains("error") {
                return format!("{note} ({} errs)", self.error_count);
            }
            return note.clone();
        }
        if self.is_incomplete {
            let pct = (self.completion_ratio * 100.0).round() as usize;
            return format!("Live draft ({pct}% typed)");
        }
        match self.check_status {
            PreviewCheckStatus::Passed => "Verified & synced".to_string(),
            PreviewCheckStatus::Checking => "Checking code...".to_string(),
            PreviewCheckStatus::Failed => "Check failed — previewing live buffer".to_string(),
            PreviewCheckStatus::Idle => "Live buffer synced".to_string(),
        }
    }
}

fn compute_completion_ratio(
    typed_chars: usize,
    target_chars: usize,
    files: &BTreeMap<String, String>,
) -> f32 {
    if target_chars > 0 {
        (typed_chars as f32 / target_chars as f32).clamp(0.0, 1.0)
    } else if files.values().any(|s| !s.trim().is_empty()) {
        1.0
    } else {
        0.0
    }
}

fn ordered_sources<'a>(
    files: &'a BTreeMap<String, String>,
    active_file: &str,
) -> Vec<(&'a str, &'a str)> {
    let mut out = Vec::with_capacity(files.len());
    if !active_file.is_empty()
        && let Some((k, v)) = files.get_key_value(active_file)
    {
        out.push((k.as_str(), v.as_str()));
    }
    for (k, v) in files {
        if k != active_file {
            out.push((k.as_str(), v.as_str()));
        }
    }
    out
}

fn compute_signature(snapshot: &LivePreviewSnapshot, props: &LiveProps) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    snapshot.lesson_id.hash(&mut hasher);
    snapshot.typed_chars.hash(&mut hasher);
    snapshot.error_count.hash(&mut hasher);
    props.colors.len().hash(&mut hasher);
    for c in &props.colors {
        c.hex.hash(&mut hasher);
        c.alpha.hash(&mut hasher);
        c.label.hash(&mut hasher);
    }
    props.spacing.tokens.hash(&mut hasher);
    props.headings.hash(&mut hasher);
    props.button_labels.hash(&mut hasher);
    props.string_literals.hash(&mut hasher);
    props.dropdown_options.hash(&mut hasher);
    props.row_count.hash(&mut hasher);
    for &val in &props.numeric_series {
        val.to_bits().hash(&mut hasher);
    }
    props.syntax_note.hash(&mut hasher);
    for (k, v) in &snapshot.files {
        k.hash(&mut hasher);
        v.hash(&mut hasher);
    }
    hasher.finish()
}

fn push_unique(dest: &mut Vec<String>, value: String, max_len: usize) {
    let trimmed = value.trim();
    if trimmed.is_empty() || dest.len() >= max_len {
        return;
    }
    if !dest.iter().any(|existing| existing == trimmed) {
        dest.push(trimmed.to_string());
    }
}

fn extract_colors(src: &str, out: &mut Vec<LiveColorToken>) {
    // 1) Parse `const NAME: u32 = 0xRRGGBB;`
    for line in src.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("//") {
            continue;
        }
        if let Some(rest) = trimmed
            .strip_prefix("const ")
            .or_else(|| trimmed.strip_prefix("pub const "))
            && let Some((name_part, val_part)) = rest.split_once('=')
            && let Some(hex_start) = val_part.find("0x").or_else(|| val_part.find("0X"))
        {
            let name = name_part.split(':').next().unwrap_or("TOKEN").trim();
            if let Some((val, digits)) = parse_hex_u32(&val_part[hex_start + 2..]) {
                let (hex, alpha) = if digits > 6 {
                    ((val >> 8) & 0xFF_FFFF, Some((val & 0xFF) as u8))
                } else {
                    (val & 0xFF_FFFF, None)
                };
                push_color(out, hex, alpha, name.to_string());
            }
        }
    }

    // 2) Parse `rgb(0xRRGGBB)` and `rgba(0xRRGGBBAA)`
    let bytes = src.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if src[i..].starts_with("rgba(") {
            let after = &src[i + 5..];
            if let Some(close) = after.find(')') {
                let arg = after[..close].trim();
                if let Some(hex_str) = arg.strip_prefix("0x").or_else(|| arg.strip_prefix("0X"))
                    && let Some((val, digits)) = parse_hex_u32(hex_str)
                {
                    let (hex, alpha) = if digits > 6 {
                        ((val >> 8) & 0xFF_FFFF, Some((val & 0xFF) as u8))
                    } else {
                        (val & 0xFF_FFFF, Some(0xFF))
                    };
                    push_color(out, hex, alpha, format!("rgba(0x{hex:06X})"));
                }
            }
            i += 5;
        } else if src[i..].starts_with("rgb(") {
            let after = &src[i + 4..];
            if let Some(close) = after.find(')') {
                let arg = after[..close].trim();
                if let Some(hex_str) = arg.strip_prefix("0x").or_else(|| arg.strip_prefix("0X"))
                    && let Some((val, _)) = parse_hex_u32(hex_str)
                {
                    let hex = val & 0xFF_FFFF;
                    push_color(out, hex, None, format!("rgb(0x{hex:06X})"));
                }
            }
            i += 4;
        } else {
            i += src[i..].chars().next().map_or(1, char::len_utf8);
        }
    }
}

fn push_color(out: &mut Vec<LiveColorToken>, hex: u32, alpha: Option<u8>, label: String) {
    if out.len() >= 12 {
        return;
    }
    if let Some(existing) = out.iter_mut().find(|c| c.hex == hex && c.alpha == alpha) {
        if existing.label.starts_with("rgb") && !label.starts_with("rgb") {
            existing.label = label;
        }
        return;
    }
    out.push(LiveColorToken { hex, alpha, label });
}

fn parse_hex_u32(s: &str) -> Option<(u32, usize)> {
    let mut cleaned = String::new();
    for ch in s.chars() {
        if ch == '_' {
            continue;
        }
        if ch.is_ascii_hexdigit() {
            cleaned.push(ch);
            if cleaned.len() >= 8 {
                break;
            }
        } else {
            break;
        }
    }
    if cleaned.len() < 6 {
        return None;
    }
    u32::from_str_radix(&cleaned, 16)
        .ok()
        .map(|v| (v, cleaned.len()))
}

fn extract_spacing(src: &str, spacing: &mut LiveSpacing) {
    let stripped = strip_strings_and_comments(src);
    let tokens = [
        ("p_1", 4.0, "p_1 (4px)"),
        ("p_2", 8.0, "p_2 (8px)"),
        ("p_3", 12.0, "p_3 (12px)"),
        ("p_4", 16.0, "p_4 (16px)"),
        ("p_5", 20.0, "p_5 (20px)"),
        ("p_6", 24.0, "p_6 (24px)"),
        ("p_8", 32.0, "p_8 (32px)"),
        ("px_2", 8.0, "px_2 (8px)"),
        ("px_3", 12.0, "px_3 (12px)"),
        ("px_4", 16.0, "px_4 (16px)"),
        ("py_2", 8.0, "py_2 (8px)"),
        ("py_3", 12.0, "py_3 (12px)"),
    ];
    for (needle, val, label) in tokens {
        if has_method_token(&stripped, needle) {
            spacing.padding_px = Some(val);
            push_unique(&mut spacing.tokens, label.to_string(), 10);
        }
    }

    for (needle, val, label) in [
        ("gap_1", 4.0, "gap_1 (4px)"),
        ("gap_2", 8.0, "gap_2 (8px)"),
        ("gap_3", 12.0, "gap_3 (12px)"),
        ("gap_4", 16.0, "gap_4 (16px)"),
        ("gap_6", 24.0, "gap_6 (24px)"),
    ] {
        if has_method_token(&stripped, needle) {
            spacing.gap_px = Some(val);
            push_unique(&mut spacing.tokens, label.to_string(), 10);
        }
    }

    if let Some(val) = extract_px_call(&stripped, ".p(px(") {
        spacing.padding_px = Some(val);
        push_unique(&mut spacing.tokens, format!("p({val:.0}px)"), 10);
    }
    if let Some(val) = extract_px_call(&stripped, ".gap(px(") {
        spacing.gap_px = Some(val);
        push_unique(&mut spacing.tokens, format!("gap({val:.0}px)"), 10);
    }
    if let Some(val) = extract_px_call(&stripped, ".rounded(px(") {
        spacing.radius_px = Some(val);
        push_unique(&mut spacing.tokens, format!("rounded({val:.0}px)"), 10);
    } else {
        for (needle, val, label) in [
            ("rounded_none", 0.0, "rounded_none"),
            ("rounded_sm", 4.0, "rounded_sm"),
            ("rounded_md", 6.0, "rounded_md"),
            ("rounded_lg", 8.0, "rounded_lg"),
            ("rounded_full", 999.0, "rounded_full"),
        ] {
            if has_method_token(&stripped, needle) {
                spacing.radius_px = Some(val);
                push_unique(&mut spacing.tokens, label.to_string(), 10);
            }
        }
    }

    let row_pos = stripped.rfind(".flex_row(");
    let col_pos = stripped.rfind(".flex_col(");
    match (row_pos, col_pos) {
        (Some(r), Some(c)) => {
            let dir = if r > c {
                LayoutDirection::Row
            } else {
                LayoutDirection::Column
            };
            spacing.layout_direction = Some(dir);
            push_unique(&mut spacing.tokens, dir.label().to_string(), 10);
        }
        (Some(_), None) => {
            spacing.layout_direction = Some(LayoutDirection::Row);
            push_unique(&mut spacing.tokens, "flex_row".to_string(), 10);
        }
        (None, Some(_)) => {
            spacing.layout_direction = Some(LayoutDirection::Column);
            push_unique(&mut spacing.tokens, "flex_col".to_string(), 10);
        }
        (None, None) => {}
    }

    for j in [
        "justify_between",
        "justify_center",
        "justify_end",
        "justify_start",
    ] {
        if has_method_token(&stripped, j) {
            spacing.justify = Some(j.to_string());
            push_unique(&mut spacing.tokens, j.to_string(), 10);
        }
    }
    for item in ["items_center", "items_start", "items_end", "items_baseline"] {
        if has_method_token(&stripped, item) {
            spacing.items = Some(item.to_string());
            push_unique(&mut spacing.tokens, item.to_string(), 10);
        }
    }
    if has_method_token(&stripped, "flex_1") {
        push_unique(&mut spacing.tokens, "flex_1".to_string(), 10);
    }
}

fn has_method_token(src: &str, name: &str) -> bool {
    let pattern = format!(".{name}(");
    src.contains(&pattern)
}

fn extract_px_call(src: &str, prefix: &str) -> Option<f32> {
    let idx = src.rfind(prefix)?;
    let rest = &src[idx + prefix.len()..];
    let end = rest.find(')')?;
    let num = rest[..end].trim();
    num.parse::<f32>()
        .ok()
        .filter(|v| v.is_finite() && *v >= 0.0)
}

fn extract_strings(
    src: &str,
    headings: &mut Vec<String>,
    button_labels: &mut Vec<String>,
    string_literals: &mut Vec<String>,
) {
    let bytes = src.as_bytes();
    let mut i = 0usize;
    let mut in_line_comment = false;
    let mut block_depth = 0usize;

    while i < bytes.len() {
        if in_line_comment {
            if bytes[i] == b'\n' {
                in_line_comment = false;
            }
            i += 1;
            continue;
        }
        if block_depth > 0 {
            if src[i..].starts_with("/*") {
                block_depth += 1;
                i += 2;
            } else if src[i..].starts_with("*/") {
                block_depth -= 1;
                i += 2;
            } else {
                i += src[i..].chars().next().map_or(1, char::len_utf8);
            }
            continue;
        }
        if src[i..].starts_with("//") {
            in_line_comment = true;
            i += 2;
            continue;
        }
        if src[i..].starts_with("/*") {
            block_depth = 1;
            i += 2;
            continue;
        }
        if bytes[i] == b'"' {
            let prefix_start = i.saturating_sub(64);
            let context_before = safe_slice_before(src, prefix_start, i);
            if let Some((literal, next_idx)) = parse_rust_string(src, i) {
                i = next_idx;
                let trimmed = literal.trim();
                if trimmed.is_empty()
                    || trimmed.contains('{')
                    || trimmed.contains('}')
                    || context_before.ends_with(".id(")
                    || context_before.ends_with("Button::new(")
                    || context_before.ends_with("uniform_list(")
                    || context_before.contains("include_str!")
                {
                    continue;
                }
                if context_before.ends_with(".label(")
                    || context_before.contains("on_click")
                    || context_before.contains("on_mouse_down")
                    || context_before.contains("button")
                {
                    push_unique(button_labels, trimmed.to_string(), 8);
                }
                if context_before.contains("title")
                    || context_before.contains("heading")
                    || context_before.contains("text_lg")
                    || context_before.contains("text_base")
                    || context_before.contains("SEMIBOLD")
                    || trimmed.contains("HELIO")
                {
                    push_unique(headings, trimmed.to_string(), 6);
                }
                push_unique(string_literals, trimmed.to_string(), 16);
                continue;
            }
        }
        i += src[i..].chars().next().map_or(1, char::len_utf8);
    }
}

fn safe_slice_before(s: &str, mut start: usize, end: usize) -> &str {
    while start < end && !s.is_char_boundary(start) {
        start += 1;
    }
    &s[start..end]
}

fn parse_rust_string(src: &str, quote_idx: usize) -> Option<(String, usize)> {
    let mut out = String::new();
    let mut chars = src[quote_idx + 1..].char_indices();
    let mut escaped = false;
    for (offset, ch) in &mut chars {
        if escaped {
            out.push(match ch {
                'n' => '\n',
                't' => '\t',
                'r' => '\r',
                _ => ch,
            });
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            return Some((out, quote_idx + 1 + offset + 1));
        } else {
            out.push(ch);
        }
    }
    None
}

fn extract_arrays(src: &str, dropdown_options: &mut Vec<String>, numeric_series: &mut Vec<f32>) {
    let bytes = src.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'['
            && let Some(close) = find_matching_bracket(src, i)
        {
            let inner = &src[i + 1..close];
            if !inner.contains('[') {
                let strings = extract_bracket_strings(inner);
                if strings.len() >= 2 && dropdown_options.is_empty() {
                    for item in strings {
                        push_unique(dropdown_options, item, 10);
                    }
                } else if strings.is_empty() && numeric_series.is_empty() {
                    let nums = extract_bracket_numbers(inner);
                    if nums.len() >= 3 {
                        *numeric_series = nums;
                    }
                }
            }
        }
        i += src[i..].chars().next().map_or(1, char::len_utf8);
    }
}

fn find_matching_bracket(src: &str, open_idx: usize) -> Option<usize> {
    let bytes = src.as_bytes();
    let mut depth = 0usize;
    let mut in_str = false;
    let mut escaped = false;
    let mut i = open_idx;
    while i < bytes.len() {
        let ch = bytes[i];
        if in_str {
            if escaped {
                escaped = false;
            } else if ch == b'\\' {
                escaped = true;
            } else if ch == b'"' {
                in_str = false;
            }
        } else if ch == b'"' {
            in_str = true;
        } else if ch == b'[' {
            depth += 1;
        } else if ch == b']' {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

fn extract_bracket_strings(inner: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0usize;
    let bytes = inner.as_bytes();
    while i < bytes.len() {
        if bytes[i] == b'"'
            && let Some((lit, next)) = parse_rust_string(inner, i)
        {
            if !lit.trim().is_empty() && !lit.contains('{') {
                out.push(lit.trim().to_string());
            }
            i = next;
            continue;
        }
        i += inner[i..].chars().next().map_or(1, char::len_utf8);
    }
    out
}

fn extract_bracket_numbers(inner: &str) -> Vec<f32> {
    let mut out = Vec::new();
    for part in inner.split(',') {
        let token = part.trim();
        if token.is_empty() || token.starts_with("0x") || token.starts_with("0X") {
            continue;
        }
        let cleaned = token
            .trim_end_matches("f32")
            .trim_end_matches("f64")
            .trim_end_matches("usize")
            .trim_end_matches("u32")
            .trim_end_matches("i32")
            .trim_end_matches('_')
            .replace('_', "");
        if let Ok(val) = cleaned.parse::<f32>()
            && val.is_finite()
        {
            out.push(val);
        } else {
            return Vec::new();
        }
    }
    out
}

fn extract_row_count(src: &str) -> Option<usize> {
    if let Some(pos) = src.find("uniform_list(") {
        let rest = &src[pos + "uniform_list(".len()..];
        let mut parts = rest.split(',');
        let _id = parts.next();
        if let Some(count_part) = parts.next() {
            let cleaned = count_part.trim().trim_end_matches("usize").replace('_', "");
            if let Ok(n) = cleaned.parse::<usize>()
                && n > 0
            {
                return Some(n);
            }
        }
    }
    for needle in ["10_000", "10000", "5_000", "1_000"] {
        if src.contains(needle)
            && let Ok(n) = needle.replace('_', "").parse::<usize>()
        {
            return Some(n);
        }
    }
    None
}

fn strip_strings_and_comments(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let bytes = src.as_bytes();
    let mut i = 0usize;
    let mut in_line_comment = false;
    let mut block_depth = 0usize;
    let mut in_str = false;
    let mut escaped = false;

    while i < bytes.len() {
        if in_line_comment {
            if bytes[i] == b'\n' {
                in_line_comment = false;
                out.push('\n');
            }
            i += 1;
            continue;
        }
        if block_depth > 0 {
            if src[i..].starts_with("/*") {
                block_depth += 1;
                i += 2;
            } else if src[i..].starts_with("*/") {
                block_depth -= 1;
                i += 2;
            } else {
                i += src[i..].chars().next().map_or(1, char::len_utf8);
            }
            continue;
        }
        if in_str {
            if escaped {
                escaped = false;
            } else if bytes[i] == b'\\' {
                escaped = true;
            } else if bytes[i] == b'"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        if src[i..].starts_with("//") {
            in_line_comment = true;
            i += 2;
            continue;
        }
        if src[i..].starts_with("/*") {
            block_depth = 1;
            i += 2;
            continue;
        }
        if bytes[i] == b'"' {
            in_str = true;
            out.push('"');
            out.push('"');
            i += 1;
            continue;
        }
        if let Some(ch) = src[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

fn check_delimiter_balance(src: &str) -> Option<&'static str> {
    let stripped = strip_strings_and_comments(src);
    let mut braces = 0i32;
    let mut parens = 0i32;
    let mut brackets = 0i32;

    for ch in stripped.chars() {
        match ch {
            '{' => braces += 1,
            '}' => {
                braces -= 1;
                if braces < 0 {
                    return Some("Extra closing '}'");
                }
            }
            '(' => parens += 1,
            ')' => {
                parens -= 1;
                if parens < 0 {
                    return Some("Extra closing ')'");
                }
            }
            '[' => brackets += 1,
            ']' => {
                brackets -= 1;
                if brackets < 0 {
                    return Some("Extra closing ']'");
                }
            }
            _ => {}
        }
    }

    if braces > 0 {
        Some("Unclosed '{ }'")
    } else if parens > 0 {
        Some("Unclosed '( )'")
    } else if brackets > 0 {
        Some("Unclosed '[ ]'")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot_with_main(src: &str) -> LivePreviewSnapshot {
        let mut files = BTreeMap::new();
        files.insert("src/main.rs".to_string(), src.to_string());
        LivePreviewSnapshot {
            lesson_id: "g3e01".to_string(),
            chapter_idx: 2,
            lesson_idx: 0,
            lesson_title: "Stateless Badge".to_string(),
            lesson_subtitle: "RenderOnce component".to_string(),
            active_file: "src/main.rs".to_string(),
            files,
            authored_files: BTreeMap::new(),
            typed_chars: src.len(),
            target_chars: src.len(),
            error_count: 0,
            check_status: PreviewCheckStatus::Idle,
        }
    }

    #[test]
    fn extracts_colors_from_rgb_rgba_and_constants() {
        let src = r#"
            const ACCENT: u32 = 0x22D3EE;
            const SURFACE: u32 = 0x09_13_1C;
            fn view() {
                div().bg(rgb(0x111827)).border_color(rgba(0xF43F5E80));
            }
        "#;
        let props = LiveProps::from_snapshot(&snapshot_with_main(src));
        assert!(
            props
                .colors
                .iter()
                .any(|c| c.hex == 0x22D3EE && c.label == "ACCENT")
        );
        assert!(
            props
                .colors
                .iter()
                .any(|c| c.hex == 0x09131C && c.label == "SURFACE")
        );
        assert!(props.colors.iter().any(|c| c.hex == 0x111827));
        assert!(
            props
                .colors
                .iter()
                .any(|c| c.hex == 0xF43F5E && c.alpha == Some(0x80))
        );
        assert_eq!(props.accent_color(0xFFFFFF), 0x22D3EE);
    }

    #[test]
    fn extracts_spacing_and_layout_tokens() {
        let src = r#"
            div().flex().flex_row().justify_between().items_center().p_4().gap_2().rounded_md()
        "#;
        let props = LiveProps::from_snapshot(&snapshot_with_main(src));
        assert_eq!(props.live_padding(0.0), 16.0);
        assert_eq!(props.live_gap(0.0), 8.0);
        assert_eq!(props.live_radius(0.0), 6.0);
        assert_eq!(props.spacing.layout_direction, Some(LayoutDirection::Row));
        assert_eq!(props.spacing.justify.as_deref(), Some("justify_between"));
        assert_eq!(props.spacing.items.as_deref(), Some("items_center"));
    }

    #[test]
    fn extracts_explicit_px_spacing_overrides() {
        let src = r#"
            div().flex_col().p(px(22.0)).gap(px(14.0)).rounded(px(10.0))
        "#;
        let props = LiveProps::from_snapshot(&snapshot_with_main(src));
        assert_eq!(props.live_padding(0.0), 22.0);
        assert_eq!(props.live_gap(0.0), 14.0);
        assert_eq!(props.live_radius(0.0), 10.0);
        assert_eq!(
            props.spacing.layout_direction,
            Some(LayoutDirection::Column)
        );
    }

    #[test]
    fn extracts_headings_button_labels_and_skips_element_ids() {
        let src = r#"
            div()
                .id("ignored-id")
                .child(div().text_lg().font_weight(FontWeight::SEMIBOLD).child("HELIO-OS Core"))
                .child(Button::new("btn-1").label("Engage Thrusters"))
        "#;
        let props = LiveProps::from_snapshot(&snapshot_with_main(src));
        assert_eq!(props.live_heading("fallback"), "HELIO-OS Core");
        assert_eq!(props.live_button_label(0, "fallback"), "Engage Thrusters");
        assert!(
            !props
                .string_literals
                .iter()
                .any(|s| s == "ignored-id" || s == "btn-1")
        );
    }

    #[test]
    fn extracts_dropdown_options_numeric_series_and_row_count() {
        let src = r#"
            let sectors = ["Deck A · O2", "Deck B · Airlock", "Dorsal Dish"];
            let series = [18.0, 42.5, 67.0, 88.2, 74.0];
            uniform_list("telemetry-feed", 10_000, cx.processor(|_, _, _, _| vec![]));
        "#;
        let props = LiveProps::from_snapshot(&snapshot_with_main(src));
        assert_eq!(
            props.dropdown_options,
            vec!["Deck A · O2", "Deck B · Airlock", "Dorsal Dish"]
        );
        assert_eq!(props.numeric_series, vec![18.0, 42.5, 67.0, 88.2, 74.0]);
        assert_eq!(props.row_count, Some(10_000));
    }

    #[test]
    fn handles_incomplete_and_malformed_buffers_gracefully() {
        let src = r#"
            fn render(&mut self) {
                div().bg(rgb(0x)).child("Partial
        "#;
        let mut snap = snapshot_with_main(src);
        snap.error_count = 2;
        snap.target_chars = 200;
        let props = LiveProps::from_snapshot(&snap);
        assert!(props.has_live_code);
        assert!(props.is_incomplete);
        assert!(props.has_syntax_issues);
        assert!(props.syntax_note.is_some());
        assert!(props.colors.is_empty());
    }

    #[test]
    fn empty_buffer_uses_authored_only_for_structural_labels() {
        let mut snap = LivePreviewSnapshot {
            lesson_id: "g3e01".to_string(),
            active_file: "src/main.rs".to_string(),
            ..LivePreviewSnapshot::default()
        };
        snap.files.insert("src/main.rs".to_string(), String::new());
        snap.authored_files.insert(
            "src/main.rs".to_string(),
            r#"div().bg(rgb(0xFF00FF)).child(div().text_lg().child("Authored Bridge"))"#
                .to_string(),
        );
        let props = LiveProps::from_snapshot(&snap);
        assert!(!props.has_live_code);
        assert!(props.colors.is_empty());
        assert_eq!(props.live_heading("Fallback"), "Authored Bridge");
        assert_eq!(props.completion_ratio, 0.0);
    }

    #[test]
    fn signature_changes_when_live_props_change() {
        let a = LiveProps::from_snapshot(&snapshot_with_main("div().p_2().bg(rgb(0x112233))"));
        let b = LiveProps::from_snapshot(&snapshot_with_main("div().p_4().bg(rgb(0x445566))"));
        assert_ne!(a.signature, b.signature);
    }
}
