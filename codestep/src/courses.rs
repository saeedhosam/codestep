use crate::curriculum::{
    ChapterData, CourseBundle, LessonData, RunnerConfig, RunnerKind, parse_hex_color,
};
use crate::storage::courses_dir;
use crate::syntax::palette;
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Duration;

pub const DEFAULT_SUPABASE_URL: &str = "https://mlxjtygwqnbzueyswkwt.supabase.co";
pub const DEFAULT_SUPABASE_ANON_KEY: &str = "sb_publishable_DBtVqaI4S86bZTeXUrnPDw_109Hk1iJ";

const BUNDLED_RUST_BOOK_JSON: &str = include_str!("../../courses/rust-the-book.json");

#[derive(Deserialize)]
struct BundledCourseFile {
    bundle: CourseBundle,
}

/// Returns the courses bundled directly inside the `codestep` binary so learners
/// can start immediately on first launch with zero network access.
pub fn bundled_courses() -> Vec<CourseBundle> {
    bundled_catalog().to_vec()
}

fn bundled_catalog() -> &'static [CourseBundle] {
    static BUNDLED: OnceLock<Vec<CourseBundle>> = OnceLock::new();
    BUNDLED.get_or_init(|| {
        serde_json::from_str::<BundledCourseFile>(BUNDLED_RUST_BOOK_JSON)
            .ok()
            .filter(|file| !file.bundle.chapters.is_empty())
            .map(|file| vec![file.bundle])
            .unwrap_or_default()
    })
}

pub fn bundled_course(slug: &str) -> Option<CourseBundle> {
    bundled_catalog()
        .iter()
        .find(|course| course.slug == slug)
        .cloned()
}

pub fn bundled_course_version(slug: &str) -> Option<u32> {
    bundled_catalog()
        .iter()
        .find(|course| course.slug == slug)
        .map(|course| course.version)
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct CourseSummary {
    pub slug: String,
    pub title: String,
    pub tagline: String,
    pub description: String,
    pub language: String,
    pub difficulty: String,
    pub accent_color: u32,
    pub version: u32,
    pub runner_kind: RunnerKind,
    pub chapter_count: usize,
    pub lesson_count: usize,
}

#[derive(Deserialize)]
struct CatalogLessonRef {
    #[allow(dead_code)]
    id: String,
}

#[derive(Deserialize)]
struct CatalogChapterRef {
    #[serde(default, alias = "episodes")]
    lessons: Vec<CatalogLessonRef>,
}

#[derive(Deserialize)]
struct CatalogCourseRow {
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
    #[serde(default, alias = "seasons")]
    chapters: Vec<CatalogChapterRef>,
}

#[derive(Deserialize)]
struct RemoteLessonRow {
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
    #[serde(default)]
    files: BTreeMap<String, String>,
    #[serde(default)]
    blank_slate: bool,
}

#[derive(Deserialize)]
struct RemoteChapterRow {
    #[serde(default)]
    sort_order: i32,
    number: String,
    title: String,
    #[serde(default, alias = "episodes")]
    lessons: Vec<RemoteLessonRow>,
}

#[derive(Deserialize)]
struct RemoteCourseRow {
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
    #[serde(default, alias = "seasons")]
    chapters: Vec<RemoteChapterRow>,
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

fn supabase_config() -> (String, String) {
    let url = std::env::var("CODESTEP_SUPABASE_URL")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_SUPABASE_URL.to_string());
    let key = std::env::var("CODESTEP_SUPABASE_ANON_KEY")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_SUPABASE_ANON_KEY.to_string());
    (url.trim_end_matches('/').to_string(), key)
}

fn http_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(5))
        .timeout_read(Duration::from_secs(12))
        .build()
}

fn format_network_error(action: &str, err: ureq::Error) -> String {
    match err {
        ureq::Error::Transport(_) => format!(
            "Offline or unable to reach the remote catalog while {action}. Bundled courses remain available offline."
        ),
        ureq::Error::Status(code, _) => format!(
            "Remote catalog returned HTTP {code} while {action}. Try refreshing again shortly."
        ),
    }
}

