use crate::curriculum::{
    ChapterData, CourseBundle, LessonData, RunnerConfig, RunnerKind, is_retired_gpui_slug,
    parse_hex_color,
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
const BUNDLED_LINE_LEDGER_JSON: &str = include_str!("../../courses/line-ledger.json");
pub const LINE_LEDGER_SLUG: &str = "line-ledger";
const BUNDLED_GPUI_FUNDAMENTALS_JSON: &str = include_str!("../../courses/gpui-fundamentals.json");
const BUNDLED_WGPU_GRAPHICS_JSON: &str = include_str!("../../courses/wgpu-graphics.json");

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
        [
            BUNDLED_RUST_BOOK_JSON,
            BUNDLED_LINE_LEDGER_JSON,
            BUNDLED_GPUI_FUNDAMENTALS_JSON,
            BUNDLED_WGPU_GRAPHICS_JSON,
        ]
        .into_iter()
        .filter_map(
            |json| match serde_json::from_str::<BundledCourseFile>(json) {
                Ok(file) => Some(file),
                Err(err) => {
                    eprintln!("codestep: skipping invalid bundled course JSON: {err}");
                    None
                }
            },
        )
        .filter(|file| !file.bundle.chapters.is_empty())
        .map(|file| file.bundle)
        .collect()
    })
}

/// Bundled order is the suggested path. Updates replace content, never its position.
pub fn path_step(slug: &str) -> Option<usize> {
    bundled_catalog()
        .iter()
        .position(|c| c.slug == slug)
        .map(|i| i + 1)
}

pub fn sort_courses(courses: &mut [CourseBundle]) {
    courses.sort_by(|a, b| {
        path_step(&a.slug)
            .unwrap_or(usize::MAX)
            .cmp(&path_step(&b.slug).unwrap_or(usize::MAX))
            .then_with(|| a.title.cmp(&b.title))
            .then_with(|| a.slug.cmp(&b.slug))
    });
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

#[derive(Clone, Debug, PartialEq, Eq)]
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

    let mut catalog: Vec<_> = rows
        .into_iter()
        .filter(|row| !is_retired_gpui_slug(&row.slug))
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
        .collect();
    catalog.sort_by_key(|row| path_step(&row.slug).unwrap_or(usize::MAX));
    Ok(catalog)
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

pub fn download_course(slug: &str) -> Result<CourseBundle, String> {
    let remote = fetch_remote_course(slug)?;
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
                Some(bundle) if is_retired_gpui_slug(&bundle.slug) => {}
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
    sort_courses(&mut courses);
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
    fn path_survives_updated_titles_and_extra_courses() {
        let mut items = bundled_courses();
        items.reverse();
        items[0].title = "AAA".to_owned();
        for slug in ["z", "a"] {
            let mut other = items[0].clone();
            other.slug = slug.into();
            other.title = slug.into();
            items.push(other);
        }
        sort_courses(&mut items);
        assert_eq!(
            items.iter().map(|c| c.slug.as_str()).collect::<Vec<_>>(),
            [
                "rust-the-book",
                "line-ledger",
                "gpui-fundamentals",
                "wgpu-graphics",
                "a",
                "z"
            ]
        );
    }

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
        assert!(slugs.contains(&LINE_LEDGER_SLUG));
        assert!(slugs.contains(&crate::curriculum::DEFAULT_GPUI_COURSE_SLUG));
        assert!(slugs.contains(&crate::curriculum::DEFAULT_WGPU_COURSE_SLUG));
        for c in &courses {
            assert!(!c.chapters.is_empty());
            assert!(c.total_lessons() > 0);
        }
    }

    #[test]
    fn every_bundled_course_json_parses() {
        for json in [
            BUNDLED_RUST_BOOK_JSON,
            BUNDLED_LINE_LEDGER_JSON,
            BUNDLED_GPUI_FUNDAMENTALS_JSON,
            BUNDLED_WGPU_GRAPHICS_JSON,
        ] {
            let parsed: BundledCourseFile =
                serde_json::from_str(json).expect("bundled course JSON must parse");
            assert!(!parsed.bundle.chapters.is_empty());
        }
    }

    #[test]
    fn bundled_lesson_files_start_with_code_not_a_blank_spacer() {
        for course in bundled_courses() {
            for chapter in &course.chapters {
                for lesson in &chapter.lessons {
                    for (path, source) in lesson.resolved_files() {
                        let first = source.lines().next().unwrap_or_default();
                        assert!(
                            !first.trim().is_empty(),
                            "{} {path} starts with a blank line",
                            lesson.id
                        );
                        assert_ne!(
                            first.trim(),
                            "/// @static",
                            "{} {path} starts with a bare static marker",
                            lesson.id
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn line_ledger_lessons_have_subtitles_and_inline_notes() {
        let course = bundled_course(LINE_LEDGER_SLUG).expect("line-ledger must be bundled");
        for chapter in &course.chapters {
            for lesson in &chapter.lessons {
                assert!(!lesson.subtitle.trim().is_empty(), "{}", lesson.id);
                assert!(
                    lesson
                        .resolved_files()
                        .values()
                        .any(|source| source.contains("/*@note")),
                    "{} needs at least one inline note",
                    lesson.id
                );
            }
        }
    }

    #[test]
    fn bundled_gpui_course_loads_with_32_lessons() {
        let gpui = bundled_course(crate::curriculum::DEFAULT_GPUI_COURSE_SLUG)
            .expect("GPUI Fundamentals must be bundled");
        assert_eq!(gpui.runner_kind, RunnerKind::RustGpui);
        assert_eq!(gpui.chapters.len(), 8);
        assert_eq!(gpui.total_lessons(), 32);
    }

    #[test]
    fn bundled_wgpu_course_loads_with_32_lessons() {
        let wgpu = bundled_course(crate::curriculum::DEFAULT_WGPU_COURSE_SLUG)
            .expect("wgpu-graphics must be bundled");
        assert_eq!(wgpu.runner_kind, RunnerKind::RustWgpu);
        assert_eq!(wgpu.chapters.len(), 8);
        assert_eq!(wgpu.total_lessons(), 32);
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
