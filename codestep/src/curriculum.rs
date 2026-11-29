pub use crate::glossary::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub struct EpisodeSpec {
    pub id: &'static str,
    pub number: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub active_file: &'static str,
    pub project_files: &'static [&'static str],
    pub lore: &'static str,
    pub source: &'static str,
}

pub struct SeasonSpec {
    pub number: &'static str,
    pub title: &'static str,
    pub episodes: &'static [EpisodeSpec],
}

#[path = "seasons/s1.rs"]
mod s1;
#[path = "seasons/s2.rs"]
mod s2;
#[path = "seasons/s3.rs"]
mod s3;
#[path = "seasons/s4.rs"]
mod s4;
#[path = "seasons/s5.rs"]
mod s5;
#[path = "seasons/s6.rs"]
mod s6;
#[path = "seasons/s7.rs"]
mod s7;

pub const SEASONS: &[SeasonSpec] = &[
    s1::SEASON,
    s2::SEASON,
    s3::SEASON,
    s4::SEASON,
    s5::SEASON,
    s6::SEASON,
    s7::SEASON,
];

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
pub struct EpisodeData {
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
pub struct SeasonData {
    pub number: String,
    pub title: String,
    pub episodes: Vec<EpisodeData>,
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
    pub seasons: Vec<SeasonData>,
}

impl CourseBundle {
    pub fn total_episodes(&self) -> usize {
        self.seasons.iter().map(|s| s.episodes.len()).sum()
    }

    pub fn project_root_name(&self) -> &str {
        self.runner_config
            .project_name
            .as_deref()
            .unwrap_or(&self.slug)
    }

    /// Converts the built-in 7-season GPUI curriculum into an owned [`CourseBundle`]
    /// (used by the Supabase seed exporter and unit tests).
    #[allow(dead_code)]
    pub fn builtin_gpui() -> Self {
        let mut extra_files = HashMap::new();
        extra_files.insert(
            "Cargo.toml".to_string(),
            DEFAULT_GPUI_CARGO_TOML.to_string(),
        );
        extra_files.insert(
            "src/theme.rs".to_string(),
            r#"use gpui::Global;

pub struct AlertTheme {
    pub badge_bg: u32,
    pub accent: u32,
}

impl Global for AlertTheme {}
"#
            .to_string(),
        );

        let seasons = SEASONS
            .iter()
            .map(|s| SeasonData {
                number: s.number.to_string(),
                title: s.title.to_string(),
                episodes: s
                    .episodes
                    .iter()
                    .map(|ep| EpisodeData {
                        id: ep.id.to_string(),
                        number: ep.number.to_string(),
                        title: ep.title.to_string(),
                        subtitle: ep.subtitle.to_string(),
                        active_file: ep.active_file.to_string(),
                        project_files: ep.project_files.iter().map(|f| (*f).to_string()).collect(),
                        lore: ep.lore.to_string(),
                        source: ep.source.to_string(),
                    })
                    .collect(),
            })
            .collect();

        Self {
            slug: DEFAULT_GPUI_COURSE_SLUG.to_string(),
            title: "GPUI & HELIO-OS".to_string(),
            tagline: "Build a GPU-accelerated desktop UI in Rust with Zed's GPUI".to_string(),
            description: "7 seasons of hands-on GPUI mastery: windows, entities, Taffy flexbox, floating overlays, virtual lists, custom elements, springs, and headless testing.".to_string(),
            language: "Rust".to_string(),
            difficulty: "Intermediate".to_string(),
            accent_color: palette::ACCENT_CYAN,
            version: 1,
            runner_kind: RunnerKind::RustGpui,
            runner_config: RunnerConfig {
                project_name: Some("helio-os".to_string()),
                bin_name: Some("helio-os".to_string()),
                cargo_toml: Some(DEFAULT_GPUI_CARGO_TOML.to_string()),
                extra_files,
            },
            glossary: HashMap::new(),
            seasons,
        }
    }
}

pub const DEFAULT_GPUI_CARGO_TOML: &str = r#"[package]
name = "helio-os"
version = "0.1.0"
edition = "2024"

[dependencies]
gpui = { git = "https://github.com/zed-industries/zed", rev = "ed8dc1b6ca115f3ce70117ebb448dfb61ea030bf" }
gpui_platform = { git = "https://github.com/zed-industries/zed", rev = "ed8dc1b6ca115f3ce70117ebb448dfb61ea030bf", features = ["font-kit", "wayland", "x11"] }
"#;

pub fn parse_hex_color(raw: &str, fallback: u32) -> u32 {
    let trimmed = raw.trim().trim_start_matches('#').trim_start_matches("0x");
    u32::from_str_radix(trimmed, 16).unwrap_or(fallback)
}
