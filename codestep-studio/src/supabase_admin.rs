use codestep::courses::DEFAULT_SUPABASE_URL;
use codestep::curriculum::{
    CourseBundle, EpisodeData, RunnerConfig, RunnerKind, SeasonData, parse_hex_color,
};
use codestep::glossary::{TokenDoc, palette};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_LOCAL_ID: AtomicU64 = AtomicU64::new(1);

fn next_local_id() -> u64 {
    NEXT_LOCAL_ID.fetch_add(1, Ordering::Relaxed)
}

#[derive(Clone, Debug, Eq, Serialize, Deserialize)]
pub struct AdminCourse {
    #[serde(skip, default = "next_local_id")]
    pub local_id: u64,
    #[serde(skip)]
    pub local_file_slug: Option<String>,
    #[serde(default)]
    pub remote_id: Option<String>,
    pub published: bool,
    pub bundle: CourseBundle,
}

impl PartialEq for AdminCourse {
    fn eq(&self, other: &Self) -> bool {
        self.remote_id == other.remote_id
            && self.published == other.published
            && self.bundle == other.bundle
    }
}

impl AdminCourse {
    pub fn from_bundle(bundle: CourseBundle, published: bool) -> Self {
        Self {
            local_id: next_local_id(),
            local_file_slug: None,
            remote_id: None,
            published,
            bundle,
        }
    }

    pub fn accent_hex(&self) -> String {
        format!("#{:06x}", self.bundle.accent_color & 0x00ff_ffff)
    }

    pub fn new_draft(slug: String) -> Self {
        let cargo_toml = format!(
            "[package]\nname = \"{slug}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n"
        );
        let mut extra_files = HashMap::new();
        extra_files.insert("Cargo.toml".to_string(), cargo_toml.clone());
        Self {
            local_id: next_local_id(),
            local_file_slug: None,
            remote_id: None,
            published: false,
            bundle: CourseBundle {
                slug: slug.clone(),
                title: "New Course".to_string(),
                tagline: "Short tagline for the course catalog".to_string(),
                description: "Describe what learners will build in this course.".to_string(),
                language: "Rust".to_string(),
                difficulty: "Beginner".to_string(),
                accent_color: palette::ACCENT_CYAN,
                version: 1,
                runner_kind: RunnerKind::RustCli,
                runner_config: RunnerConfig {
                    project_name: Some(slug.clone()),
                    bin_name: Some(slug),
                    cargo_toml: Some(cargo_toml),
                    extra_files,
                },
                glossary: HashMap::new(),
                seasons: vec![SeasonData {
                    number: "01".to_string(),
                    title: "Getting Started".to_string(),
                    episodes: vec![EpisodeData {
                        id: "s1e01".to_string(),
                        number: "01".to_string(),
                        title: "Hello World".to_string(),
                        subtitle: "Your first runnable episode".to_string(),
                        active_file: "src/main.rs".to_string(),
                        project_files: vec!["Cargo.toml".to_string(), "src/main.rs".to_string()],
                        lore: "[Intro]\n\nType this program and press Ctrl+Enter to run it."
                            .to_string(),
                        source: "fn main() {\n    println!(\"Hello, CodeStep!\");\n}".to_string(),
                    }],
                }],
            },
        }
    }
}

pub fn parse_dotenv(raw: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = trimmed.split_once('=') {
            let key = k.trim().to_string();
            let mut val = v.trim().to_string();
            if (val.starts_with('"') && val.ends_with('"') && val.len() >= 2)
                || (val.starts_with('\'') && val.ends_with('\'') && val.len() >= 2)
            {
                val = val[1..val.len() - 1].to_string();
            }
            if !key.is_empty() {
                map.insert(key, val);
            }
        }
    }
    map
}

