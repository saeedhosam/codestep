pub use crate::syntax::*;
pub use course_validate::{
    ChapterData, LessonData, RunnerConfig, RunnerKind, previous_lesson_files, strip_static_prefix,
    validate_extra_file_path, validate_lesson_file_path, validate_lesson_file_set,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const DEFAULT_GPUI_COURSE_SLUG: &str = "gpui-fundamentals";
pub const DEFAULT_WGPU_COURSE_SLUG: &str = "wgpu-graphics";

// Stable fingerprint of the retired bundled course slug. Recognize legacy
// saves and catalog entries without exposing the retired course name.
pub(crate) fn is_retired_gpui_slug(slug: &str) -> bool {
    slug.len() == 13 && stable_text_fingerprint(slug.as_bytes()) == 0x3c9d136a9464e5ed
}

pub(crate) fn stable_text_fingerprint(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |id, byte| {
        (id ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CourseBundle {
    pub slug: String,
    pub title: String,
    pub tagline: String,
    pub description: String,
    pub language: String,
    pub difficulty: String,
    pub accent_color: u32,
    pub version: u32,
    #[serde(default)]
    pub runner_kind: RunnerKind,
    #[serde(default)]
    pub runner_config: RunnerConfig,
    #[serde(alias = "seasons")]
    pub chapters: Vec<ChapterData>,
}

impl CourseBundle {
    pub fn total_lessons(&self) -> usize {
        self.chapters.iter().map(|c| c.lessons.len()).sum()
    }

    pub fn project_root_name(&self) -> &str {
        self.runner_config
            .project_name
            .as_deref()
            .unwrap_or(&self.slug)
    }

    /// Resolves the immediately preceding lesson's files for uniform inheritance across chapter
    /// boundaries, returning an empty map for the first lesson in the course or any lesson with
    /// `blank_slate == true`.
    pub fn previous_lesson_files(&self, ch_idx: usize, l_idx: usize) -> BTreeMap<String, String> {
        previous_lesson_files(&self.chapters, ch_idx, l_idx)
    }
}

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

pub fn parse_hex_color(raw: &str, fallback: u32) -> u32 {
    let trimmed = raw.trim().trim_start_matches('#').trim_start_matches("0x");
    u32::from_str_radix(trimmed, 16).unwrap_or(fallback)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_bundle() -> CourseBundle {
        let mut l1 = LessonData {
            id: "c1l1".to_string(),
            number: "01".to_string(),
            title: "Boot".to_string(),
            subtitle: String::new(),
            active_file: "src/main.rs".to_string(),
            project_files: vec!["src/main.rs".to_string()],
            lore: String::new(),
            source: "fn main() {}".to_string(),
            files: BTreeMap::new(),
            blank_slate: false,
        };
        l1.files.insert(
            "src/main.rs".to_string(),
            "mod ui; fn main() {}".to_string(),
        );
        l1.files
            .insert("src/ui.rs".to_string(), "pub fn draw() {}".to_string());

        let l2 = LessonData {
            id: "c2l1".to_string(),
            number: "01".to_string(),
            title: "Next Chapter".to_string(),
            subtitle: String::new(),
            active_file: "src/main.rs".to_string(),
            project_files: vec!["src/main.rs".to_string()],
            lore: String::new(),
            source: "fn main() { println!(\"ch2\"); }".to_string(),
            files: BTreeMap::new(),
            blank_slate: false,
        };

        let l3 = LessonData {
            id: "c2l2".to_string(),
            number: "02".to_string(),
            title: "Fresh Start".to_string(),
            subtitle: String::new(),
            active_file: "src/main.rs".to_string(),
            project_files: vec!["src/main.rs".to_string()],
            lore: String::new(),
            source: "fn main() {}".to_string(),
            files: BTreeMap::new(),
            blank_slate: true,
        };

        CourseBundle {
            slug: "demo".to_string(),
            title: "Demo".to_string(),
            tagline: String::new(),
            description: String::new(),
            language: "Rust".to_string(),
            difficulty: "Beginner".to_string(),
            accent_color: 0x22d3ee,
            version: 1,
            runner_kind: RunnerKind::RustCli,
            runner_config: RunnerConfig::default(),
            chapters: vec![
                ChapterData {
                    number: "01".to_string(),
                    title: "Ch 1".to_string(),
                    lessons: vec![l1],
                },
                ChapterData {
                    number: "02".to_string(),
                    title: "Ch 2".to_string(),
                    lessons: vec![l2, l3],
                },
            ],
        }
    }

    #[test]
    fn course_bundle_previous_lesson_files_crosses_chapters_and_honors_blank_slate() {
        let bundle = test_bundle();
        assert!(bundle.previous_lesson_files(0, 0).is_empty());

        let prev_ch2 = bundle.previous_lesson_files(1, 0);
        assert_eq!(prev_ch2.len(), 2);
        assert!(prev_ch2.contains_key("src/ui.rs"));

        assert!(bundle.previous_lesson_files(1, 1).is_empty());
    }

    #[test]
    fn legacy_single_file_lesson_omits_new_fields_on_serialize() {
        let legacy = LessonData {
            id: "s1e01".to_string(),
            number: "01".to_string(),
            title: "Intro".to_string(),
            subtitle: String::new(),
            active_file: "src/main.rs".to_string(),
            project_files: vec!["src/main.rs".to_string()],
            lore: String::new(),
            source: "fn main() {}".to_string(),
            files: BTreeMap::new(),
            blank_slate: false,
        };
        let json = serde_json::to_string(&legacy).unwrap();
        assert!(!json.contains("\"files\""));
        assert!(!json.contains("\"blank_slate\""));
        let decoded: LessonData = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, legacy);
    }

    #[test]
    fn legacy_course_bundle_with_glossary_still_deserializes() {
        let json = r#"{
            "slug": "demo",
            "title": "Demo",
            "tagline": "",
            "description": "",
            "language": "Rust",
            "difficulty": "Beginner",
            "accent_color": 2282478,
            "version": 1,
            "glossary": { "div": { "badge": "ELEMENT", "title": "div()", "summary": "box", "accent": 2282478 } },
            "chapters": []
        }"#;
        let bundle: CourseBundle = serde_json::from_str(json).unwrap();
        assert_eq!(bundle.slug, "demo");
    }
}