const STATIC_CATALOG_ENV: &str = "CODESTEP_STATIC_CATALOG_URL";
const STATIC_CATALOG_SCHEMA: u32 = 1;

#[derive(Deserialize)]
struct StaticCatalogManifest {
    schema_version: u32,
    courses: Vec<CourseSummary>,
}

fn static_catalog_base() -> Option<String> {
    std::env::var(STATIC_CATALOG_ENV)
        .ok()
        .or_else(|| option_env!("CODESTEP_STATIC_CATALOG_URL").map(str::to_owned))
        .map(|url| url.trim().trim_end_matches('/').to_owned())
        .filter(|url| !url.is_empty())
}

pub fn uses_static_catalog() -> bool {
    static_catalog_base().is_some()
}

fn static_catalog_endpoint(base: &str, path: &str) -> Result<String, String> {
    // HTTPS in production; allow a local fixture server for developer testing.
    // Query strings, credentials and fragments aren't valid in this base URL.
    if !(base.starts_with("https://")
        || base.starts_with("http://127.0.0.1:")
        || base.starts_with("http://localhost:"))
        || base.contains(['?', '#', '@', '\\'])
    {
        return Err("Static catalog needs an HTTPS base URL (or a local test server).".into());
    }
    Ok(format!("{base}/{path}"))
}