fn load_env_local() -> HashMap<String, String> {
    let candidates = [
        PathBuf::from(".env.local"),
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .map(|p| p.join(".env.local"))
            .unwrap_or_else(|| PathBuf::from(".env.local")),
    ];
    for path in candidates {
        if let Ok(raw) = std::fs::read_to_string(&path) {
            return parse_dotenv(&raw);
        }
    }
    HashMap::new()
}

pub fn admin_config() -> Result<(String, String), String> {
    let file_env = load_env_local();
    let url = std::env::var("CODESTEP_SUPABASE_URL")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            file_env
                .get("CODESTEP_SUPABASE_URL")
                .filter(|s| !s.trim().is_empty())
                .cloned()
        })
        .unwrap_or_else(|| DEFAULT_SUPABASE_URL.to_string());

    let service_key = std::env::var("CODESTEP_SUPABASE_SERVICE_KEY")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            file_env
                .get("CODESTEP_SUPABASE_SERVICE_KEY")
                .filter(|s| !s.trim().is_empty())
                .cloned()
        })
        .ok_or_else(|| {
            "Missing CODESTEP_SUPABASE_SERVICE_KEY in environment or .env.local".to_string()
        })?;

    Ok((url.trim_end_matches('/').to_string(), service_key))
}

fn percent_encode_query_value(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            use std::fmt::Write;
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

fn http_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(20))
        .build()
}

#[derive(Deserialize)]
struct RemoteEpisodeRow {
    #[serde(default)]
    sort_order: i32,
    slug: String,
    number: String,
    title: String,
    #[serde(default)]
    subtitle: String,
    #[serde(default = "default_active_file")]
    active_file: String,
    #[serde(default)]
    project_files: Vec<String>,
    #[serde(default)]
    lore: String,
    #[serde(default)]
    source: String,
}

#[derive(Deserialize)]
struct RemoteSeasonRow {
    #[serde(default)]
    sort_order: i32,
    number: String,
    title: String,
    #[serde(default)]
    episodes: Vec<RemoteEpisodeRow>,
}

#[derive(Deserialize)]
struct RemoteAdminCourseRow {
    id: String,
    slug: String,
    title: String,
    #[serde(default)]
    tagline: String,
    #[serde(default)]
    description: String,
    #[serde(default = "default_lang")]
    language: String,
    #[serde(default = "default_diff")]
    difficulty: String,
    #[serde(default = "default_accent_str")]
    accent_color: String,
    #[serde(default = "default_version")]
    version: u32,
    #[serde(default)]
    runner_kind: RunnerKind,
    #[serde(default)]
    runner_config: RunnerConfig,
    #[serde(default)]
    glossary: HashMap<String, TokenDoc>,
    #[serde(default = "default_published")]
    published: bool,
    #[serde(default)]
    seasons: Vec<RemoteSeasonRow>,
}

#[derive(Deserialize)]
struct IdRow {
    id: String,
}

fn default_lang() -> String {
    "Rust".to_string()
}
fn default_diff() -> String {
    "Intermediate".to_string()
}
fn default_accent_str() -> String {
    "#22d3ee".to_string()
}
fn default_version() -> u32 {
    1
}
fn default_active_file() -> String {
    "src/main.rs".to_string()
}
fn default_published() -> bool {
    true
}

