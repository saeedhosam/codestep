pub use crate::glossary::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const DEFAULT_GPUI_COURSE_SLUG: &str = "gpui-helio-os";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunnerKind {
    #[default]
    RustGpui,
    RustCli,
    None,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunnerConfig {
    #[serde(default)]
    pub project_name: Option<String>,
    #[serde(default)]
    pub bin_name: Option<String>,
    #[serde(default)]
    pub cargo_toml: Option<String>,
    #[serde(default)]
    pub extra_files: HashMap<String, String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LessonData {
    pub id: String,
    pub number: String,
    pub title: String,
    pub subtitle: String,
    pub active_file: String,
    pub project_files: Vec<String>,
    pub lore: String,
    pub source: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChapterData {
    pub number: String,
    pub title: String,
    #[serde(alias = "episodes")]
    pub lessons: Vec<LessonData>,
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
    #[serde(default)]
    pub glossary: HashMap<String, TokenDoc>,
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
}

pub const DEFAULT_GPUI_CARGO_TOML: &str = r#"[package]
name = "helio-os"
version = "0.1.0"
edition = "2024"

[dependencies]
gpui = { package = "gpui-pre", version = "=0.3.14" }
gpui_platform = { package = "gpui-pre-platform", version = "=0.3.14", default-features = false, features = ["font-kit", "wayland", "x11"] }
"#;

pub fn parse_hex_color(raw: &str, fallback: u32) -> u32 {
    let trimmed = raw.trim().trim_start_matches('#').trim_start_matches("0x");
    u32::from_str_radix(trimmed, 16).unwrap_or(fallback)
}