fn validate_static_slug(slug: &str) -> bool {
    let mut bytes = slug.bytes();
    bytes.next().is_some_and(|b| b.is_ascii_alphanumeric())
        && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn static_course_path(slug: &str, version: u32) -> Result<String, String> {
    if !validate_static_slug(slug) || version == 0 {
        return Err("Invalid course slug or version in the static catalog.".into());
    }
    Ok(format!("v1/courses/{slug}/v{version}.json"))
}

fn parse_static_catalog(mut manifest: StaticCatalogManifest) -> Result<Vec<CourseSummary>, String> {
    if manifest.schema_version != STATIC_CATALOG_SCHEMA {
        return Err("The static catalog format is not supported by this CodeStep version.".into());
    }
    let mut slugs = std::collections::HashSet::new();
    for course in &manifest.courses {
        static_course_path(&course.slug, course.version)?;
        if !slugs.insert(course.slug.as_str()) {
            return Err("The static catalog listed the same course more than once.".into());
        }
    }
    manifest.courses.sort_by(|a, b| a.title.cmp(&b.title));
    Ok(manifest.courses)
}

fn fetch_static_catalog(base: &str) -> Result<Vec<CourseSummary>, String> {
    let endpoint = static_catalog_endpoint(base, "v1/catalog.json")?;
    let resp = http_agent()
        .get(&endpoint)
        .set("Accept", "application/json")
        .call()
        .map_err(|err| format_network_error("checking for course updates", err))?;
    let manifest = resp
        .into_json()
        .map_err(|_| "Received an unreadable response from the static catalog.".to_string())?;
    parse_static_catalog(manifest)
}

/// Learners may use the public static transport. Studio still reads from Supabase.
pub fn fetch_learner_catalog() -> Result<Vec<CourseSummary>, String> {
    match static_catalog_base() {
        Some(base) => fetch_static_catalog(&base),
        None => fetch_catalog(),
    }
}

fn fetch_static_course(
    base: &str,
    slug: &str,
    version: Option<u32>,
) -> Result<CourseBundle, String> {
    // The home screen supplies the version from its already-loaded manifest.
    // Only a cold catalog (e.g. --download) needs a second manifest request.
    let version = match version {
        Some(version) => version,
        None => {
            fetch_static_catalog(base)?
                .into_iter()
                .find(|summary| summary.slug == slug)
                .ok_or_else(|| format!("Course '{slug}' was not found in the static catalog."))?
                .version
        }
    };
    let endpoint = static_catalog_endpoint(base, &static_course_path(slug, version)?)?;
    let resp = http_agent()
        .get(&endpoint)
        .set("Accept", "application/json")
        .call()
        .map_err(|err| format_network_error(&format!("downloading '{slug}'"), err))?;
    let bundle: CourseBundle = resp
        .into_json()
        .map_err(|_| format!("Received an unreadable course payload for '{slug}'."))?;
    if bundle.slug != slug || bundle.version != version || bundle.total_lessons() == 0 {
        return Err(format!(
            "The static download for '{slug}' does not match the catalog."
        ));
    }
    Ok(bundle)
}

pub fn fetch_catalog() -> Result<Vec<CourseSummary>, String> {
    let (base_url, api_key) = supabase_config();
    let endpoint = format!(
        "{base_url}/rest/v1/courses?published=eq.true&order=title.asc&select=slug,title,tagline,description,language,difficulty,accent_color,version,runner_kind,seasons(episodes(id))"
    );

    let resp = http_agent()
        .get(&endpoint)
        .set("apikey", &api_key)
        .set("Authorization", &format!("Bearer {api_key}"))
        .set("Accept", "application/json")
        .call()
        .map_err(|e| format_network_error("checking for course updates", e))?;

    let rows: Vec<CatalogCourseRow> = resp
        .into_json()
        .map_err(|_| "Received an unreadable response from the course catalog.".to_string())?;

    Ok(rows
        .into_iter()
        .map(|row| {
            let chapter_count = row.chapters.len();
            let lesson_count = row.chapters.iter().map(|c| c.lessons.len()).sum();
            CourseSummary {
                slug: row.slug,
                title: row.title,
                tagline: row.tagline,
                description: row.description,
                language: row.language,
                difficulty: row.difficulty,
                accent_color: parse_hex_color(&row.accent_color, palette::ACCENT_CYAN),
                version: row.version,
                runner_kind: row.runner_kind,
                chapter_count,
                lesson_count,
            }
        })
        .collect())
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

/// Fetches a published course bundle read-only from the remote catalog without modifying
/// the local learner app's installed-course cache.
pub fn fetch_remote_course(slug: &str) -> Result<CourseBundle, String> {
    if slug.trim().is_empty() {
        return Err("Course slug cannot be empty.".to_string());
    }
    let (base_url, api_key) = supabase_config();
    let encoded_slug = percent_encode_query_value(slug);
    let endpoint_v2 = format!(
        "{base_url}/rest/v1/courses?slug=eq.{encoded_slug}&published=eq.true&select=slug,title,tagline,description,language,difficulty,accent_color,version,runner_kind,runner_config,seasons(sort_order,number,title,episodes(sort_order,slug,number,title,subtitle,active_file,project_files,lore,source,files,blank_slate))"
    );

    let agent = http_agent();
    let resp = match agent
        .get(&endpoint_v2)
        .set("apikey", &api_key)
        .set("Authorization", &format!("Bearer {api_key}"))
        .set("Accept", "application/json")
        .call()
    {
        Ok(r) => r,
        Err(ureq::Error::Status(400, _)) => {
            // Backward compatibility when remote PostgREST schema has not yet applied migration 0003.
            let endpoint_legacy = format!(
                "{base_url}/rest/v1/courses?slug=eq.{encoded_slug}&published=eq.true&select=slug,title,tagline,description,language,difficulty,accent_color,version,runner_kind,runner_config,seasons(sort_order,number,title,episodes(sort_order,slug,number,title,subtitle,active_file,project_files,lore,source))"
            );
            agent
                .get(&endpoint_legacy)
                .set("apikey", &api_key)
                .set("Authorization", &format!("Bearer {api_key}"))
                .set("Accept", "application/json")
                .call()
                .map_err(|e| format_network_error(&format!("downloading '{slug}'"), e))?
        }
        Err(e) => return Err(format_network_error(&format!("downloading '{slug}'"), e)),
    };

    let mut rows: Vec<RemoteCourseRow> = resp
        .into_json()
        .map_err(|_| format!("Received an unreadable course payload for '{slug}'."))?;

    let Some(row) = rows.pop() else {
        return Err(format!(
            "Course '{slug}' was not found in the remote catalog."
        ));
    };

    let bundle = convert_remote_course(row);
    if bundle.chapters.is_empty() || bundle.total_lessons() == 0 {
        return Err(format!("Course '{slug}' has no lessons yet."));
    }
    Ok(bundle)
}

pub fn download_course(slug: &str, known_version: Option<u32>) -> Result<CourseBundle, String> {
    let remote = match static_catalog_base() {
        Some(base) => fetch_static_course(&base, slug, known_version)?,
        None => fetch_remote_course(slug)?,
    };
    let local = list_installed_courses()
        .into_iter()
        .find(|course| course.slug == slug);
    keep_newest_course(remote, local, save_installed_course)
}

/// The catalog can lag behind the version embedded in the app. Never save or
/// open a download that would replace locally playable lessons with older ones.
fn keep_newest_course(
    remote: CourseBundle,
    local: Option<CourseBundle>,
    save: impl FnOnce(&CourseBundle) -> Result<(), String>,
) -> Result<CourseBundle, String> {
    if let Some(local) = local
        && local.version >= remote.version
    {
        return Ok(local);
    }
    save(&remote)?;
    Ok(remote)
}

fn convert_remote_course(mut row: RemoteCourseRow) -> CourseBundle {
    row.chapters.sort_by_key(|c| c.sort_order);
    let chapters = row
        .chapters
        .into_iter()
        .map(|mut c| {
            c.lessons.sort_by_key(|l| l.sort_order);
            ChapterData {
                number: c.number,
                title: c.title,
                lessons: c
                    .lessons
                    .into_iter()
                    .map(|l| LessonData {
                        id: l.slug,
                        number: l.number,
                        title: l.title,
                        subtitle: l.subtitle,
                        active_file: l.active_file,
                        project_files: l.project_files,
                        lore: l.lore,
                        source: l.source,
                        files: l.files,
                        blank_slate: l.blank_slate,
                    })
                    .collect(),
            }
        })
        .collect();

    CourseBundle {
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
        chapters,
    }
}

fn course_file_path(slug: &str) -> Option<PathBuf> {
    let safe_slug: String = slug
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if safe_slug.is_empty() || safe_slug.chars().all(|c| c == '_') {
        return None;
    }
    courses_dir().map(|dir| dir.join(format!("{safe_slug}.json")))
}

pub fn save_installed_course(bundle: &CourseBundle) -> Result<(), String> {
    use std::io::Write;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    let Some(path) = course_file_path(&bundle.slug) else {
        return Err("Invalid course slug or unable to locate OS user-data directory.".to_string());
    };
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create courses directory: {e}"))?;
    }
    let json = serde_json::to_string_pretty(bundle)
        .map_err(|e| format!("Failed to serialize course bundle: {e}"))?;
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp = path.with_extension(format!("json.{}.{}.tmp", std::process::id(), seq));
    let write_res = std::fs::File::create(&tmp).and_then(|mut f| {
        f.write_all(json.as_bytes())?;
        f.sync_all()
    });
    if let Err(e) = write_res {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("Failed to write course cache: {e}"));
    }
    if let Err(e) = std::fs::rename(&tmp, &path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("Failed to finalize course cache: {e}"));
    }
    Ok(())
}