pub fn fetch_all_courses() -> Result<Vec<AdminCourse>, String> {
    let (base_url, key) = admin_config()?;
    let endpoint = format!(
        "{base_url}/rest/v1/courses?order=title.asc&select=id,slug,title,tagline,description,language,difficulty,accent_color,version,runner_kind,runner_config,glossary,published,seasons(sort_order,number,title,episodes(sort_order,slug,number,title,subtitle,active_file,project_files,lore,source))"
    );

    let resp = http_agent()
        .get(&endpoint)
        .set("apikey", &key)
        .set("Authorization", &format!("Bearer {key}"))
        .set("Accept", "application/json")
        .call()
        .map_err(|e| format!("Supabase fetch failed: {e}"))?;

    let rows: Vec<RemoteAdminCourseRow> = resp
        .into_json()
        .map_err(|e| format!("Invalid Supabase response: {e}"))?;

    Ok(rows
        .into_iter()
        .map(|mut row| {
            row.seasons.sort_by_key(|s| s.sort_order);
            let seasons = row
                .seasons
                .into_iter()
                .map(|mut s| {
                    s.episodes.sort_by_key(|e| e.sort_order);
                    SeasonData {
                        number: s.number,
                        title: s.title,
                        episodes: s
                            .episodes
                            .into_iter()
                            .map(|e| EpisodeData {
                                id: e.slug,
                                number: e.number,
                                title: e.title,
                                subtitle: e.subtitle,
                                active_file: e.active_file,
                                project_files: e.project_files,
                                lore: e.lore,
                                source: e.source,
                            })
                            .collect(),
                    }
                })
                .collect();

            AdminCourse {
                local_id: next_local_id(),
                local_file_slug: None,
                remote_id: Some(row.id),
                published: row.published,
                bundle: CourseBundle {
                    slug: row.slug,
                    title: row.title,
                    tagline: row.tagline,
                    description: row.description,
                    language: row.language,
                    difficulty: row.difficulty,
                    accent_color: parse_hex_color(&row.accent_color, palette::ACCENT_CYAN),
                    version: row.version,
                    runner_kind: row.runner_kind,
                    runner_config: row.runner_config,
                    glossary: row.glossary,
                    seasons,
                },
            }
        })
        .collect())
}

