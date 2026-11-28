pub use crate::glossary::*;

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
