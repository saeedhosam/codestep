use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::Range;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

pub const DEFAULT_GPUI_CARGO_TOML: &str = r#"[package]
name = "gpui-dashboard"
version = "0.1.0"
edition = "2024"

[dependencies]
gpui = { package = "gpui-pre", version = "=0.3.14" }
gpui_platform = { package = "gpui-pre-platform", version = "=0.3.14", default-features = false, features = ["font-kit", "wayland", "x11"] }
"#;

pub const DEFAULT_WGPU_CARGO_TOML: &str = r#"[package]
name = "wgpu-graphics"
version = "0.1.0"
edition = "2024"

[dependencies]
wgpu = "=30.0.2"
winit = "0.30"
bytemuck = { version = "=1.25.2", features = ["derive"] }
pollster = "=0.4.0"
"#;

pub const SKIP_OPEN: &str = "/*@skip*/";
pub const SKIP_CLOSE: &str = "/*@endskip*/";
pub const NOTE_OPEN_PREFIX: &str = "/*@note";
pub const NOTE_CLOSE: &str = "/*@endnote*/";

/// Contextual custom comment attached to an inline annotated token range.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenNote {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    pub body: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accent: Option<u32>,
}

fn is_false(v: &bool) -> bool {
    !*v
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CourseFile {
    #[serde(default)]
    pub published: bool,
    pub bundle: CourseBundle,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RunnerKind {
    #[default]
    RustGpui,
    RustWgpu,
    RustCli,
    None,
}

impl RunnerKind {
    pub fn supports_live_preview(self) -> bool {
        matches!(self, Self::RustGpui | Self::RustWgpu)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct RunnerConfig {
    #[serde(default)]
    pub project_name: Option<String>,
    #[serde(default)]
    pub bin_name: Option<String>,
    #[serde(default)]
    pub cargo_toml: Option<String>,
    #[serde(default)]
    pub extra_files: HashMap<String, String>,
    /// Scripted standard input delivered to the compiled program (once per run, then closed).
    ///
    /// Automated runs are non-interactive, so lessons that read from `std::io::stdin()` need a
    /// deterministic input stream. Loop lessons must treat `read_line` returning `0` bytes as EOF.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stdin: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct LessonData {
    pub id: String,
    pub number: String,
    pub title: String,
    #[serde(default)]
    pub subtitle: String,
    pub active_file: String,
    #[serde(default)]
    pub project_files: Vec<String>,
    #[serde(default)]
    pub lore: String,
    #[serde(default)]
    pub source: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub files: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub blank_slate: bool,
}

impl LessonData {
    /// Returns the lesson's file map.
    ///
    /// For multi-file lessons (`files` non-empty), returns a clone of `self.files`.
    /// For legacy single-file lessons (`files` empty), synthesizes `{ self.active_file -> self.source }`.
    pub fn resolved_files(&self) -> BTreeMap<String, String> {
        if !self.files.is_empty() {
            return self.files.clone();
        }
        let mut out = BTreeMap::new();
        if !self.active_file.trim().is_empty() {
            out.insert(self.active_file.clone(), self.source.clone());
        }
        out
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct ChapterData {
    pub number: String,
    pub title: String,
    #[serde(alias = "episodes")]
    pub lessons: Vec<LessonData>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct CourseBundle {
    pub slug: String,
    pub title: String,
    #[serde(default)]
    pub runner_kind: RunnerKind,
    #[serde(default)]
    pub runner_config: RunnerConfig,
    #[serde(alias = "seasons")]
    pub chapters: Vec<ChapterData>,
}

/// Resolves the immediately preceding lesson's files for uniform inheritance across chapter
/// boundaries.
///
/// Returns an empty map if:
/// - `(ch_idx, l_idx)` is out of bounds,
/// - the target lesson has `blank_slate == true`, or
/// - the target lesson is the first lesson in the course.
pub fn previous_lesson_files(
    chapters: &[ChapterData],
    ch_idx: usize,
    l_idx: usize,
) -> BTreeMap<String, String> {
    let Some(chapter) = chapters.get(ch_idx) else {
        return BTreeMap::new();
    };
    let Some(current) = chapter.lessons.get(l_idx) else {
        return BTreeMap::new();
    };
    if current.blank_slate {
        return BTreeMap::new();
    }
    if l_idx > 0 {
        return chapter.lessons[l_idx - 1].resolved_files();
    }
    for prev_ch in (0..ch_idx).rev() {
        if let Some(prev_lesson) = chapters[prev_ch].lessons.last() {
            return prev_lesson.resolved_files();
        }
    }
    BTreeMap::new()
}

impl CourseBundle {
    pub fn total_lessons(&self) -> usize {
        self.chapters.iter().map(|c| c.lessons.len()).sum()
    }

    pub fn previous_lesson_files(&self, ch_idx: usize, l_idx: usize) -> BTreeMap<String, String> {
        previous_lesson_files(&self.chapters, ch_idx, l_idx)
    }
}

pub fn is_valid_slug(slug: &str) -> bool {
    let trimmed = slug.trim();
    !trimmed.is_empty()
        && trimmed == slug
        && !trimmed.starts_with('-')
        && trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        && !trimmed.chars().all(|c| c == '_')
}

fn has_windows_drive_prefix(segment: &str) -> bool {
    let bytes = segment.as_bytes();
    bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}

/// Validates and normalizes a relative file path inside a lesson's `files` map.
///
/// - Rejects empty paths, leading/trailing whitespace, NUL/control chars, backslashes (`\`),
///   leading/trailing `/`, empty segments (`//`), `.`, `..`, and Windows drive prefixes.
/// - Allows `src/main.rs`, `src/lib.rs`, `src/**/*.rs`, and normal project files like `data/input.txt`.
/// - Strictly blocks (case-insensitive) reserved Cargo/toolchain paths:
///   `Cargo.toml`, `Cargo.lock`, `build.rs`, `.cargo/**`, `target/**`, `rust-toolchain`, `rust-toolchain.toml`.
pub fn validate_lesson_file_path(path: &str) -> Result<String, String> {
    if path.is_empty() {
        return Err("Lesson file path cannot be empty.".to_string());
    }
    if path.chars().any(|c| c == '\0' || c.is_control()) {
        return Err("Lesson file path contains invalid control characters.".to_string());
    }
    if path != path.trim() {
        return Err(format!(
            "Invalid path '{path}': leading or trailing whitespace is not allowed."
        ));
    }
    if path.contains('\\') {
        return Err(format!(
            "Invalid path '{path}': use forward slashes ('/') instead of backslashes."
        ));
    }
    if path.starts_with('/') {
        return Err(format!(
            "Invalid path '{path}': absolute paths are not allowed."
        ));
    }
    if path.ends_with('/') {
        return Err(format!(
            "Invalid path '{path}': path must refer to a file, not a directory."
        ));
    }

    let mut segments = Vec::new();
    for seg in path.split('/') {
        if seg.is_empty() {
            return Err(format!(
                "Invalid path '{path}': empty path segments ('//') are not allowed."
            ));
        }
        if seg == "." || seg == ".." {
            return Err(format!(
                "Invalid path '{path}': '.' and '..' path segments are not allowed."
            ));
        }
        segments.push(seg);
    }

    if let Some(first) = segments.first()
        && has_windows_drive_prefix(first)
    {
        return Err(format!(
            "Invalid path '{path}': drive-prefixed paths are not allowed."
        ));
    }

    let normalized = segments.join("/");

    // Defense in depth: verify std::path::Path sees only normal components.
    for comp in Path::new(&normalized).components() {
        if !matches!(comp, Component::Normal(_)) {
            return Err(format!(
                "Invalid path '{path}': must be a clean relative path inside the project."
            ));
        }
    }

    let lower = normalized.to_ascii_lowercase();
    if lower == "cargo.toml" {
        return Err(
            "Edit Cargo.toml in Course Settings → Sandbox Cargo.toml, not in lesson files."
                .to_string(),
        );
    }
    if lower == "cargo.lock" {
        return Err(
            "Cargo.lock is managed automatically by Cargo and cannot be added to lesson files."
                .to_string(),
        );
    }
    if lower == "build.rs" {
        return Err("build.rs build scripts are not allowed in lesson files.".to_string());
    }
    if lower == ".cargo" || lower.starts_with(".cargo/") {
        return Err(
            "Files under .cargo/ are reserved and cannot be added to lesson files.".to_string(),
        );
    }
    if lower == "target" || lower.starts_with("target/") {
        return Err(
            "Files under target/ are reserved for Cargo build artifacts and cannot be added to lesson files."
                .to_string(),
        );
    }
    if lower == "rust-toolchain" || lower == "rust-toolchain.toml" {
        return Err("rust-toolchain override files are not allowed in lesson files.".to_string());
    }

    Ok(normalized)
}

/// Validates an entire lesson file set:
/// - Every path must pass `validate_lesson_file_path`.
/// - Rejects case-insensitive duplicate paths (e.g. `src/Theme.rs` vs `src/theme.rs`).
/// - Rejects file-vs-directory prefix collisions (e.g. `src/foo` vs `src/foo/bar.rs`).
pub fn validate_lesson_file_set(files: &BTreeMap<String, String>) -> Result<(), String> {
    let mut seen_lower: HashMap<String, String> = HashMap::with_capacity(files.len());
    let mut dir_prefixes: HashMap<String, String> = HashMap::new();

    for key in files.keys() {
        let normalized = validate_lesson_file_path(key)?;
        let lower = normalized.to_ascii_lowercase();
        if let Some(prev) = seen_lower.insert(lower.clone(), key.clone()) {
            return Err(format!(
                "Duplicate file path ignoring case: '{prev}' conflicts with '{key}'."
            ));
        }

        // Record all ancestor directory prefixes of this path.
        let mut cursor = lower.as_str();
        while let Some((parent, _)) = cursor.rsplit_once('/') {
            dir_prefixes
                .entry(parent.to_string())
                .or_insert_with(|| key.clone());
            cursor = parent;
        }
    }

    for (lower, orig) in &seen_lower {
        if let Some(child_example) = dir_prefixes.get(lower) {
            return Err(format!(
                "Path conflict: '{orig}' cannot be both a file and a directory (used by '{child_example}')."
            ));
        }
    }

    Ok(())
}

/// Validates an `extra_files` path key.
/// `Cargo.toml` is allowed as a read-only display entry; all other paths must be clean
/// relative paths inside the sandbox without targeting reserved Cargo/entry-point files.
pub fn validate_extra_file_path(rel_path: &str) -> Result<(), String> {
    if rel_path == "Cargo.toml" {
        return Ok(());
    }
    let normalized = validate_lesson_file_path(rel_path)
        .map_err(|e| format!("invalid extra_files path '{rel_path}': {e}"))?;
    let lower = normalized.to_ascii_lowercase();
    if matches!(lower.as_str(), "src/main.rs" | "src/lib.rs") {
        return Err(format!(
            "extra_files path '{rel_path}' targets a reserved Cargo or entry-point file"
        ));
    }
    Ok(())
}

fn is_reserved_sandbox_root_entry(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "target" | "cargo.toml" | "cargo.lock"
    )
}

fn prune_dir_recursive(
    current: &Path,
    rel_prefix: &str,
    desired_files: &HashSet<String>,
    desired_dirs: &HashSet<String>,
) -> Result<(), String> {
    let entries = std::fs::read_dir(current)
        .map_err(|e| format!("failed to read sandbox dir {}: {e}", current.display()))?;

    for entry in entries {
        let entry = entry.map_err(|e| format!("failed to inspect sandbox entry: {e}"))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if rel_prefix.is_empty() && is_reserved_sandbox_root_entry(&name) {
            continue;
        }
        let path = entry.path();
        let rel = if rel_prefix.is_empty() {
            name
        } else {
            format!("{rel_prefix}/{name}")
        };
        let ft = entry
            .file_type()
            .map_err(|e| format!("failed to inspect file type for {}: {e}", path.display()))?;

        if ft.is_dir() {
            if !desired_dirs.contains(&rel) {
                std::fs::remove_dir_all(&path)
                    .map_err(|e| format!("failed to prune stale sandbox directory '{rel}': {e}"))?;
            } else {
                prune_dir_recursive(&path, &rel, desired_files, desired_dirs)?;
            }
        } else if !desired_files.contains(&rel) {
            std::fs::remove_file(&path)
                .map_err(|e| format!("failed to prune stale sandbox file '{rel}': {e}"))?;
        }
    }
    Ok(())
}

/// Prunes ALL non-reserved files and directories under `root` that are not present in
/// `desired_files`, preserving ONLY top-level `target/`, `Cargo.toml`, and `Cargo.lock`.
pub fn prune_sandbox_root(
    root: &Path,
    desired_files: &BTreeMap<String, String>,
) -> Result<(), String> {
    if !root.exists() {
        return Ok(());
    }
    let mut file_set = HashSet::with_capacity(desired_files.len());
    let mut dir_set = HashSet::new();
    for rel in desired_files.keys() {
        file_set.insert(rel.clone());
        let mut cursor = rel.as_str();
        while let Some((parent, _)) = cursor.rsplit_once('/') {
            dir_set.insert(parent.to_string());
            cursor = parent;
        }
    }
    prune_dir_recursive(root, "", &file_set, &dir_set)
}

/// Synchronizes a Cargo sandbox directory on disk:
/// 1. Validates all `extra_files` (excluding read-only `"Cargo.toml"`) and `lesson_files`.
/// 2. Updates `Cargo.toml` (removing stale `Cargo.lock` if `Cargo.toml` changed).
/// 3. Prunes ALL stale non-reserved files/directories under `root` (preserving ONLY `target/`,
///    `Cargo.toml`, and `Cargo.lock`).
/// 4. Writes changed files from `extra_files` + `lesson_files` (preserving mtimes of unchanged files).
///
/// Returns `Ok(toml_changed)`.
pub fn sync_sandbox_files(
    root: &Path,
    cargo_toml: &str,
    extra_files: &HashMap<String, String>,
    lesson_files: &BTreeMap<String, String>,
) -> Result<bool, String> {
    let mut merged: BTreeMap<String, String> = BTreeMap::new();
    for (rel_path, content) in extra_files {
        if rel_path == "Cargo.toml" {
            continue;
        }
        validate_extra_file_path(rel_path)?;
        let norm = validate_lesson_file_path(rel_path)?;
        merged.insert(norm, content.clone());
    }
    for (rel_path, content) in lesson_files {
        let norm = validate_lesson_file_path(rel_path)?;
        merged.insert(norm, content.clone());
    }
    validate_lesson_file_set(&merged)?;

    std::fs::create_dir_all(root).map_err(|e| format!("failed to create sandbox dir: {e}"))?;

    let toml_path = root.join("Cargo.toml");
    let toml_changed = std::fs::read_to_string(&toml_path)
        .map(|existing| existing != cargo_toml)
        .unwrap_or(true);
    if toml_changed {
        std::fs::write(&toml_path, cargo_toml)
            .map_err(|e| format!("failed to write sandbox Cargo.toml: {e}"))?;
        let lock_path = root.join("Cargo.lock");
        if lock_path.exists() {
            let _ = std::fs::remove_file(&lock_path);
        }
    }

    prune_sandbox_root(root, &merged)?;

    for (rel_path, content) in &merged {
        let dst = root.join(rel_path);
        if let Some(parent) = dst.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create sandbox dir for '{rel_path}': {e}"))?;
        }
        let needs_write = std::fs::read_to_string(&dst)
            .map(|existing| existing != *content)
            .unwrap_or(true);
        if needs_write {
            std::fs::write(&dst, content)
                .map_err(|e| format!("failed to write sandbox file '{rel_path}': {e}"))?;
        }
    }

    Ok(toml_changed)
}

/// Byte offsets within a single physical line for one `/*@note...*/.../*@endnote*/` annotation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineNoteSpan {
    pub marker_start: usize,
    pub content_start: usize,
    pub content_end: usize,
    pub marker_end: usize,
    pub note: TokenNote,
}

#[derive(Clone, Debug, Default)]
pub struct ParsedLineMarkers {
    pub clean: String,
    pub skip_ranges: Vec<Range<usize>>,
    pub note_ranges: Vec<(Range<usize>, TokenNote)>,
    pub raw_notes: Vec<LineNoteSpan>,
}

pub fn unescape_note_text(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        let rest = &raw[i..];
        if rest.starts_with("\\\\") {
            out.push('\\');
            i += 2;
        } else if rest.starts_with("\\n") {
            out.push('\n');
            i += 2;
        } else if rest.starts_with("*\\/") {
            out.push_str("*/");
            i += 3;
        } else if let Some(ch) = rest.chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

pub fn escape_note_text(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let bytes = raw.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            out.push_str("\\\\");
            i += 1;
        } else if bytes[i] == b'\n' {
            out.push_str("\\n");
            i += 1;
        } else if bytes[i] == b'\r' {
            i += 1;
        } else if bytes[i] == b'*' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            out.push_str("*\\/");
            i += 2;
        } else if let Some(ch) = raw[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

fn parse_strict_hex_rrggbb(s: &str) -> Result<u32, String> {
    let Some(hex) = s.strip_prefix('#') else {
        return Err(format!(
            "invalid #hex accent color '{s}' (expected #rrggbb)"
        ));
    };
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!(
            "invalid #hex accent color '{s}' (expected #rrggbb)"
        ));
    }
    u32::from_str_radix(hex, 16)
        .map_err(|_| format!("invalid #hex accent color '{s}' (expected #rrggbb)"))
}

/// Parses an opening `/*@note...*/` marker starting at `start` within a single physical `line`.
/// Returns `(TokenNote, byte_offset_after_closing_star_slash)`.
pub fn parse_note_open_marker(line: &str, start: usize) -> Result<(TokenNote, usize), String> {
    if !line[start..].starts_with(NOTE_OPEN_PREFIX) {
        return Err("expected /*@note marker".to_string());
    }
    let mut i = start + NOTE_OPEN_PREFIX.len();
    let mut close_idx = None;
    while i < line.len() {
        let rest = &line[i..];
        if rest.starts_with("\\\\") || rest.starts_with("\\n") {
            i += 2;
        } else if rest.starts_with("*\\/") {
            i += 3;
        } else if rest.starts_with("*/") {
            close_idx = Some(i);
            break;
        } else if let Some(ch) = rest.chars().next() {
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    let Some(raw_end) = close_idx else {
        return Err("unclosed /*@note marker (missing '*/' on same line)".to_string());
    };
    let marker_end = raw_end + 2;
    let inner = &line[(start + NOTE_OPEN_PREFIX.len())..raw_end];
    let s = inner.trim_start();

    let (title, accent, body_raw) = if s.starts_with('[') {
        let mut j = 1;
        let mut bracket_end = None;
        while j < s.len() {
            let r = &s[j..];
            if r.starts_with("\\\\") || r.starts_with("\\n") {
                j += 2;
            } else if r.starts_with("*\\/") {
                j += 3;
            } else if r.starts_with(']') {
                bracket_end = Some(j);
                break;
            } else if let Some(ch) = r.chars().next() {
                j += ch.len_utf8();
            } else {
                break;
            }
        }
        let Some(b_end) = bracket_end else {
            return Err("malformed /*@note[...] header (missing ']')".to_string());
        };
        let header_raw = &s[1..b_end];
        let after_bracket = s[(b_end + 1)..].trim_start();
        let Some(body_raw) = after_bracket.strip_prefix(':') else {
            return Err("malformed /*@note[...] header (expected ':' after ']')".to_string());
        };

        if let Some((left, right)) = header_raw.split_once('|') {
            let title_str = unescape_note_text(left).trim().to_string();
            if title_str.is_empty() {
                return Err(
                    "empty title before '|' in /*@note[...] header (use /*@note[#rrggbb]: ...*/)"
                        .to_string(),
                );
            }
            let color_str = unescape_note_text(right);
            let color = parse_strict_hex_rrggbb(color_str.trim())?;
            (Some(title_str), Some(color), body_raw)
        } else {
            let header_text = unescape_note_text(header_raw).trim().to_string();
            if header_text.is_empty() {
                return Err("empty /*@note[] header".to_string());
            }
            if header_text.starts_with('#') {
                let color = parse_strict_hex_rrggbb(&header_text)?;
                (None, Some(color), body_raw)
            } else {
                (Some(header_text), None, body_raw)
            }
        }
    } else if let Some(body_raw) = s.strip_prefix(':') {
        (None, None, body_raw)
    } else {
        return Err("malformed /*@note header (expected ':' or '[...]:')".to_string());
    };

    let body = unescape_note_text(body_raw).trim().to_string();
    if body.is_empty() {
        return Err("/*@note has an empty note body".to_string());
    }

    Ok((
        TokenNote {
            title,
            body,
            accent,
        },
        marker_end,
    ))
}

/// Formats an opening `/*@note...*/` marker from a [`TokenNote`].
pub fn format_note_open(note: &TokenNote) -> String {
    let body = escape_note_text(note.body.trim());
    let title = note
        .title
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(escape_note_text);
    let accent = note.accent.map(|c| format!("#{:06x}", c & 0x00ff_ffff));

    match (title, accent) {
        (None, None) => format!("{NOTE_OPEN_PREFIX}: {body}*/"),
        (Some(t), None) => format!("{NOTE_OPEN_PREFIX}[{t}]: {body}*/"),
        (None, Some(c)) => format!("{NOTE_OPEN_PREFIX}[{c}]: {body}*/"),
        (Some(t), Some(c)) => format!("{NOTE_OPEN_PREFIX}[{t} | {c}]: {body}*/"),
    }
}

fn scan_line_markers(
    line: &str,
    in_skip: &mut bool,
    strict: bool,
) -> Result<ParsedLineMarkers, String> {
    let mut clean = String::with_capacity(line.len());
    let mut skip_ranges = Vec::new();
    let mut note_ranges = Vec::new();
    let mut raw_notes = Vec::new();
    let mut skip_start: Option<usize> = if *in_skip { Some(0) } else { None };
    let mut active_note: Option<(usize, usize, usize, TokenNote)> = None;
    let mut i = 0;

    while i < line.len() {
        let rest = &line[i..];
        if rest.starts_with(SKIP_OPEN) {
            if !*in_skip {
                *in_skip = true;
                skip_start = Some(clean.len());
            }
            i += SKIP_OPEN.len();
        } else if rest.starts_with(SKIP_CLOSE) {
            if *in_skip {
                if let Some(start) = skip_start.take()
                    && clean.len() > start
                {
                    skip_ranges.push(start..clean.len());
                }
                *in_skip = false;
            }
            i += SKIP_CLOSE.len();
        } else if rest.starts_with(NOTE_OPEN_PREFIX) {
            if active_note.is_some() && strict {
                return Err("nested /*@note...*/ markers are not allowed".to_string());
            }
            match parse_note_open_marker(line, i) {
                Ok((note, marker_end)) => {
                    if active_note.is_none() {
                        active_note = Some((i, marker_end, clean.len(), note));
                    }
                    i = marker_end;
                }
                Err(err) => {
                    if strict {
                        return Err(err);
                    }
                    if let Some(ch) = rest.chars().next() {
                        clean.push(ch);
                        i += ch.len_utf8();
                    } else {
                        break;
                    }
                }
            }
        } else if rest.starts_with(NOTE_CLOSE) {
            match active_note.take() {
                Some((marker_start, content_start, clean_start, note)) => {
                    if strict && clean[clean_start..].trim().is_empty() {
                        return Err(
                            "/*@note...*/ has an empty annotated target before /*@endnote*/"
                                .to_string(),
                        );
                    }
                    if clean.len() > clean_start {
                        note_ranges.push((clean_start..clean.len(), note.clone()));
                    }
                    raw_notes.push(LineNoteSpan {
                        marker_start,
                        content_start,
                        content_end: i,
                        marker_end: i + NOTE_CLOSE.len(),
                        note,
                    });
                }
                None if strict => {
                    return Err("stray /*@endnote*/ without matching /*@note...*/".to_string());
                }
                None => {}
            }
            i += NOTE_CLOSE.len();
        } else if let Some(ch) = rest.chars().next() {
            clean.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }

    if strict && active_note.is_some() {
        return Err("unclosed /*@note...*/ (missing /*@endnote*/ on same line)".to_string());
    }

    if *in_skip
        && let Some(start) = skip_start
        && clean.len() > start
    {
        skip_ranges.push(start..clean.len());
    }

    Ok(ParsedLineMarkers {
        clean,
        skip_ranges,
        note_ranges,
        raw_notes,
    })
}

/// Leniently parses and strips `/*@skip*/`, `/*@endskip*/`, `/*@note...*/`, and `/*@endnote*/`
/// from a single physical line of code.
pub fn parse_line_markers_lenient(line: &str, in_skip: &mut bool) -> ParsedLineMarkers {
    scan_line_markers(line, in_skip, false).unwrap_or_default()
}

/// Validates all `/*@note...*/.../*@endnote*/` annotations in a lesson source file.
pub fn validate_note_annotations(source: &str) -> Result<(), String> {
    let mut in_skip = false;
    for (line_idx, raw_line) in source.lines().enumerate() {
        let trimmed = raw_line.trim_start();
        let code = if let Some(rest) = trimmed.strip_prefix("/// @static") {
            rest.strip_prefix(' ').unwrap_or(rest)
        } else {
            raw_line
        };
        if let Err(err) = scan_line_markers(code, &mut in_skip, true) {
            return Err(format!("Line {}: {err}", line_idx + 1));
        }
    }
    Ok(())
}

pub fn strip_static_prefix(source: &str) -> String {
    let mut in_skip = false;
    source
        .lines()
        .map(|raw| {
            let trimmed = raw.trim_start();
            let (is_static, code) = if let Some(rest) = trimmed.strip_prefix("/// @static") {
                if rest.trim().is_empty() {
                    (true, "")
                } else {
                    (true, rest.strip_prefix(' ').unwrap_or(rest))
                }
            } else {
                (false, raw)
            };
            let parsed = parse_line_markers_lenient(code, &mut in_skip);
            if is_static && parsed.clean.trim().is_empty() {
                String::new()
            } else {
                parsed.clean
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Counts the lines that `current` adds relative to `previous`.
///
/// Mirrors the learner's line diff closely enough to detect the failure mode this guard exists
/// for: a lesson whose active file only deletes lines from its predecessor has zero editable
/// lines, so `target_chars` stays 0 and the lesson can never be completed.
fn added_line_count(previous: &str, current: &str) -> usize {
    let a: Vec<&str> = previous.lines().collect();
    let b: Vec<&str> = current.lines().collect();
    if b.is_empty() {
        return 0;
    }
    let mut dp = vec![0usize; b.len() + 1];
    for i in 1..=a.len() {
        let mut diagonal = 0;
        for j in 1..=b.len() {
            let up = dp[j];
            if a[i - 1] == b[j - 1] {
                dp[j] = diagonal + 1;
            } else {
                dp[j] = dp[j].max(dp[j - 1]);
            }
            diagonal = up;
        }
    }
    b.len() - dp[b.len()]
}

/// Rejects lessons that inherit an identical active file or only delete lines from it.
fn validate_typing_targets(bundle: &CourseBundle) -> Vec<String> {
    let mut errors = Vec::new();

    for (c_idx, chapter) in bundle.chapters.iter().enumerate() {
        for (l_idx, lesson) in chapter.lessons.iter().enumerate() {
            let current_files = lesson.resolved_files();
            let Some(current) = current_files.get(&lesson.active_file) else {
                continue;
            };
            let previous_files = previous_lesson_files(&bundle.chapters, c_idx, l_idx);
            let Some(previous) = previous_files.get(&lesson.active_file) else {
                continue;
            };

            let previous = strip_static_prefix(previous);
            let current = strip_static_prefix(current);
            if previous == current {
                errors.push(format!(
                    "Course '{}' C{}L{} ({}): active_file '{}' is identical to the previous lesson, so there is nothing to type.",
                    bundle.slug, chapter.number, lesson.number, lesson.id, lesson.active_file
                ));
            } else if added_line_count(&previous, &current) == 0 {
                errors.push(format!(
                    "Course '{}' C{}L{} ({}): active_file '{}' only deletes lines from the previous lesson, so there is nothing to type.",
                    bundle.slug, chapter.number, lesson.number, lesson.id, lesson.active_file
                ));
            }
        }
    }

    errors
}

/// Validates a `CourseBundle` and returns all validation errors found.
/// An empty `Vec` indicates a valid bundle.
pub fn validate_bundle_all(bundle: &CourseBundle) -> Vec<String> {
    let mut errors = Vec::new();

    if !is_valid_slug(&bundle.slug) {
        errors.push(format!(
            "Course slug '{}' must be non-empty ASCII [A-Za-z0-9-_].",
            bundle.slug
        ));
    }
    if bundle.title.trim().is_empty() {
        errors.push(format!(
            "Course '{}' must have a non-empty title.",
            bundle.slug
        ));
    }
    if bundle.chapters.is_empty() || bundle.total_lessons() == 0 {
        errors.push(format!(
            "Course '{}' must contain at least one chapter and lesson.",
            bundle.slug
        ));
    }

    let mut extra_paths: Vec<&String> = bundle.runner_config.extra_files.keys().collect();
    extra_paths.sort();
    for rel_path in extra_paths {
        if let Err(e) = validate_extra_file_path(rel_path) {
            errors.push(format!("Course '{}': {e}", bundle.slug));
        }
    }

    let mut seen_chapter_numbers = HashSet::new();
    // Enforce course-wide unique lesson IDs because progress.json keys typed_by_lesson by lesson.id.
    let mut seen_lesson_ids = HashSet::new();

    for (c_idx, chapter) in bundle.chapters.iter().enumerate() {
        if chapter.number.trim().is_empty() {
            errors.push(format!(
                "Course '{}': chapter {} has an empty number.",
                bundle.slug,
                c_idx + 1
            ));
        }
        if chapter.title.trim().is_empty() {
            errors.push(format!(
                "Course '{}' C{}: chapter has an empty title.",
                bundle.slug, chapter.number
            ));
        }
        if !chapter.number.trim().is_empty()
            && !seen_chapter_numbers.insert(chapter.number.as_str())
        {
            errors.push(format!(
                "Course '{}': duplicate chapter number '{}'.",
                bundle.slug, chapter.number
            ));
        }
        if chapter.lessons.is_empty() {
            errors.push(format!(
                "Course '{}' C{}: chapter must contain at least one lesson.",
                bundle.slug, chapter.number
            ));
        }
        for (l_idx, lesson) in chapter.lessons.iter().enumerate() {
            if lesson.id.trim().is_empty() {
                errors.push(format!(
                    "Course '{}' C{}: lesson {} has an empty id.",
                    bundle.slug,
                    chapter.number,
                    l_idx + 1
                ));
            } else if !seen_lesson_ids.insert(lesson.id.as_str()) {
                errors.push(format!(
                    "Course '{}': duplicate lesson id '{}' (must be unique across the entire course).",
                    bundle.slug, lesson.id
                ));
            }
            if lesson.title.trim().is_empty() {
                errors.push(format!(
                    "Course '{}' C{}L{} ({}): empty lesson title.",
                    bundle.slug, chapter.number, lesson.number, lesson.id
                ));
            }
            if lesson.active_file.trim().is_empty() {
                errors.push(format!(
                    "Course '{}' C{}L{} ({}): empty active_file.",
                    bundle.slug, chapter.number, lesson.number, lesson.id
                ));
            } else if let Err(e) = validate_lesson_file_path(&lesson.active_file) {
                errors.push(format!(
                    "Course '{}' C{}L{} ({}): invalid active_file '{}': {e}",
                    bundle.slug, chapter.number, lesson.number, lesson.id, lesson.active_file
                ));
            } else if !lesson.files.is_empty() {
                if !lesson.files.contains_key(&lesson.active_file) {
                    errors.push(format!(
                        "Course '{}' C{}L{} ({}): active_file '{}' is missing from files.",
                        bundle.slug, chapter.number, lesson.number, lesson.id, lesson.active_file
                    ));
                }
            } else if !lesson.project_files.is_empty()
                && !lesson.project_files.contains(&lesson.active_file)
            {
                errors.push(format!(
                    "Course '{}' C{}L{} ({}): active_file '{}' is missing from project_files.",
                    bundle.slug, chapter.number, lesson.number, lesson.id, lesson.active_file
                ));
            }

            if !lesson.files.is_empty() {
                if let Err(e) = validate_lesson_file_set(&lesson.files) {
                    errors.push(format!(
                        "Course '{}' C{}L{} ({}): {e}",
                        bundle.slug, chapter.number, lesson.number, lesson.id
                    ));
                }
                if lesson.files.values().all(|src| src.trim().is_empty()) {
                    errors.push(format!(
                        "Course '{}' C{}L{} ({}): all lesson files are empty.",
                        bundle.slug, chapter.number, lesson.number, lesson.id
                    ));
                }
                for (path, src) in &lesson.files {
                    if let Err(e) = validate_note_annotations(src) {
                        errors.push(format!(
                            "Course '{}' C{}L{} ({}) file '{path}': {e}",
                            bundle.slug, chapter.number, lesson.number, lesson.id
                        ));
                    }
                }
            } else if lesson.source.trim().is_empty() {
                errors.push(format!(
                    "Course '{}' C{}L{} ({}): empty lesson source.",
                    bundle.slug, chapter.number, lesson.number, lesson.id
                ));
            } else if let Err(e) = validate_note_annotations(&lesson.source) {
                errors.push(format!(
                    "Course '{}' C{}L{} ({}): {e}",
                    bundle.slug, chapter.number, lesson.number, lesson.id
                ));
            }

            if !lesson.files.is_empty() {
                if let Some(active_source) = lesson.files.get(&lesson.active_file)
                    && *active_source != lesson.source
                {
                    errors.push(format!(
                        "Course '{}' C{}L{} ({}): source must match files[active_file].",
                        bundle.slug, chapter.number, lesson.number, lesson.id
                    ));
                }
                let mut file_keys: Vec<&String> = lesson.files.keys().collect();
                let mut project_keys: Vec<&String> = lesson.project_files.iter().collect();
                file_keys.sort();
                project_keys.sort();
                if file_keys != project_keys {
                    errors.push(format!(
                        "Course '{}' C{}L{} ({}): project_files must match files keys.",
                        bundle.slug, chapter.number, lesson.number, lesson.id
                    ));
                }
            }

            for artifact in ["<Listing", "<!--", "<img", "<figure", "<figcaption"] {
                if lesson.lore.contains(artifact) {
                    errors.push(format!(
                        "Course '{}' C{}L{} ({}): lore contains reserved HTML artifact '{}'.",
                        bundle.slug, chapter.number, lesson.number, lesson.id, artifact
                    ));
                }
            }
        }
    }

    errors.extend(validate_typing_targets(bundle));

    errors
}

/// Validates a `CourseBundle`, returning the first validation error if any.
pub fn validate_bundle(bundle: &CourseBundle) -> Result<(), String> {
    match validate_bundle_all(bundle).into_iter().next() {
        Some(err) => Err(err),
        None => Ok(()),
    }
}

/// Validates a `CourseFile` wrapper and returns all validation errors found.
pub fn validate_course_file(file: &CourseFile) -> Vec<String> {
    validate_bundle_all(&file.bundle)
}

/// Parses a JSON string as either a `CourseFile` or bare `CourseBundle` and returns
/// all validation errors. Returns `Err` only if the JSON cannot be deserialized.
pub fn validate_bundle_json(json: &str) -> Result<Vec<String>, String> {
    let bundle = match serde_json::from_str::<CourseFile>(json) {
        Ok(cf) => cf.bundle,
        Err(_) => {
            serde_json::from_str::<CourseBundle>(json).map_err(|e| format!("invalid JSON: {e}"))?
        }
    };
    Ok(validate_bundle_all(&bundle))
}

struct TempSandboxGuard(PathBuf);

impl Drop for TempSandboxGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn target_dir_from_env() -> Option<PathBuf> {
    std::env::var_os("CODESTEP_VALIDATE_TARGET_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

fn resolve_validate_target_dir(default_dir_name: &str) -> PathBuf {
    target_dir_from_env().unwrap_or_else(|| std::env::temp_dir().join(default_dir_name))
}

fn resolve_gpui_validate_target_dir() -> PathBuf {
    resolve_validate_target_dir("codestep-validate-gpui-target")
}

fn resolve_wgpu_validate_target_dir() -> PathBuf {
    resolve_validate_target_dir("codestep-validate-wgpu-target")
}

fn validate_wgsl_files(
    bundle_slug: &str,
    chapter_number: &str,
    lesson: &LessonData,
    files: &BTreeMap<String, String>,
) -> Result<(), String> {
    for (path, content) in files {
        if !path.to_ascii_lowercase().ends_with(".wgsl") {
            continue;
        }
        let error = |message: String| {
            format!(
                "Course '{}' C{}L{} ({}), WGSL shader '{}': {message}",
                bundle_slug, chapter_number, lesson.number, lesson.id, path
            )
        };
        if content.trim().is_empty() {
            return Err(error("cannot be empty".to_owned()));
        }
        let module = naga::front::wgsl::parse_str(content)
            .map_err(|err| error(err.emit_to_string(content)))?;
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(&module)
        .map_err(|err| error(err.emit_to_string(content)))?;
    }
    Ok(())
}

fn prepare_lesson_check_files(lesson: &LessonData) -> Result<BTreeMap<String, String>, String> {
    let resolved = lesson.resolved_files();
    validate_lesson_file_set(&resolved)?;

    let mut stripped: BTreeMap<String, String> = resolved
        .into_iter()
        .map(|(k, v)| (k, strip_static_prefix(&v)))
        .collect();

    // Legacy single-file lessons whose active_file is neither src/main.rs nor src/lib.rs
    // are routed to src/main.rs or src/lib.rs so Cargo can compile them.
    if stripped.len() == 1
        && !stripped.contains_key("src/main.rs")
        && !stripped.contains_key("src/lib.rs")
    {
        let only_src = stripped.values().next().cloned().unwrap_or_default();
        let is_bin = lesson.active_file.ends_with("main.rs") || only_src.contains("fn main(");
        stripped.clear();
        stripped.insert(
            if is_bin {
                "src/main.rs".to_string()
            } else {
                "src/lib.rs".to_string()
            },
            only_src,
        );
    }

    Ok(stripped)
}

fn check_lessons_with_cargo(
    bundle: &CourseBundle,
    expected_kind: RunnerKind,
    cargo_toml: &str,
    tmp_prefix: &str,
    target_dir_override: Option<PathBuf>,
) -> Result<usize, String> {
    validate_bundle(bundle)?;
    if bundle.runner_kind != expected_kind {
        return Ok(0);
    }
    let tmp_dir = std::env::temp_dir().join(format!(
        "{tmp_prefix}-{}-{}",
        bundle.slug,
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&tmp_dir);
    let _guard = TempSandboxGuard(tmp_dir.clone());

    let mut checked = 0usize;
    let target_dir = target_dir_override.unwrap_or_else(|| tmp_dir.join("target"));
    for chapter in &bundle.chapters {
        for lesson in &chapter.lessons {
            let stripped = prepare_lesson_check_files(lesson)?;
            validate_wgsl_files(&bundle.slug, &chapter.number, lesson, &stripped)?;

            if let Err(err) = sync_sandbox_files(
                &tmp_dir,
                cargo_toml,
                &bundle.runner_config.extra_files,
                &stripped,
            ) {
                return Err(format!(
                    "Course '{}' C{}L{} ({}): {err}",
                    bundle.slug, chapter.number, lesson.number, lesson.id
                ));
            }

            let has_main = stripped.contains_key("src/main.rs");
            let has_lib = stripped.contains_key("src/lib.rs");

            let mut cmd = Command::new("cargo");
            cmd.args(["check", "--manifest-path"])
                .arg(tmp_dir.join("Cargo.toml"))
                .arg("--target-dir")
                .arg(&target_dir);
            match (has_main, has_lib) {
                (true, true) => {
                    cmd.args(["--lib", "--bins"]);
                }
                (true, false) => {
                    cmd.arg("--bins");
                }
                (false, true) => {
                    cmd.arg("--lib");
                }
                (false, false) => {
                    cmd.arg("--all-targets");
                }
            }

            let out = cmd
                .output()
                .map_err(|e| format!("failed to run cargo check for {}: {e}", lesson.id))?;
            if !out.status.success() {
                let stderr = String::from_utf8_lossy(&out.stderr);
                return Err(format!(
                    "Course '{}' C{}L{} ({}) failed `cargo check`:\n{stderr}",
                    bundle.slug, chapter.number, lesson.number, lesson.id
                ));
            }
            checked += 1;
        }
    }

    Ok(checked)
}

pub fn check_cli_lessons(bundle: &CourseBundle) -> Result<usize, String> {
    let project_name = bundle
        .runner_config
        .project_name
        .as_deref()
        .unwrap_or(&bundle.slug);
    let cargo_toml = bundle.runner_config.cargo_toml.clone().unwrap_or_else(|| {
        format!("[package]\nname = \"{project_name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n")
    });
    check_lessons_with_cargo(
        bundle,
        RunnerKind::RustCli,
        &cargo_toml,
        "codestep-validate",
        target_dir_from_env(),
    )
}

/// Validates and compiles every lesson in a `RunnerKind::RustGpui` course using `cargo check`.
///
/// Reuses `CODESTEP_VALIDATE_TARGET_DIR` (or a persistent temp target directory) so GPUI
/// dependencies are compiled once across lessons and runs.
pub fn check_gpui_lessons(bundle: &CourseBundle) -> Result<usize, String> {
    let cargo_toml = bundle
        .runner_config
        .cargo_toml
        .clone()
        .unwrap_or_else(|| DEFAULT_GPUI_CARGO_TOML.to_string());
    check_lessons_with_cargo(
        bundle,
        RunnerKind::RustGpui,
        &cargo_toml,
        "codestep-validate-gpui",
        Some(resolve_gpui_validate_target_dir()),
    )
}

/// Validates and compiles every lesson in a `RunnerKind::RustWgpu` course using `cargo check`.
///
/// Reuses `CODESTEP_VALIDATE_TARGET_DIR` (or a persistent temp target directory) so wgpu
/// dependencies are compiled once across lessons and runs.
pub fn check_wgpu_lessons(bundle: &CourseBundle) -> Result<usize, String> {
    let cargo_toml = bundle
        .runner_config
        .cargo_toml
        .clone()
        .unwrap_or_else(|| DEFAULT_WGPU_CARGO_TOML.to_string());
    check_lessons_with_cargo(
        bundle,
        RunnerKind::RustWgpu,
        &cargo_toml,
        "codestep-validate-wgpu",
        Some(resolve_wgpu_validate_target_dir()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_lesson(id: &str, number: &str, title: &str, source: &str) -> LessonData {
        LessonData {
            id: id.to_string(),
            number: number.to_string(),
            title: title.to_string(),
            subtitle: String::new(),
            active_file: "src/main.rs".to_string(),
            project_files: vec!["Cargo.toml".to_string(), "src/main.rs".to_string()],
            lore: String::new(),
            source: source.to_string(),
            files: BTreeMap::new(),
            blank_slate: false,
        }
    }

    fn sample_bundle() -> CourseBundle {
        CourseBundle {
            slug: "sample-course".to_string(),
            title: "Sample".to_string(),
            runner_kind: RunnerKind::RustCli,
            runner_config: RunnerConfig::default(),
            chapters: vec![
                ChapterData {
                    number: "01".to_string(),
                    title: "Chapter 1".to_string(),
                    lessons: vec![sample_lesson("s1e01", "01", "Hello", "fn main() {}")],
                },
                ChapterData {
                    number: "02".to_string(),
                    title: "Chapter 2".to_string(),
                    lessons: vec![sample_lesson(
                        "s2e01",
                        "01",
                        "World",
                        "fn main() {\n    println!(\"hi\");\n}",
                    )],
                },
            ],
        }
    }

    #[test]
    fn rejects_deletion_only_lesson_with_no_typing_target() {
        let mut b = sample_bundle();
        b.chapters[0].lessons[0].source = "fn main() {\n    println!(\"hi\");\n}".to_string();
        b.chapters[1].lessons[0].source = "fn main() {\n}".to_string();
        let errors = validate_bundle_all(&b);
        assert!(
            errors
                .iter()
                .any(|e| e.contains("only deletes lines from the previous lesson")),
            "{errors:?}"
        );
    }

    #[test]
    fn rejects_identical_inherited_active_file() {
        let mut b = sample_bundle();
        let source = b.chapters[0].lessons[0].source.clone();
        b.chapters[1].lessons[0].source = source;
        let errors = validate_bundle_all(&b);
        assert!(
            errors
                .iter()
                .any(|e| e.contains("identical to the previous lesson")),
            "{errors:?}"
        );
    }

    #[test]
    fn blank_slate_may_repeat_the_same_source() {
        let mut b = sample_bundle();
        let source = b.chapters[0].lessons[0].source.clone();
        b.chapters[1].lessons[0].blank_slate = true;
        b.chapters[1].lessons[0].source = source;
        assert!(validate_bundle_all(&b).is_empty());
    }

    #[test]
    fn rejects_mdbook_artifacts_in_lore() {
        let mut b = sample_bundle();
        b.chapters[0].lessons[0].lore =
            "<Listing number=\"1-1\" caption=\"Example\"></Listing>".to_string();
        let errors = validate_bundle_all(&b);
        assert!(
            errors
                .iter()
                .any(|e| e.contains("reserved HTML artifact '<Listing'")),
            "{errors:?}"
        );
    }

    #[test]
    fn rejects_source_files_mismatch() {
        let mut b = sample_bundle();
        let lesson = &mut b.chapters[0].lessons[0];
        lesson.files = BTreeMap::from([("src/main.rs".to_string(), "fn main() {}".to_string())]);
        lesson.project_files = vec!["src/main.rs".to_string()];
        lesson.source = "fn main() { }".to_string();
        let errors = validate_bundle_all(&b);
        assert!(
            errors
                .iter()
                .any(|e| e.contains("source must match files[active_file]")),
            "{errors:?}"
        );
    }

    #[test]
    fn valid_bundle_passes_with_zero_errors() {
        let b = sample_bundle();
        assert!(validate_bundle(&b).is_ok());
        assert!(validate_bundle_all(&b).is_empty());

        let cf = CourseFile {
            published: true,
            bundle: b.clone(),
        };
        assert!(validate_course_file(&cf).is_empty());

        let bundle_json = serde_json::to_string(&b).unwrap();
        assert!(validate_bundle_json(&bundle_json).unwrap().is_empty());

        let file_json = serde_json::to_string(&cf).unwrap();
        assert!(validate_bundle_json(&file_json).unwrap().is_empty());
    }

    #[test]
    fn validates_slugs() {
        assert!(is_valid_slug("gpui-dashboard"));
        assert!(is_valid_slug("rust_cli_101"));
        assert!(is_valid_slug("Course01"));

        assert!(!is_valid_slug(""));
        assert!(!is_valid_slug("   "));
        assert!(!is_valid_slug(" leading-space"));
        assert!(!is_valid_slug("trailing-space "));
        assert!(!is_valid_slug("has space"));
        assert!(!is_valid_slug("has/slash"));
        assert!(!is_valid_slug("___"));
        assert!(!is_valid_slug("-demo"));
        assert!(!is_valid_slug("café"));
    }

    #[test]
    fn validates_lesson_file_paths() {
        assert_eq!(
            validate_lesson_file_path("src/main.rs").unwrap(),
            "src/main.rs"
        );
        assert_eq!(
            validate_lesson_file_path("src/lib.rs").unwrap(),
            "src/lib.rs"
        );
        assert_eq!(
            validate_lesson_file_path("src/ui/panel.rs").unwrap(),
            "src/ui/panel.rs"
        );
        assert_eq!(
            validate_lesson_file_path("data/input.txt").unwrap(),
            "data/input.txt"
        );

        // Traversal, control chars, backslashes, empty segments, absolute paths
        assert!(validate_lesson_file_path("").is_err());
        assert!(validate_lesson_file_path(" src/main.rs").is_err());
        assert!(validate_lesson_file_path("src/main.rs ").is_err());
        assert!(validate_lesson_file_path("src\\main.rs").is_err());
        assert!(validate_lesson_file_path("/etc/passwd").is_err());
        assert!(validate_lesson_file_path("src/").is_err());
        assert!(validate_lesson_file_path("src//main.rs").is_err());
        assert!(validate_lesson_file_path("./src/main.rs").is_err());
        assert!(validate_lesson_file_path("../escape.rs").is_err());
        assert!(validate_lesson_file_path("src/../escape.rs").is_err());
        assert!(validate_lesson_file_path("src/a\0b.rs").is_err());
        assert!(validate_lesson_file_path("src/a\nb.rs").is_err());
        assert!(validate_lesson_file_path("C:/src/main.rs").is_err());

        // Reserved Cargo / toolchain files (case-insensitive)
        let cargo_err = validate_lesson_file_path("Cargo.toml").unwrap_err();
        assert!(cargo_err.contains("Course Settings"), "got: {cargo_err}");
        assert!(validate_lesson_file_path("CARGO.TOML").is_err());
        assert!(validate_lesson_file_path("Cargo.lock").is_err());
        assert!(validate_lesson_file_path("cargo.lock").is_err());
        assert!(validate_lesson_file_path("build.rs").is_err());
        assert!(validate_lesson_file_path("BUILD.RS").is_err());
        assert!(validate_lesson_file_path(".cargo").is_err());
        assert!(validate_lesson_file_path(".cargo/config.toml").is_err());
        assert!(validate_lesson_file_path(".CARGO/config.toml").is_err());
        assert!(validate_lesson_file_path("target").is_err());
        assert!(validate_lesson_file_path("target/debug/app").is_err());
        assert!(validate_lesson_file_path("TARGET/release/app").is_err());
        assert!(validate_lesson_file_path("rust-toolchain").is_err());
        assert!(validate_lesson_file_path("rust-toolchain.toml").is_err());
        assert!(validate_lesson_file_path("RUST-TOOLCHAIN.TOML").is_err());
    }

    #[test]
    fn validates_lesson_file_set_collisions() {
        let mut ok_files = BTreeMap::new();
        ok_files.insert("src/main.rs".to_string(), "fn main() {}".to_string());
        ok_files.insert(
            "src/theme.rs".to_string(),
            "pub const A: u32 = 1;".to_string(),
        );
        ok_files.insert("data/input.txt".to_string(), "42".to_string());
        assert!(validate_lesson_file_set(&ok_files).is_ok());

        // Case-insensitive duplicate
        let mut dup_case = BTreeMap::new();
        dup_case.insert("src/Theme.rs".to_string(), String::new());
        dup_case.insert("src/theme.rs".to_string(), String::new());
        let err = validate_lesson_file_set(&dup_case).unwrap_err();
        assert!(err.contains("ignoring case"), "got: {err}");

        // File vs directory prefix collision
        let mut dir_collision = BTreeMap::new();
        dir_collision.insert("src/foo".to_string(), String::new());
        dir_collision.insert("src/foo-extra.rs".to_string(), String::new());
        dir_collision.insert("src/foo/bar.rs".to_string(), String::new());
        let err = validate_lesson_file_set(&dir_collision).unwrap_err();
        assert!(
            err.contains("cannot be both a file and a directory"),
            "got: {err}"
        );

        // Case-insensitive file vs directory collision
        let mut dir_case_collision = BTreeMap::new();
        dir_case_collision.insert("src/Foo".to_string(), String::new());
        dir_case_collision.insert("src/foo/bar.rs".to_string(), String::new());
        assert!(validate_lesson_file_set(&dir_case_collision).is_err());
    }

    #[test]
    fn validates_extra_file_paths() {
        assert!(validate_extra_file_path("Cargo.toml").is_ok());
        assert!(validate_extra_file_path("src/theme.rs").is_ok());
        assert!(validate_extra_file_path("src/models/user.rs").is_ok());

        assert!(validate_extra_file_path("").is_err());
        assert!(validate_extra_file_path("../escape.rs").is_err());
        assert!(validate_extra_file_path("src/../../escape.rs").is_err());
        assert!(validate_extra_file_path("/etc/passwd").is_err());
        assert!(validate_extra_file_path("build.rs").is_err());
        assert!(validate_extra_file_path("BUILD.RS").is_err());
        assert!(validate_extra_file_path("src/main.rs").is_err());
        assert!(validate_extra_file_path("src/lib.rs").is_err());
        assert!(validate_extra_file_path("Cargo.lock").is_err());
        assert!(validate_extra_file_path(".cargo/config.toml").is_err());
        assert!(validate_extra_file_path(".cargo").is_err());
        assert!(validate_extra_file_path("target/foo").is_err());
        assert!(validate_extra_file_path("rust-toolchain.toml").is_err());
    }

    #[test]
    fn resolved_files_handles_legacy_and_multi_file() {
        let legacy = sample_lesson("l1", "01", "Legacy", "fn main() {}");
        let resolved = legacy.resolved_files();
        assert_eq!(resolved.len(), 1);
        assert_eq!(
            resolved.get("src/main.rs").map(String::as_str),
            Some("fn main() {}")
        );

        let mut multi = sample_lesson("l2", "02", "Multi", "ignored");
        multi
            .files
            .insert("src/main.rs".to_string(), "mod a; fn main() {}".to_string());
        multi
            .files
            .insert("src/a.rs".to_string(), "pub fn hi() {}".to_string());
        let resolved_multi = multi.resolved_files();
        assert_eq!(resolved_multi.len(), 2);
        assert_eq!(
            resolved_multi.get("src/a.rs").map(String::as_str),
            Some("pub fn hi() {}")
        );
    }

    #[test]
    fn previous_lesson_files_inherits_across_chapters_and_respects_blank_slate() {
        let mut l1 = sample_lesson("c1l1", "01", "L1", "fn main() { /* 1 */ }");
        l1.files.insert(
            "src/main.rs".to_string(),
            "fn main() { /* 1 */ }".to_string(),
        );
        let mut l2 = sample_lesson("c1l2", "02", "L2", "");
        l2.files.insert(
            "src/main.rs".to_string(),
            "mod theme; fn main() {}".to_string(),
        );
        l2.files.insert(
            "src/theme.rs".to_string(),
            "pub const X: u32 = 1;".to_string(),
        );

        let l3 = sample_lesson("c2l1", "01", "L3", "fn main() { /* 3 */ }");
        let mut l4 = sample_lesson("c2l2", "02", "L4", "fn main() { /* 4 */ }");
        l4.blank_slate = true;

        let bundle = CourseBundle {
            slug: "inherit-test".to_string(),
            title: "Inherit".to_string(),
            runner_kind: RunnerKind::RustCli,
            runner_config: RunnerConfig::default(),
            chapters: vec![
                ChapterData {
                    number: "01".to_string(),
                    title: "Ch1".to_string(),
                    lessons: vec![l1, l2],
                },
                ChapterData {
                    number: "02".to_string(),
                    title: "Ch2".to_string(),
                    lessons: vec![l3, l4],
                },
            ],
        };

        // First lesson in course -> empty
        assert!(bundle.previous_lesson_files(0, 0).is_empty());
        // Second lesson in ch1 -> inherits l1
        assert_eq!(
            bundle
                .previous_lesson_files(0, 1)
                .get("src/main.rs")
                .map(String::as_str),
            Some("fn main() { /* 1 */ }")
        );
        // First lesson in ch2 -> crosses chapter boundary and inherits l2's multi-file map
        let c2l1_prev = bundle.previous_lesson_files(1, 0);
        assert_eq!(c2l1_prev.len(), 2);
        assert!(c2l1_prev.contains_key("src/theme.rs"));
        // Lesson with blank_slate = true -> empty
        assert!(bundle.previous_lesson_files(1, 1).is_empty());
    }

    #[test]
    fn sync_sandbox_files_prunes_stale_entries_and_preserves_reserved() {
        let dir = std::env::temp_dir().join(format!(
            "codestep-validate-prune-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("target/debug")).unwrap();
        std::fs::write(dir.join("target/debug/cached"), "keep").unwrap();
        std::fs::write(dir.join("Cargo.lock"), "# lock").unwrap();
        std::fs::create_dir_all(dir.join("src/old_mod")).unwrap();
        std::fs::write(dir.join("src/old_mod/stale.rs"), "old").unwrap();
        std::fs::write(dir.join("stale_root.txt"), "old").unwrap();

        let cargo_toml = "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2024\"\n";
        std::fs::write(dir.join("Cargo.toml"), cargo_toml).unwrap();

        let mut lesson_files = BTreeMap::new();
        lesson_files.insert("src/main.rs".to_string(), "fn main() {}".to_string());
        lesson_files.insert("data/input.txt".to_string(), "hello".to_string());

        let changed = sync_sandbox_files(&dir, cargo_toml, &HashMap::new(), &lesson_files).unwrap();
        assert!(!changed);
        assert!(
            dir.join("target/debug/cached").exists(),
            "target/ must be preserved"
        );
        assert!(
            dir.join("Cargo.lock").exists(),
            "Cargo.lock must be preserved when Cargo.toml unchanged"
        );
        assert!(dir.join("Cargo.toml").exists());
        assert!(dir.join("src/main.rs").exists());
        assert!(dir.join("data/input.txt").exists());
        assert!(
            !dir.join("src/old_mod").exists(),
            "stale dir must be pruned"
        );
        assert!(
            !dir.join("stale_root.txt").exists(),
            "stale root file must be pruned"
        );

        // Reject invalid path (never silent continue)
        let mut bad_files = BTreeMap::new();
        bad_files.insert("../escape.rs".to_string(), "bad".to_string());
        assert!(sync_sandbox_files(&dir, cargo_toml, &HashMap::new(), &bad_files).is_err());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn strips_static_prefix_lines() {
        let input = "\
/// @static use std::io;
/// @static
/// @staticuse std::fmt;
    /// @static let x = 1;
fn main() {
    println!(\"hi\");
}";
        let expected = "\
use std::io;

use std::fmt;
let x = 1;
fn main() {
    println!(\"hi\");
}";
        assert_eq!(strip_static_prefix(input), expected);
    }

    #[test]
    fn rejects_duplicate_chapter_numbers() {
        let mut b = sample_bundle();
        b.chapters[1].number = "01".to_string();
        let err = validate_bundle(&b).unwrap_err();
        assert!(err.contains("duplicate chapter number"), "got: {err}");
    }

    #[test]
    fn rejects_duplicate_lesson_ids_across_chapters() {
        let mut b = sample_bundle();
        b.chapters[1].lessons[0].id = "s1e01".to_string();
        let err = validate_bundle(&b).unwrap_err();
        assert!(err.contains("duplicate lesson id"), "got: {err}");
    }

    #[test]
    fn rejects_active_file_not_in_project_files() {
        let mut b = sample_bundle();
        b.chapters[0].lessons[0].active_file = "src/missing.rs".to_string();
        let err = validate_bundle(&b).unwrap_err();
        assert!(err.contains("missing from project_files"), "got: {err}");
    }

    #[test]
    fn validates_multi_file_lesson_bundle() {
        let mut b = sample_bundle();
        let lesson = &mut b.chapters[0].lessons[0];
        lesson.active_file = "src/main.rs".to_string();
        lesson.files.insert(
            "src/main.rs".to_string(),
            "mod util; fn main() { util::hi(); }".to_string(),
        );
        lesson
            .files
            .insert("src/util.rs".to_string(), "pub fn hi() {}".to_string());
        lesson.source = lesson.files["src/main.rs"].clone();
        lesson.project_files = vec!["src/main.rs".to_string(), "src/util.rs".to_string()];
        assert!(validate_bundle(&b).is_ok());

        // Missing active_file in files
        b.chapters[0].lessons[0].active_file = "src/other.rs".to_string();
        let err = validate_bundle(&b).unwrap_err();
        assert!(err.contains("missing from files"), "got: {err}");
    }

    #[test]
    fn deserializes_legacy_seasons_and_episodes_aliases() {
        let legacy_json = r#"{
            "slug": "legacy-course",
            "title": "Legacy",
            "seasons": [
                {
                    "number": "01",
                    "title": "Season 1",
                    "episodes": [
                        {
                            "id": "s1e01",
                            "number": "01",
                            "title": "Intro",
                            "active_file": "src/main.rs",
                            "project_files": ["src/main.rs"],
                            "source": "fn main() {}"
                        }
                    ]
                }
            ]
        }"#;
        let bundle: CourseBundle = serde_json::from_str(legacy_json).unwrap();
        assert_eq!(bundle.chapters.len(), 1);
        assert_eq!(bundle.total_lessons(), 1);
        assert!(!bundle.chapters[0].lessons[0].blank_slate);
        assert!(bundle.chapters[0].lessons[0].files.is_empty());
        assert!(validate_bundle(&bundle).is_ok());
    }

    #[test]
    fn rejects_unsafe_extra_files_paths_in_bundle() {
        let mut b = sample_bundle();
        b.runner_config
            .extra_files
            .insert("../escape.rs".to_string(), String::new());
        assert!(validate_bundle(&b).is_err());

        b.runner_config.extra_files.clear();
        b.runner_config
            .extra_files
            .insert("build.rs".to_string(), String::new());
        assert!(validate_bundle(&b).is_err());

        b.runner_config.extra_files.clear();
        b.runner_config
            .extra_files
            .insert(".cargo/config.toml".to_string(), String::new());
        assert!(validate_bundle(&b).is_err());

        b.runner_config.extra_files.clear();
        b.runner_config
            .extra_files
            .insert("Cargo.toml".to_string(), String::new());
        b.runner_config
            .extra_files
            .insert("src/theme.rs".to_string(), String::new());
        assert!(validate_bundle(&b).is_ok());
    }

    #[test]
    fn validate_bundle_json_rejects_malformed_json() {
        assert!(validate_bundle_json("{not json").is_err());
    }

    #[test]
    fn strip_static_prefix_strips_notes_and_skip_in_any_order() {
        let input = concat!(
            "/// @static /*@note[Import]: Brings div in*/use gpui::div;/*@endnote*/\n",
            "fn main() {\n",
            "    /*@note: Color*//*@skip*/rgb(0x0b0e14)/*@endskip*//*@endnote*/;\n",
            "    /*@skip*//*@note[#22d3ee]: Titleless*/px(12.0)/*@endnote*//*@endskip*/;\n",
            "}"
        );
        let expected = concat!(
            "use gpui::div;\n",
            "fn main() {\n",
            "    rgb(0x0b0e14);\n",
            "    px(12.0);\n",
            "}"
        );
        assert_eq!(strip_static_prefix(input), expected);
    }

    #[test]
    fn validates_all_note_header_forms_and_escapes() {
        let valid = concat!(
            "/// @static /*@note: Plain body*/use gpui::div;/*@endnote*/\n",
            "let a = /*@note[Title]: With title*/1/*@endnote*/;\n",
            "let b = /*@note[Title *\\/ | #22d3ee]: Line 1\\nLine 2 with *\\/ and \\\\ slash*/2/*@endnote*/;\n",
            "let c = /*@note[#34d399]: Accent only*/3/*@endnote*/;\n",
            "let d = /*@skip*//*@note[Nested]: Works*/4/*@endnote*//*@endskip*/;\n",
            "let e = /*@note[Outer]: Works*//*@skip*/5/*@endskip*//*@endnote*/;"
        );
        assert!(validate_note_annotations(valid).is_ok());

        let (note, _) = parse_note_open_marker(
            "/*@note[Title *\\/ | #22d3ee]: Line 1\\nLine 2 with *\\/ and \\\\ slash*/",
            0,
        )
        .unwrap();
        assert_eq!(note.title.as_deref(), Some("Title */"));
        assert_eq!(note.accent, Some(0x22d3ee));
        assert_eq!(note.body, "Line 1\nLine 2 with */ and \\ slash");
    }

    #[test]
    fn rejects_invalid_note_annotations() {
        // Missing */ on line
        assert!(validate_note_annotations("/*@note: unclosed\nfn main() {}/*@endnote*/").is_err());
        // Missing /*@endnote*/ on line
        assert!(validate_note_annotations("/*@note: hi*/fn main() {}").is_err());
        // Stray /*@endnote*/
        assert!(validate_note_annotations("fn main() {}/*@endnote*/").is_err());
        // Nested notes
        assert!(
            validate_note_annotations("/*@note: a*//*@note: b*/foo/*@endnote*//*@endnote*/")
                .is_err()
        );
        // Empty note body
        assert!(validate_note_annotations("/*@note: */foo/*@endnote*/").is_err());
        assert!(validate_note_annotations("/*@note[T]:   */foo/*@endnote*/").is_err());
        assert!(validate_note_annotations("/*@note[#22d3ee]: \n */foo/*@endnote*/").is_err());
        // Empty annotated target (direct or via skip)
        assert!(validate_note_annotations("/*@note: hi*//*@endnote*/").is_err());
        assert!(validate_note_annotations("/*@note: hi*/   /*@endnote*/").is_err());
        assert!(validate_note_annotations("/*@note: hi*//*@endskip*//*@endnote*/").is_err());
        assert!(
            validate_note_annotations("/*@note: hi*//*@skip*//*@endskip*//*@endnote*/").is_err()
        );
        // Invalid #hex accent color
        assert!(validate_note_annotations("/*@note[#123]: hi*/foo/*@endnote*/").is_err());
        assert!(validate_note_annotations("/*@note[#1234567]: hi*/foo/*@endnote*/").is_err());
        assert!(validate_note_annotations("/*@note[#zzzzzz]: hi*/foo/*@endnote*/").is_err());
        assert!(validate_note_annotations("/*@note[Title | #bad]: hi*/foo/*@endnote*/").is_err());
        assert!(validate_note_annotations("/*@note[Title | cyan]: hi*/foo/*@endnote*/").is_err());
        assert!(validate_note_annotations("/*@note[ | #22d3ee]: hi*/foo/*@endnote*/").is_err());
        assert!(validate_note_annotations("/*@note[]: hi*/foo/*@endnote*/").is_err());
        assert!(validate_note_annotations("/*@note[Title] hi*/foo/*@endnote*/").is_err());
        assert!(validate_note_annotations("/*@note hi*/foo/*@endnote*/").is_err());
    }

    #[test]
    fn validate_bundle_all_checks_notes_in_single_and_multi_file_lessons() {
        let mut b = sample_bundle();
        b.chapters[0].lessons[0].source = "fn main() { /*@note: unclosed*/ }".to_string();
        let errs = validate_bundle_all(&b);
        assert!(
            errs.iter()
                .any(|e| e.contains("s1e01") && e.contains("Line 1")),
            "got: {errs:?}"
        );

        let mut b2 = sample_bundle();
        let l = &mut b2.chapters[0].lessons[0];
        l.source.clear();
        l.files
            .insert("src/main.rs".to_string(), "mod a; fn main() {}".to_string());
        l.files.insert(
            "src/a.rs".to_string(),
            "pub fn f() { /*@note[#bad]: body*/1/*@endnote*/ }".to_string(),
        );
        let errs2 = validate_bundle_all(&b2);
        assert!(
            errs2
                .iter()
                .any(|e| e.contains("src/a.rs") && e.contains("#hex")),
            "got: {errs2:?}"
        );
    }

    #[test]
    fn check_gpui_lessons_returns_zero_for_non_gpui_course() {
        let cli_bundle = sample_bundle();
        assert_eq!(check_gpui_lessons(&cli_bundle).unwrap(), 0);

        let mut none_bundle = sample_bundle();
        none_bundle.runner_kind = RunnerKind::None;
        assert_eq!(check_gpui_lessons(&none_bundle).unwrap(), 0);
    }

    #[test]
    fn check_gpui_lessons_rejects_invalid_bundle_before_cargo() {
        let mut gpui_bundle = sample_bundle();
        gpui_bundle.runner_kind = RunnerKind::RustGpui;
        gpui_bundle.chapters[0].lessons[0].title.clear();
        let err = check_gpui_lessons(&gpui_bundle).unwrap_err();
        assert!(err.contains("empty lesson title"), "got: {err}");
    }

    #[test]
    fn prepare_lesson_check_files_strips_annotations_and_preserves_multi_file() {
        let mut lesson = sample_lesson("g1e01", "01", "Multi", "");
        lesson.active_file = "src/main.rs".to_string();
        lesson.files.insert(
            "src/main.rs".to_string(),
            concat!(
                "/// @static /*@note[Mod]: UI module*/mod ui;/*@endnote*/\n",
                "fn main() {\n",
                "    /*@skip*/ui::draw();/*@endskip*/\n",
                "}"
            )
            .to_string(),
        );
        lesson.files.insert(
            "src/ui.rs".to_string(),
            "/// @static pub fn draw() {}\n".to_string(),
        );
        lesson.source = lesson.files["src/main.rs"].clone();
        lesson.project_files = vec!["src/main.rs".to_string(), "src/ui.rs".to_string()];

        let prepared = prepare_lesson_check_files(&lesson).unwrap();
        assert_eq!(prepared.len(), 2);
        assert_eq!(
            prepared.get("src/main.rs").map(String::as_str),
            Some("mod ui;\nfn main() {\n    ui::draw();\n}")
        );
        assert_eq!(
            prepared.get("src/ui.rs").map(String::as_str),
            Some("pub fn draw() {}")
        );
    }

    #[test]
    fn prepare_lesson_check_files_routes_legacy_single_non_entry_file() {
        let mut lesson = sample_lesson("g1e02", "02", "Legacy", "");
        lesson.active_file = "src/panel.rs".to_string();
        lesson.project_files = vec!["src/panel.rs".to_string()];
        lesson.source = "pub fn panel() {}".to_string();
        let prepared = prepare_lesson_check_files(&lesson).unwrap();
        assert!(prepared.contains_key("src/lib.rs"));
        assert!(!prepared.contains_key("src/panel.rs"));

        lesson.source = "fn main() {}".to_string();
        let prepared_bin = prepare_lesson_check_files(&lesson).unwrap();
        assert!(prepared_bin.contains_key("src/main.rs"));
    }

    #[test]
    fn default_gpui_cargo_toml_uses_gpui_pre_0_3_14() {
        assert!(DEFAULT_GPUI_CARGO_TOML.contains("gpui-pre"));
        assert!(DEFAULT_GPUI_CARGO_TOML.contains("=0.3.14"));
        assert!(DEFAULT_GPUI_CARGO_TOML.contains("gpui-pre-platform"));
    }

    #[test]
    fn resolve_gpui_validate_target_dir_is_persistent_temp_by_default() {
        let default_dir = std::env::temp_dir().join("codestep-validate-gpui-target");
        if std::env::var_os("CODESTEP_VALIDATE_TARGET_DIR")
            .filter(|v| !v.is_empty())
            .is_none()
        {
            assert_eq!(resolve_gpui_validate_target_dir(), default_dir);
        }
    }

    #[test]
    fn runner_kind_rust_wgpu_serialization_and_live_preview_support() {
        let json = serde_json::to_string(&RunnerKind::RustWgpu).unwrap();
        assert_eq!(json, "\"rust_wgpu\"");
        let parsed: RunnerKind = serde_json::from_str("\"rust_wgpu\"").unwrap();
        assert_eq!(parsed, RunnerKind::RustWgpu);

        assert!(RunnerKind::RustGpui.supports_live_preview());
        assert!(RunnerKind::RustWgpu.supports_live_preview());
        assert!(!RunnerKind::RustCli.supports_live_preview());
        assert!(!RunnerKind::None.supports_live_preview());
    }

    #[test]
    fn default_wgpu_cargo_toml_matches_pinned_dependencies() {
        assert!(DEFAULT_WGPU_CARGO_TOML.contains("wgpu = \"=30.0.2\""));
        assert!(DEFAULT_WGPU_CARGO_TOML.contains("winit = \"0.30\""));
        assert!(
            DEFAULT_WGPU_CARGO_TOML
                .contains("bytemuck = { version = \"=1.25.2\", features = [\"derive\"] }")
        );
        assert!(DEFAULT_WGPU_CARGO_TOML.contains("pollster = \"=0.4.0\""));
    }

    #[test]
    fn check_wgpu_lessons_returns_zero_for_non_wgpu_course() {
        let cli_bundle = sample_bundle();
        assert_eq!(check_wgpu_lessons(&cli_bundle).unwrap(), 0);

        let mut gpui_bundle = sample_bundle();
        gpui_bundle.runner_kind = RunnerKind::RustGpui;
        assert_eq!(check_wgpu_lessons(&gpui_bundle).unwrap(), 0);
    }

    #[test]
    fn check_wgpu_lessons_rejects_invalid_bundle_and_empty_wgsl_files() {
        let mut wgpu_bundle = sample_bundle();
        wgpu_bundle.runner_kind = RunnerKind::RustWgpu;
        wgpu_bundle.chapters[0].lessons[0].title.clear();
        let err = check_wgpu_lessons(&wgpu_bundle).unwrap_err();
        assert!(err.contains("empty lesson title"), "got: {err}");

        let mut empty_wgsl_bundle = sample_bundle();
        empty_wgsl_bundle.runner_kind = RunnerKind::RustWgpu;
        empty_wgsl_bundle.runner_config.cargo_toml = Some(
            "[package]\nname = \"wgpu-wgsl-test\"\nversion = \"0.1.0\"\nedition = \"2024\"\n"
                .to_string(),
        );
        let lesson = &mut empty_wgsl_bundle.chapters[0].lessons[0];
        lesson.active_file = "src/main.rs".to_string();
        lesson.files.insert(
            "src/main.rs".to_string(),
            "const SHADER: &str = include_str!(\"shader.wgsl\");\nfn main() { let _ = SHADER; }"
                .to_string(),
        );
        lesson.files.insert(
            "src/shader.wgsl".to_string(),
            "/// @static   \n".to_string(),
        );
        lesson.source = lesson.files["src/main.rs"].clone();
        lesson.project_files = vec!["src/main.rs".to_string(), "src/shader.wgsl".to_string()];

        let err = check_wgpu_lessons(&empty_wgsl_bundle).unwrap_err();
        assert!(
            err.contains("src/shader.wgsl") && err.contains("cannot be empty"),
            "got: {err}"
        );
    }

    #[test]
    fn check_wgpu_lessons_handles_wgsl_files_and_compiles_with_cargo() {
        let mut bundle = CourseBundle {
            slug: "wgpu-wgsl-ok".to_string(),
            title: "WGPU Shader Test".to_string(),
            runner_kind: RunnerKind::RustWgpu,
            runner_config: RunnerConfig {
                cargo_toml: Some(
                    "[package]\nname = \"wgpu-wgsl-ok\"\nversion = \"0.1.0\"\nedition = \"2024\"\n"
                        .to_string(),
                ),
                ..Default::default()
            },
            chapters: vec![ChapterData {
                number: "01".to_string(),
                title: "Shaders".to_string(),
                lessons: vec![LessonData {
                    id: "w1e01".to_string(),
                    number: "01".to_string(),
                    title: "Include WGSL".to_string(),
                    subtitle: "Compile Rust with WGSL shader".to_string(),
                    active_file: "src/main.rs".to_string(),
                    project_files: vec!["src/main.rs".to_string(), "src/shader.wgsl".to_string()],
                    lore: String::new(),
                    source: concat!(
                        "const SHADER: &str = include_str!(\"shader.wgsl\");\n",
                        "fn main() { let _ = SHADER.len(); }"
                    )
                    .to_string(),
                    files: BTreeMap::from([
                        (
                            "src/main.rs".to_string(),
                            concat!(
                                "const SHADER: &str = include_str!(\"shader.wgsl\");\n",
                                "fn main() { let _ = SHADER.len(); }"
                            )
                            .to_string(),
                        ),
                        (
                            "src/shader.wgsl".to_string(),
                            concat!(
                                "/// @static /*@note[Vertex]: Clip triangle*/@vertex/*@endnote*/\n",
                                "fn vs_main() -> @builtin(position) vec4<f32> {\n",
                                "    return vec4<f32>(0.0, 0.0, 0.0, 1.0);\n",
                                "}"
                            )
                            .to_string(),
                        ),
                    ]),
                    blank_slate: true,
                }],
            }],
        };

        let checked = check_wgpu_lessons(&bundle).unwrap();
        assert_eq!(checked, 1);

        // Also ensure prepare_lesson_check_files strips annotations in .wgsl files cleanly.
        let prepared = prepare_lesson_check_files(&bundle.chapters[0].lessons[0]).unwrap();
        assert_eq!(
            prepared.get("src/shader.wgsl").map(String::as_str),
            Some(
                "@vertex\nfn vs_main() -> @builtin(position) vec4<f32> {\n    return vec4<f32>(0.0, 0.0, 0.0, 1.0);\n}"
            )
        );
        bundle.chapters[0].lessons[0]
            .files
            .get_mut("src/shader.wgsl")
            .unwrap()
            .clear();
        assert!(check_wgpu_lessons(&bundle).is_err());
    }
}