pub fn save_course(course: &AdminCourse) -> Result<String, String> {
    if course.bundle.slug.trim().is_empty() {
        return Err("Course slug cannot be empty.".to_string());
    }
    for (s_idx, season) in course.bundle.seasons.iter().enumerate() {
        let mut seen_ep_slugs = std::collections::HashSet::new();
        for ep in &season.episodes {
            if ep.id.trim().is_empty() {
                return Err(format!(
                    "Season {} has an episode with an empty slug.",
                    s_idx + 1
                ));
            }
            if !seen_ep_slugs.insert(ep.id.as_str()) {
                return Err(format!(
                    "Duplicate episode slug '{}' in season '{}'.",
                    ep.id, season.title
                ));
            }
        }
    }

    let (base_url, key) = admin_config()?;
    let agent = http_agent();
    let bearer = format!("Bearer {key}");

    let runner_kind = match course.bundle.runner_kind {
        RunnerKind::RustGpui => "rust_gpui",
        RunnerKind::RustCli => "rust_cli",
        RunnerKind::None => "none",
    };

    let course_payload = serde_json::json!({
        "slug": course.bundle.slug,
        "title": course.bundle.title,
        "tagline": course.bundle.tagline,
        "description": course.bundle.description,
        "language": course.bundle.language,
        "difficulty": course.bundle.difficulty,
        "accent_color": course.accent_hex(),
        "version": course.bundle.version,
        "runner_kind": runner_kind,
        "runner_config": course.bundle.runner_config,
        "glossary": course.bundle.glossary,
        "published": course.published,
    });

    let course_resp = if let Some(remote_id) = &course.remote_id {
        let enc_id = percent_encode_query_value(remote_id);
        agent
            .patch(&format!("{base_url}/rest/v1/courses?id=eq.{enc_id}"))
            .set("apikey", &key)
            .set("Authorization", &bearer)
            .set("Prefer", "return=representation")
            .send_json(course_payload)
            .map_err(|e| format!("Failed to update course: {e}"))?
    } else {
        agent
            .post(&format!("{base_url}/rest/v1/courses?on_conflict=slug"))
            .set("apikey", &key)
            .set("Authorization", &bearer)
            .set("Prefer", "resolution=merge-duplicates,return=representation")
            .send_json(course_payload)
            .map_err(|e| format!("Failed to upsert course: {e}"))?
    };

    let mut course_rows: Vec<IdRow> = course_resp
        .into_json()
        .map_err(|e| format!("Failed to parse saved course id: {e}"))?;
    let course_id = course_rows
        .pop()
        .ok_or_else(|| "Supabase returned no course row".to_string())?
        .id;

    #[derive(Deserialize)]
    struct ExistingSeasonRow {
        id: String,
        sort_order: i32,
    }

    // Fetch existing season IDs & sort_orders BEFORE inserting new ones, so if any insert fails
    // we can roll back the newly inserted rows and leave original data intact.
    let enc_course_id = percent_encode_query_value(&course_id);
    let old_seasons_resp = agent
        .get(&format!(
            "{base_url}/rest/v1/seasons?course_id=eq.{enc_course_id}&select=id,sort_order"
        ))
        .set("apikey", &key)
        .set("Authorization", &bearer)
        .set("Accept", "application/json")
        .call()
        .map_err(|e| format!("Failed to list existing seasons: {e}"))?;
    let existing_seasons: Vec<ExistingSeasonRow> = old_seasons_resp
        .into_json()
        .map_err(|e| format!("Failed to parse existing season ids: {e}"))?;
    let temp_sort_base = existing_seasons
        .iter()
        .map(|r| r.sort_order)
        .min()
        .unwrap_or(0)
        .min(0);
    let old_season_ids: Vec<String> = existing_seasons.into_iter().map(|r| r.id).collect();

    // Insert new seasons with temporary `sort_order` values strictly below any existing
    // `sort_order` (including negative rows left by an earlier interrupted save).
    let mut new_season_ids: Vec<String> = Vec::with_capacity(course.bundle.seasons.len());
    let insert_res: Result<(), String> = (|| {
        for (s_idx, season) in course.bundle.seasons.iter().enumerate() {
            let temp_sort_order = temp_sort_base - ((s_idx + 1) as i32);
            let season_payload = serde_json::json!({
                "course_id": course_id,
                "sort_order": temp_sort_order,
                "number": season.number,
                "title": season.title,
            });
            let s_resp = agent
                .post(&format!("{base_url}/rest/v1/seasons"))
                .set("apikey", &key)
                .set("Authorization", &bearer)
                .set("Prefer", "return=representation")
                .send_json(season_payload)
                .map_err(|e| format!("Failed to insert season '{}': {e}", season.title))?;

            let mut s_rows: Vec<IdRow> = s_resp
                .into_json()
                .map_err(|e| format!("Failed to parse season id: {e}"))?;
            let season_id = s_rows
                .pop()
                .ok_or_else(|| "Supabase returned no season row".to_string())?
                .id;
            new_season_ids.push(season_id.clone());

            if !season.episodes.is_empty() {
                let ep_payloads: Vec<serde_json::Value> = season
                    .episodes
                    .iter()
                    .enumerate()
                    .map(|(e_idx, ep)| {
                        serde_json::json!({
                            "season_id": season_id,
                            "sort_order": (e_idx + 1) as i32,
                            "slug": ep.id,
                            "number": ep.number,
                            "title": ep.title,
                            "subtitle": ep.subtitle,
                            "active_file": ep.active_file,
                            "project_files": ep.project_files,
                            "lore": ep.lore,
                            "source": ep.source,
                        })
                    })
                    .collect();

                agent
                    .post(&format!("{base_url}/rest/v1/episodes"))
                    .set("apikey", &key)
                    .set("Authorization", &bearer)
                    .send_json(serde_json::Value::Array(ep_payloads))
                    .map_err(|e| format!("Failed to insert episodes for '{}': {e}", season.title))?;
            }
        }
        Ok(())
    })();

    if let Err(err) = insert_res {
        if !new_season_ids.is_empty() {
            let in_list = new_season_ids
                .iter()
                .map(|id| percent_encode_query_value(id))
                .collect::<Vec<_>>()
                .join(",");
            let _ = agent
                .delete(&format!("{base_url}/rest/v1/seasons?id=in.({in_list})"))
                .set("apikey", &key)
                .set("Authorization", &bearer)
                .call();
        }
        return Err(err);
    }

    if !old_season_ids.is_empty() {
        let in_list = old_season_ids
            .iter()
            .map(|id| percent_encode_query_value(id))
            .collect::<Vec<_>>()
            .join(",");
        if let Err(e) = agent
            .delete(&format!("{base_url}/rest/v1/seasons?id=in.({in_list})"))
            .set("apikey", &key)
            .set("Authorization", &bearer)
            .call()
        {
            if !new_season_ids.is_empty() {
                let rollback_list = new_season_ids
                    .iter()
                    .map(|id| percent_encode_query_value(id))
                    .collect::<Vec<_>>()
                    .join(",");
                let _ = agent
                    .delete(&format!(
                        "{base_url}/rest/v1/seasons?id=in.({rollback_list})"
                    ))
                    .set("apikey", &key)
                    .set("Authorization", &bearer)
                    .call();
            }
            return Err(format!("Failed to remove superseded seasons: {e}"));
        }
    }

    // Now that old positive `sort_order` rows are gone, promote each new season to `1..=N`.
    for (s_idx, season_id) in new_season_ids.iter().enumerate() {
        let enc_sid = percent_encode_query_value(season_id);
        agent
            .patch(&format!("{base_url}/rest/v1/seasons?id=eq.{enc_sid}"))
            .set("apikey", &key)
            .set("Authorization", &bearer)
            .send_json(serde_json::json!({ "sort_order": (s_idx + 1) as i32 }))
            .map_err(|e| format!("Failed to finalize season order: {e}"))?;
    }

    Ok(course_id)
}