/// Lists all locally playable courses: bundled offline courses merged with any
/// downloaded courses cached on disk (preferring newer cached versions).
pub fn list_installed_courses() -> Vec<CourseBundle> {
    let mut by_slug: HashMap<String, CourseBundle> = bundled_courses()
        .into_iter()
        .map(|b| (b.slug.clone(), b))
        .collect();

    if let Some(dir) = courses_dir()
        && let Ok(entries) = std::fs::read_dir(dir)
    {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            match std::fs::read_to_string(&path)
                .ok()
                .and_then(|raw| serde_json::from_str::<CourseBundle>(&raw).ok())
            {
                Some(bundle) if !bundle.chapters.is_empty() => {
                    let should_replace = by_slug
                        .get(&bundle.slug)
                        .is_none_or(|existing| bundle.version > existing.version);
                    if should_replace {
                        by_slug.insert(bundle.slug.clone(), bundle);
                    }
                }
                _ => {
                    eprintln!(
                        "codestep: skipping unreadable cached course file {}",
                        path.display()
                    );
                }
            }
        }
    }

    let mut courses: Vec<CourseBundle> = by_slug.into_values().collect();
    courses.sort_by(|a, b| a.title.cmp(&b.title));
    courses
}

pub fn delete_installed_course(slug: &str) -> Result<(), String> {
    let Some(path) = course_file_path(slug) else {
        return Ok(());
    };
    if path.exists() {
        std::fs::remove_file(path)
            .map_err(|e| format!("Failed to remove cached course '{slug}': {e}"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_older_or_equal_download_cannot_replace_the_local_rust_book() {
        let bundled = bundled_course("rust-the-book").unwrap();
        for version in [bundled.version - 2, bundled.version] {
            let mut catalog = bundled.clone();
            catalog.version = version;
            catalog.chapters[1].lessons[0].source = "fn main() {}".into();

            let active = keep_newest_course(catalog, Some(bundled.clone()), |_| {
                panic!("must not persist this catalog snapshot")
            })
            .unwrap();
            assert_eq!(active, bundled);
        }
    }

    #[test]
    fn a_newer_download_and_an_uninstalled_course_still_install() {
        let bundled = bundled_course("rust-the-book").unwrap();
        let mut catalog = bundled.clone();
        catalog.version += 1;
        for local in [None, Some(bundled.clone())] {
            let mut saved = false;
            let active = keep_newest_course(catalog.clone(), local, |course| {
                assert_eq!(course, &catalog);
                saved = true;
                Ok(())
            })
            .unwrap();
            assert!(saved);
            assert_eq!(active, catalog);
        }
    }

    #[test]
    fn cargo_and_game_setup_each_teach_one_new_line() {
        let course = bundled_courses().remove(0);
        for (chapter, lesson, greeting) in [(0, 1, "Hello, Cargo!"), (1, 0, "Guessing game ready!")]
        {
            let previous = course.previous_lesson_files(chapter, lesson);
            let lesson = &course.chapters[chapter].lessons[lesson];
            let path = "src/main.rs";
            let lines = crate::diff::parse_lesson_file_with_diff(
                Some(previous[path].as_str()),
                &lesson.files[path],
            );
            let edits: Vec<String> = lines
                .iter()
                .filter(|line| line.is_editable())
                .map(|line| line.spans.iter().map(|span| span.text.as_str()).collect())
                .filter(|line: &String| !line.trim().is_empty())
                .collect();
            assert_eq!(edits, [format!("    println!(\"{greeting}\");")]);
        }
    }

    #[test]
    fn bundled_courses_load_offline_with_lessons() {
        let courses = bundled_courses();
        assert!(!courses.is_empty(), "expected at least 1 bundled course");
        let slugs: Vec<&str> = courses.iter().map(|c| c.slug.as_str()).collect();
        assert!(slugs.contains(&"rust-the-book"));
        for c in &courses {
            assert!(!c.chapters.is_empty());
            assert!(c.total_lessons() > 0);
        }
    }

    #[test]
    fn static_manifest_rejects_unknown_schema_and_duplicate_slugs() {
        let row = serde_json::json!({
            "slug": "example", "title": "Example", "tagline": "", "description": "",
            "language": "Rust", "difficulty": "Beginner", "accent_color": 16777215,
            "version": 7, "runner_kind": "rust_cli", "chapter_count": 1, "lesson_count": 2
        });
        let manifest = |schema_version, courses| {
            serde_json::from_value(serde_json::json!({
                "schema_version": schema_version, "courses": courses
            }))
            .unwrap()
        };
        let catalog = parse_static_catalog(manifest(1, vec![row.clone()])).unwrap();
        assert_eq!(catalog[0].version, 7);
        assert!(parse_static_catalog(manifest(2, vec![row.clone()])).is_err());
        assert!(parse_static_catalog(manifest(1, vec![row.clone(), row])).is_err());
        assert!(static_course_path("../private", 7).is_err());
        assert!(static_course_path("valid-slug", 0).is_err());
        assert!(static_catalog_endpoint("http://catalog.codestep.org", "v1/catalog.json").is_err());
        assert_eq!(
            static_course_path("valid-slug", 7).unwrap(),
            "v1/courses/valid-slug/v7.json"
        );
    }

    #[test]
    fn static_download_uses_the_manifest_version_without_another_manifest_request() {
        use std::io::{BufRead, BufReader, Write};
        use std::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let bundle = bundled_courses().remove(0);
        let expected_path = static_course_path(&bundle.slug, bundle.version).unwrap();
        let payload = serde_json::to_vec(&bundle).unwrap();
        let server = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            let mut reader = BufReader::new(&mut socket);
            let mut header = String::new();
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap() == 0 || line == "\r\n" {
                    break;
                }
                header.push_str(&line);
            }
            assert!(header.starts_with(&format!("GET /{expected_path} HTTP/1.1")));
            let normalized = header.to_ascii_lowercase();
            assert!(!normalized.contains("authorization:"));
            assert!(!normalized.contains("apikey:"));
            write!(socket, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n", payload.len()).unwrap();
            socket.write_all(&payload).unwrap();
        });
        let got = fetch_static_course(&base, &bundle.slug, Some(bundle.version)).unwrap();
        server.join().unwrap();
        assert_eq!(got, bundle);
    }

    #[test]
    fn remote_course_row_sorts_chapters_and_lessons() {
        let json = r##"{
            "slug": "rust-cli",
            "title": "Rust CLI",
            "tagline": "Build tools",
            "description": "Learn Rust CLI.",
            "language": "Rust",
            "difficulty": "Beginner",
            "accent_color": "#34d399",
            "version": 2,
            "runner_kind": "rust_cli",
            "runner_config": {},
            "glossary": {},
            "seasons": [
                {
                    "sort_order": 2,
                    "number": "02",
                    "title": "Second",
                    "episodes": [
                        {
                            "sort_order": 2,
                            "slug": "s2e02",
                            "number": "02",
                            "title": "B",
                            "subtitle": "",
                            "active_file": "src/main.rs",
                            "project_files": ["src/main.rs"],
                            "lore": "",
                            "source": "fn main() {}"
                        },
                        {
                            "sort_order": 1,
                            "slug": "s2e01",
                            "number": "01",
                            "title": "A",
                            "subtitle": "",
                            "active_file": "src/main.rs",
                            "project_files": ["src/main.rs"],
                            "lore": "",
                            "source": "fn main() {}"
                        }
                    ]
                },
                {
                    "sort_order": 1,
                    "number": "01",
                    "title": "First",
                    "episodes": []
                }
            ]
        }"##;

        let row: RemoteCourseRow = serde_json::from_str(json).unwrap();
        let bundle = convert_remote_course(row);
        assert_eq!(bundle.accent_color, 0x34d399);
        assert_eq!(bundle.chapters[0].number, "01");
        assert_eq!(bundle.chapters[1].number, "02");
        assert_eq!(bundle.chapters[1].lessons[0].id, "s2e01");
        assert_eq!(bundle.chapters[1].lessons[1].id, "s2e02");
        assert!(bundle.chapters[1].lessons[0].files.is_empty());
        assert!(!bundle.chapters[1].lessons[0].blank_slate);
    }

    #[test]
    fn remote_course_row_preserves_multifile_and_blank_slate() {
        let json = r##"{
            "slug": "multi-demo",
            "title": "Multi Demo",
            "seasons": [
                {
                    "sort_order": 1,
                    "number": "01",
                    "title": "Ch 1",
                    "episodes": [
                        {
                            "sort_order": 1,
                            "slug": "c1l1",
                            "number": "01",
                            "title": "Split Modules",
                            "active_file": "src/main.rs",
                            "files": {
                                "src/main.rs": "mod util; fn main() { util::hi(); }",
                                "src/util.rs": "pub fn hi() {}"
                            },
                            "blank_slate": true
                        }
                    ]
                }
            ]
        }"##;
        let row: RemoteCourseRow = serde_json::from_str(json).unwrap();
        let bundle = convert_remote_course(row);
        let lesson = &bundle.chapters[0].lessons[0];
        assert!(lesson.blank_slate);
        assert_eq!(lesson.files.len(), 2);
        assert_eq!(
            lesson.files.get("src/util.rs").map(String::as_str),
            Some("pub fn hi() {}")
        );
    }
}