pub fn delete_course(remote_id: Option<&str>, slug: &str) -> Result<(), String> {
    let (base_url, key) = admin_config()?;
    let url = if let Some(id) = remote_id {
        let enc_id = percent_encode_query_value(id);
        format!("{base_url}/rest/v1/courses?id=eq.{enc_id}")
    } else {
        let enc_slug = percent_encode_query_value(slug);
        format!("{base_url}/rest/v1/courses?slug=eq.{enc_slug}")
    };
    http_agent()
        .delete(&url)
        .set("apikey", &key)
        .set("Authorization", &format!("Bearer {key}"))
        .call()
        .map_err(|e| format!("Failed to delete course '{slug}': {e}"))?;
    Ok(())
}

pub fn export_course_json(course: &AdminCourse) -> Result<PathBuf, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap_or_else(|| Path::new("."));
    let dir = root.join("exports");
    std::fs::create_dir_all(&dir).map_err(|e| format!("Failed to create exports/: {e}"))?;
    let safe_slug: String = course
        .bundle
        .slug
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let path = dir.join(format!("{safe_slug}.json"));
    let json = serde_json::to_string_pretty(course)
        .map_err(|e| format!("Failed to serialize course: {e}"))?;
    std::fs::write(&path, json).map_err(|e| format!("Failed to write export: {e}"))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_dotenv_with_comments_and_quotes() {
        let raw = r#"
# Comment
CODESTEP_SUPABASE_URL="https://example.supabase.co"
CODESTEP_SUPABASE_SERVICE_KEY='secret-key-123'
"#;
        let map = parse_dotenv(raw);
        assert_eq!(
            map.get("CODESTEP_SUPABASE_URL").map(String::as_str),
            Some("https://example.supabase.co")
        );
        assert_eq!(
            map.get("CODESTEP_SUPABASE_SERVICE_KEY").map(String::as_str),
            Some("secret-key-123")
        );
    }

    #[test]
    fn draft_course_round_trips_json() {
        let draft = AdminCourse::new_draft("my-course".to_string());
        let json = serde_json::to_string(&draft).unwrap();
        let back: AdminCourse = serde_json::from_str(&json).unwrap();
        assert_eq!(draft, back);
    }
}
