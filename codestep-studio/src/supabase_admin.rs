use crate::local_store::{studio_data_dir, validate_course};
use codestep::courses::{DEFAULT_SUPABASE_ANON_KEY, DEFAULT_SUPABASE_URL};
use codestep::curriculum::{
    ChapterData, CourseBundle, LessonData, RunnerConfig, RunnerKind, parse_hex_color,
};
use codestep::syntax::palette;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const MIGRATION_HINT: &str = "supabase/migrations/0002_admin_auth_and_atomic_upsert.sql";
const MIGRATION_0003_HINT: &str = "supabase/migrations/0003_multifile_and_blank_slate.sql";

static NEXT_LOCAL_ID: AtomicU64 = AtomicU64::new(1);

fn next_local_id() -> u64 {
    NEXT_LOCAL_ID.fetch_add(1, Ordering::Relaxed)
}

fn now_epoch() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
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
        let cargo_toml =
            format!("[package]\nname = \"{slug}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n");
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
                    stdin: None,
                },
                chapters: vec![ChapterData {
                    number: "01".to_string(),
                    title: "Getting Started".to_string(),
                    lessons: vec![LessonData {
                        id: "c1l01".to_string(),
                        number: "01".to_string(),
                        title: "Hello World".to_string(),
                        subtitle: "Your first runnable lesson".to_string(),
                        active_file: "src/main.rs".to_string(),
                        project_files: vec!["Cargo.toml".to_string(), "src/main.rs".to_string()],
                        lore: "[Intro]\n\nType this program and press Ctrl+Enter to run it."
                            .to_string(),
                        source: "fn main() {\n    println!(\"Hello, CodeStep!\");\n}".to_string(),
                        files: BTreeMap::from([(
                            "src/main.rs".to_string(),
                            "fn main() {\n    println!(\"Hello, CodeStep!\");\n}".to_string(),
                        )]),
                        blank_slate: false,
                    }],
                }],
            },
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
pub enum AdminAuth {
    SupabaseUser {
        base_url: String,
        anon_key: String,
        access_token: String,
        refresh_token: String,
        email: String,
        expires_at_epoch: u64,
    },
    ServiceKey {
        base_url: String,
        service_key: String,
    },
}

impl std::fmt::Debug for AdminAuth {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SupabaseUser {
                base_url,
                anon_key,
                email,
                expires_at_epoch,
                ..
            } => f
                .debug_struct("SupabaseUser")
                .field("base_url", base_url)
                .field("anon_key", anon_key)
                .field("access_token", &"[REDACTED]")
                .field("refresh_token", &"[REDACTED]")
                .field("email", email)
                .field("expires_at_epoch", expires_at_epoch)
                .finish(),
            Self::ServiceKey { base_url, .. } => f
                .debug_struct("ServiceKey")
                .field("base_url", base_url)
                .field("service_key", &"[REDACTED]")
                .finish(),
        }
    }
}

impl AdminAuth {
    pub fn label(&self) -> String {
        match self {
            Self::SupabaseUser { email, .. } => email.clone(),
            Self::ServiceKey { .. } => "service_role".to_string(),
        }
    }

    pub fn is_service_key(&self) -> bool {
        matches!(self, Self::ServiceKey { .. })
    }

    pub fn base_url(&self) -> &str {
        match self {
            Self::SupabaseUser { base_url, .. } | Self::ServiceKey { base_url, .. } => base_url,
        }
    }

    fn api_key(&self) -> &str {
        match self {
            Self::SupabaseUser { anon_key, .. } => anon_key,
            Self::ServiceKey { service_key, .. } => service_key,
        }
    }

    fn bearer_token(&self) -> &str {
        match self {
            Self::SupabaseUser { access_token, .. } => access_token,
            Self::ServiceKey { service_key, .. } => service_key,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredSession {
    pub base_url: String,
    pub anon_key: String,
    pub access_token: String,
    pub refresh_token: String,
    pub email: String,
    pub expires_at_epoch: u64,
}

impl std::fmt::Debug for StoredSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StoredSession")
            .field("base_url", &self.base_url)
            .field("anon_key", &self.anon_key)
            .field("access_token", &"[REDACTED]")
            .field("refresh_token", &"[REDACTED]")
            .field("email", &self.email)
            .field("expires_at_epoch", &self.expires_at_epoch)
            .finish()
    }
}

impl StoredSession {
    pub fn from_auth(auth: &AdminAuth) -> Option<Self> {
        match auth {
            AdminAuth::SupabaseUser {
                base_url,
                anon_key,
                access_token,
                refresh_token,
                email,
                expires_at_epoch,
            } => Some(Self {
                base_url: base_url.clone(),
                anon_key: anon_key.clone(),
                access_token: access_token.clone(),
                refresh_token: refresh_token.clone(),
                email: email.clone(),
                expires_at_epoch: *expires_at_epoch,
            }),
            AdminAuth::ServiceKey { .. } => None,
        }
    }

    pub fn into_auth(self) -> AdminAuth {
        AdminAuth::SupabaseUser {
            base_url: self.base_url,
            anon_key: self.anon_key,
            access_token: self.access_token,
            refresh_token: self.refresh_token,
            email: self.email,
            expires_at_epoch: self.expires_at_epoch,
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

/// Returns the `.env.local` that `load_env_local` would read, if one exists.
pub fn env_local_path() -> Option<PathBuf> {
    let cwd = std::env::current_dir().ok()?;
    cwd.ancestors()
        .take(6)
        .map(|ancestor| ancestor.join(".env.local"))
        .find(|candidate| candidate.is_file())
}

fn load_env_local() -> HashMap<String, String> {
    if let Some(path) = env_local_path()
        && let Ok(raw) = std::fs::read_to_string(path)
    {
        return parse_dotenv(&raw);
    }
    if std::env::current_dir().is_err()
        && let Ok(raw) = std::fs::read_to_string(".env.local")
    {
        return parse_dotenv(&raw);
    }
    HashMap::new()
}

fn resolve_env_or_dotenv(file_env: &HashMap<String, String>, key: &str) -> Option<String> {
    std::env::var(key)
        .ok()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| file_env.get(key).filter(|s| !s.trim().is_empty()).cloned())
}

fn resolve_supabase_public_config() -> (String, String) {
    let file_env = load_env_local();
    let url = resolve_env_or_dotenv(&file_env, "CODESTEP_SUPABASE_URL")
        .unwrap_or_else(|| DEFAULT_SUPABASE_URL.to_string());
    let anon_key = resolve_env_or_dotenv(&file_env, "CODESTEP_SUPABASE_ANON_KEY")
        .unwrap_or_else(|| DEFAULT_SUPABASE_ANON_KEY.to_string());
    (url.trim_end_matches('/').to_string(), anon_key)
}

fn session_file_path() -> PathBuf {
    studio_data_dir().join("session.json")
}

fn write_session_to_path(path: &Path, session: &StoredSession) -> Result<(), String> {
    static COUNTER: AtomicU64 = AtomicU64::new(0);

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create session directory: {e}"))?;
    }
    let json = serde_json::to_string_pretty(session)
        .map_err(|e| format!("Failed to serialize admin session: {e}"))?;
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp = path.with_extension(format!("json.{}.{}.tmp", std::process::id(), seq));

    let write_res = (|| -> std::io::Result<()> {
        let mut opts = std::fs::OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut f = opts.open(&tmp)?;
        f.write_all(json.as_bytes())?;
        f.sync_all()
    })();

    if let Err(e) = write_res {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("Failed to write session file: {e}"));
    }
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("Failed to finalize session file: {e}"));
    }
    Ok(())
}

fn read_session_from_path(path: &Path) -> Option<StoredSession> {
    let raw = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

fn http_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(20))
        .build()
}

fn format_ureq_error(action: &str, err: ureq::Error) -> String {
    match err {
        ureq::Error::Status(code, resp) => {
            let body = resp.into_string().unwrap_or_default();
            let detail = serde_json::from_str::<serde_json::Value>(&body)
                .ok()
                .and_then(|v| {
                    v.get("error_description")
                        .or_else(|| v.get("message"))
                        .or_else(|| v.get("msg"))
                        .or_else(|| v.get("error"))
                        .and_then(|s| s.as_str())
                        .map(String::from)
                })
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| body.trim().to_string());
            if detail.is_empty() {
                format!("{action} failed (HTTP {code}).")
            } else {
                format!("{action} failed (HTTP {code}): {detail}")
            }
        }
        ureq::Error::Transport(t) => format!("{action} failed (network error): {t}"),
    }
}

#[derive(Deserialize)]
struct AuthUser {
    #[serde(default)]
    email: Option<String>,
}

#[derive(Deserialize)]
struct AuthTokenResponse {
    access_token: String,
    refresh_token: String,
    #[serde(default)]
    expires_in: Option<u64>,
    #[serde(default)]
    expires_at: Option<u64>,
    #[serde(default)]
    user: Option<AuthUser>,
}

#[derive(Deserialize)]
struct StudioAdminRow {
    #[allow(dead_code)]
    user_id: String,
}

fn refresh_session_tokens(
    base_url: &str,
    anon_key: &str,
    refresh_token: &str,
) -> Result<AuthTokenResponse, String> {
    let endpoint = format!("{base_url}/auth/v1/token?grant_type=refresh_token");
    let resp = http_agent()
        .post(&endpoint)
        .set("apikey", anon_key)
        .set("Accept", "application/json")
        .send_json(serde_json::json!({ "refresh_token": refresh_token }))
        .map_err(|e| format_ureq_error("Session refresh", e))?;
    resp.into_json::<AuthTokenResponse>()
        .map_err(|e| format!("Invalid session refresh response: {e}"))
}

/// Restores admin credentials from either `CODESTEP_SUPABASE_SERVICE_KEY` (env / `.env.local`)
/// or a saved Supabase Auth session in `<studio_data_dir>/session.json`.
pub fn try_restore_admin_auth() -> Option<AdminAuth> {
    let file_env = load_env_local();
    if let Some(service_key) = resolve_env_or_dotenv(&file_env, "CODESTEP_SUPABASE_SERVICE_KEY") {
        let base_url = resolve_env_or_dotenv(&file_env, "CODESTEP_SUPABASE_URL")
            .unwrap_or_else(|| DEFAULT_SUPABASE_URL.to_string())
            .trim_end_matches('/')
            .to_string();
        return Some(AdminAuth::ServiceKey {
            base_url,
            service_key,
        });
    }

    let path = session_file_path();
    let stored = read_session_from_path(&path)?;
    Some(stored.into_auth())
}

/// Signs in an admin via Supabase Auth (email + password) and verifies membership in `public.studio_admins`.
pub fn sign_in_admin(email: &str, password: &str, remember: bool) -> Result<AdminAuth, String> {
    let email = email.trim();
    if email.is_empty() || password.is_empty() {
        return Err("Email and password are required.".to_string());
    }

    let (base_url, anon_key) = resolve_supabase_public_config();
    let token_url = format!("{base_url}/auth/v1/token?grant_type=password");
    let token_resp = http_agent()
        .post(&token_url)
        .set("apikey", &anon_key)
        .set("Accept", "application/json")
        .send_json(serde_json::json!({
            "email": email,
            "password": password,
        }))
        .map_err(|e| format_ureq_error("Sign in", e))?;

    let token: AuthTokenResponse = token_resp
        .into_json()
        .map_err(|e| format!("Invalid auth token response: {e}"))?;

    // Verify the authenticated user is listed in public.studio_admins.
    let admin_check_url = format!("{base_url}/rest/v1/studio_admins?select=user_id");
    let check_resp = http_agent()
        .get(&admin_check_url)
        .set("apikey", &anon_key)
        .set("Authorization", &format!("Bearer {}", token.access_token))
        .set("Accept", "application/json")
        .call()
        .map_err(|err| match err {
            ureq::Error::Status(404, _) => format!(
                "Table public.studio_admins was not found (HTTP 404). Apply {MIGRATION_HINT} in Supabase SQL Editor first."
            ),
            other => format_ureq_error("Admin verification", other),
        })?;

    let rows: Vec<StudioAdminRow> = check_resp
        .into_json()
        .map_err(|e| format!("Invalid studio_admins verification response: {e}"))?;
    if rows.is_empty() {
        return Err(
            "This account is not listed in public.studio_admins. Add your user_id to studio_admins in Supabase SQL Editor."
                .to_string(),
        );
    }

    let expires_at_epoch = token
        .expires_at
        .unwrap_or_else(|| now_epoch().saturating_add(token.expires_in.unwrap_or(3600)));
    let resolved_email = token
        .user
        .and_then(|u| u.email)
        .filter(|e| !e.trim().is_empty())
        .unwrap_or_else(|| email.to_string());

    let auth = AdminAuth::SupabaseUser {
        base_url,
        anon_key,
        access_token: token.access_token,
        refresh_token: token.refresh_token,
        email: resolved_email,
        expires_at_epoch,
    };

    if remember {
        if let Some(stored) = StoredSession::from_auth(&auth) {
            write_session_to_path(&session_file_path(), &stored)?;
        }
    } else {
        let _ = sign_out_admin();
    }

    Ok(auth)
}

/// Signs out by removing the persisted admin session file if present.
pub fn sign_out_admin() -> Result<(), String> {
    let path = session_file_path();
    if path.exists() {
        std::fs::remove_file(&path)
            .map_err(|e| format!("Failed to remove saved session {}: {e}", path.display()))?;
    }
    Ok(())
}

/// Forces a token refresh for a `SupabaseUser` session and persists it only if `session.json` already exists.
pub fn force_refresh(auth: &mut AdminAuth) -> Result<(), String> {
    let AdminAuth::SupabaseUser {
        base_url,
        anon_key,
        access_token,
        refresh_token,
        email,
        expires_at_epoch,
    } = auth
    else {
        return Ok(());
    };

    let refreshed = refresh_session_tokens(base_url, anon_key, refresh_token)?;
    *access_token = refreshed.access_token;
    *refresh_token = refreshed.refresh_token;
    *expires_at_epoch = refreshed
        .expires_at
        .unwrap_or_else(|| now_epoch().saturating_add(refreshed.expires_in.unwrap_or(3600)));
    if let Some(new_email) = refreshed
        .user
        .and_then(|u| u.email)
        .filter(|e| !e.trim().is_empty())
    {
        *email = new_email;
    }

    let path = session_file_path();
    if path.exists()
        && let Some(stored) = StoredSession::from_auth(auth)
    {
        let _ = write_session_to_path(&path, &stored);
    }

    Ok(())
}

/// Refreshes a `SupabaseUser` session if it is expired or within 60 seconds of expiring.
pub fn refresh_if_needed(auth: &mut AdminAuth) -> Result<(), String> {
    let AdminAuth::SupabaseUser {
        expires_at_epoch, ..
    } = auth
    else {
        return Ok(());
    };

    if now_epoch().saturating_add(60) < *expires_at_epoch {
        return Ok(());
    }

    force_refresh(auth)
}

fn with_401_retry<F, M>(
    auth: &mut AdminAuth,
    mut send: F,
    map_err: M,
) -> Result<ureq::Response, String>
where
    F: FnMut(&AdminAuth) -> Result<ureq::Response, Box<ureq::Error>>,
    M: Fn(ureq::Error) -> String,
{
    match send(auth) {
        Ok(resp) => Ok(resp),
        Err(err) if matches!(*err, ureq::Error::Status(401, _)) && !auth.is_service_key() => {
            force_refresh(auth)?;
            send(auth).map_err(|e| map_err(*e))
        }
        Err(err) => Err(map_err(*err)),
    }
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
    #[serde(default)]
    files: BTreeMap<String, String>,
    #[serde(default)]
    blank_slate: bool,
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
    #[serde(default = "default_published")]
    published: bool,
    #[serde(default)]
    seasons: Vec<RemoteSeasonRow>,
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

fn map_fetch_courses_error(err: ureq::Error) -> String {
    match err {
        ureq::Error::Status(400, resp) => {
            let body = resp.into_string().unwrap_or_default();
            format_fetch_400_error(&body)
        }
        other => format_ureq_error("Supabase course fetch", other),
    }
}

fn format_fetch_400_error(body: &str) -> String {
    let lower = body.to_ascii_lowercase();
    if lower.contains("files")
        || lower.contains("blank_slate")
        || lower.contains("does not exist")
        || lower.contains("42703")
    {
        format!(
            "Supabase schema is missing multi-file columns (episodes.files / episodes.blank_slate) (HTTP 400). Apply {MIGRATION_0003_HINT} in Supabase SQL Editor first."
        )
    } else if body.trim().is_empty() {
        "Supabase course fetch failed (HTTP 400).".to_string()
    } else {
        format!("Supabase course fetch failed (HTTP 400): {}", body.trim())
    }
}

/// Fetches all courses (including drafts) from Supabase using the active admin auth.
pub fn fetch_all_courses(auth: &mut AdminAuth) -> Result<Vec<AdminCourse>, String> {
    refresh_if_needed(auth)?;

    let endpoint = format!(
        "{}/rest/v1/courses?order=title.asc&select=id,slug,title,tagline,description,language,difficulty,accent_color,version,runner_kind,runner_config,published,seasons(sort_order,number,title,episodes(sort_order,slug,number,title,subtitle,active_file,project_files,lore,source,files,blank_slate))",
        auth.base_url()
    );

    let resp = with_401_retry(
        auth,
        |auth| {
            http_agent()
                .get(&endpoint)
                .set("apikey", auth.api_key())
                .set("Authorization", &format!("Bearer {}", auth.bearer_token()))
                .set("Accept", "application/json")
                .call()
                .map_err(Box::new)
        },
        map_fetch_courses_error,
    )?;

    let rows: Vec<RemoteAdminCourseRow> = resp
        .into_json()
        .map_err(|e| format!("Invalid Supabase response: {e}"))?;

    Ok(rows
        .into_iter()
        .map(|mut row| {
            row.seasons.sort_by_key(|s| s.sort_order);
            let chapters = row
                .seasons
                .into_iter()
                .map(|mut s| {
                    s.episodes.sort_by_key(|e| e.sort_order);
                    ChapterData {
                        number: s.number,
                        title: s.title,
                        lessons: s
                            .episodes
                            .into_iter()
                            .map(|e| LessonData {
                                id: e.slug,
                                number: e.number,
                                title: e.title,
                                subtitle: e.subtitle,
                                active_file: e.active_file,
                                project_files: e.project_files,
                                lore: e.lore,
                                source: e.source,
                                files: e.files,
                                blank_slate: e.blank_slate,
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
                    chapters,
                },
            }
        })
        .collect())
}

/// Builds the JSON payload expected by `public.admin_upsert_course(payload jsonb)`.
pub fn build_upsert_payload(course: &AdminCourse) -> serde_json::Value {
    let runner_kind = match course.bundle.runner_kind {
        RunnerKind::RustGpui => "rust_gpui",
        RunnerKind::RustWgpu => "rust_wgpu",
        RunnerKind::RustCli => "rust_cli",
        RunnerKind::None => "none",
    };

    // Supabase RPC wire format uses `seasons` and `episodes` table/JSON names.
    let seasons: Vec<serde_json::Value> = course
        .bundle
        .chapters
        .iter()
        .map(|chapter| {
            let episodes: Vec<serde_json::Value> = chapter
                .lessons
                .iter()
                .map(|lesson| {
                    let resolved = lesson.resolved_files();
                    let dual_source = resolved
                        .get(&lesson.active_file)
                        .cloned()
                        .unwrap_or_else(|| lesson.source.clone());
                    let dual_project_files: Vec<String> = resolved.keys().cloned().collect();
                    serde_json::json!({
                        "slug": lesson.id,
                        "id": lesson.id,
                        "number": lesson.number,
                        "title": lesson.title,
                        "subtitle": lesson.subtitle,
                        "active_file": lesson.active_file,
                        "project_files": dual_project_files,
                        "lore": lesson.lore,
                        "source": dual_source,
                        "files": resolved,
                        "blank_slate": lesson.blank_slate,
                    })
                })
                .collect();
            serde_json::json!({
                "number": chapter.number,
                "title": chapter.title,
                "episodes": episodes,
            })
        })
        .collect();

    let mut obj = serde_json::Map::new();
    if let Some(id) = course
        .remote_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        obj.insert("id".to_string(), serde_json::Value::String(id.to_string()));
    }
    obj.insert(
        "slug".to_string(),
        serde_json::Value::String(course.bundle.slug.clone()),
    );
    obj.insert(
        "title".to_string(),
        serde_json::Value::String(course.bundle.title.clone()),
    );
    obj.insert(
        "tagline".to_string(),
        serde_json::Value::String(course.bundle.tagline.clone()),
    );
    obj.insert(
        "description".to_string(),
        serde_json::Value::String(course.bundle.description.clone()),
    );
    obj.insert(
        "language".to_string(),
        serde_json::Value::String(course.bundle.language.clone()),
    );
    obj.insert(
        "difficulty".to_string(),
        serde_json::Value::String(course.bundle.difficulty.clone()),
    );
    obj.insert(
        "accent_color".to_string(),
        serde_json::Value::String(course.accent_hex()),
    );
    obj.insert(
        "version".to_string(),
        serde_json::json!(course.bundle.version),
    );
    obj.insert(
        "runner_kind".to_string(),
        serde_json::Value::String(runner_kind.to_string()),
    );
    obj.insert(
        "runner_config".to_string(),
        serde_json::to_value(&course.bundle.runner_config)
            .unwrap_or_else(|_| serde_json::json!({})),
    );
    obj.insert(
        "published".to_string(),
        serde_json::Value::Bool(course.published),
    );
    obj.insert("seasons".to_string(), serde_json::Value::Array(seasons));

    serde_json::Value::Object(obj)
}

/// Atomically upserts a course (plus its seasons and episodes) via `rpc/admin_upsert_course`.
/// Returns the persisted remote UUID.
pub fn save_course(auth: &mut AdminAuth, course: &AdminCourse) -> Result<String, String> {
    validate_course(course)?;
    refresh_if_needed(auth)?;

    let endpoint = format!("{}/rest/v1/rpc/admin_upsert_course", auth.base_url());
    let payload = build_upsert_payload(course);
    let body = serde_json::json!({ "payload": payload });

    let resp = with_401_retry(
        auth,
        |auth| {
            http_agent()
                .post(&endpoint)
                .set("apikey", auth.api_key())
                .set("Authorization", &format!("Bearer {}", auth.bearer_token()))
                .set("Accept", "application/json")
                .send_json(body.clone())
                .map_err(Box::new)
        },
        |err| match err {
            ureq::Error::Status(404, _) => format!(
                "RPC function admin_upsert_course was not found (HTTP 404). Apply {MIGRATION_HINT} in Supabase SQL Editor first."
            ),
            other => format_ureq_error("Course publish", other),
        },
    )?;

    let val: serde_json::Value = resp
        .into_json()
        .map_err(|e| format!("Invalid UUID response from admin_upsert_course: {e}"))?;
    let uuid = val
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("Expected UUID string from admin_upsert_course, got: {val}"))?;
    Ok(uuid.to_string())
}

/// Deletes a remote course atomically via `rpc/admin_delete_course`.
pub fn delete_course(auth: &mut AdminAuth, course: &AdminCourse) -> Result<(), String> {
    refresh_if_needed(auth)?;

    let target_id = course
        .remote_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            format!(
                "Course '{}' has no remote_id; nothing to delete on Supabase.",
                course.bundle.slug
            )
        })?;

    let endpoint = format!("{}/rest/v1/rpc/admin_delete_course", auth.base_url());
    let body = serde_json::json!({ "target_id": target_id });
    with_401_retry(
        auth,
        |auth| {
            http_agent()
                .post(&endpoint)
                .set("apikey", auth.api_key())
                .set("Authorization", &format!("Bearer {}", auth.bearer_token()))
                .set("Accept", "application/json")
                .send_json(body.clone())
                .map_err(Box::new)
        },
        |err| match err {
            ureq::Error::Status(404, _) => format!(
                "RPC function admin_delete_course was not found (HTTP 404). Apply {MIGRATION_HINT} in Supabase SQL Editor first."
            ),
            other => format_ureq_error(&format!("Delete course '{}'", course.bundle.slug), other),
        },
    )?;

    Ok(())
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
PLAIN_VAL = hello_world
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
        assert_eq!(
            map.get("PLAIN_VAL").map(String::as_str),
            Some("hello_world")
        );
    }

    #[test]
    fn draft_course_round_trips_json() {
        let draft = AdminCourse::new_draft("my-course".to_string());
        let json = serde_json::to_string(&draft).unwrap();
        let back: AdminCourse = serde_json::from_str(&json).unwrap();
        assert_eq!(draft, back);
    }

    #[test]
    fn build_upsert_payload_matches_rpc_schema() {
        let mut course = AdminCourse::new_draft("rust-cli-101".to_string());
        course.remote_id = Some("11111111-2222-3333-4444-555555555555".to_string());
        course.published = true;
        course.bundle.accent_color = 0x22d3ee;
        course.bundle.runner_kind = RunnerKind::RustGpui;

        let payload = build_upsert_payload(&course);
        assert_eq!(
            payload["id"],
            serde_json::json!("11111111-2222-3333-4444-555555555555")
        );
        assert_eq!(payload["slug"], serde_json::json!("rust-cli-101"));
        assert_eq!(payload["title"], serde_json::json!("New Course"));
        assert_eq!(payload["accent_color"], serde_json::json!("#22d3ee"));
        assert_eq!(payload["runner_kind"], serde_json::json!("rust_gpui"));
        assert_eq!(payload["published"], serde_json::json!(true));
        assert!(payload.get("glossary").is_none());
        assert_eq!(payload["seasons"].as_array().unwrap().len(), 1);
        let ep = &payload["seasons"][0]["episodes"][0];
        assert_eq!(ep["slug"], serde_json::json!("c1l01"));
        assert_eq!(ep["id"], serde_json::json!("c1l01"));
        assert_eq!(ep["number"], serde_json::json!("01"));
        assert_eq!(ep["active_file"], serde_json::json!("src/main.rs"));

        // When remote_id is None, "id" should be omitted.
        course.remote_id = None;
        let payload_no_id = build_upsert_payload(&course);
        assert!(payload_no_id.get("id").is_none());

        course.bundle.runner_kind = RunnerKind::RustWgpu;
        let wgpu_payload = build_upsert_payload(&course);
        assert_eq!(wgpu_payload["runner_kind"], serde_json::json!("rust_wgpu"));
    }

    #[test]
    fn build_upsert_payload_dual_writes_multifile_and_blank_slate() {
        let mut course = AdminCourse::new_draft("multi-file-course".to_string());
        let lesson = &mut course.bundle.chapters[0].lessons[0];
        lesson.active_file = "src/theme.rs".to_string();
        lesson.source = "stale legacy source".to_string();
        lesson.project_files = vec!["stale.rs".to_string()];
        lesson.files = BTreeMap::from([
            (
                "src/main.rs".to_string(),
                "mod theme;\nfn main() {}".to_string(),
            ),
            (
                "src/theme.rs".to_string(),
                "pub const BG: u32 = 0;".to_string(),
            ),
        ]);
        lesson.blank_slate = true;

        let payload = build_upsert_payload(&course);
        let ep = &payload["seasons"][0]["episodes"][0];
        assert_eq!(ep["active_file"], serde_json::json!("src/theme.rs"));
        assert_eq!(ep["source"], serde_json::json!("pub const BG: u32 = 0;"));
        assert_eq!(
            ep["project_files"],
            serde_json::json!(["src/main.rs", "src/theme.rs"])
        );
        assert_eq!(
            ep["files"],
            serde_json::json!({
                "src/main.rs": "mod theme;\nfn main() {}",
                "src/theme.rs": "pub const BG: u32 = 0;"
            })
        );
        assert_eq!(ep["blank_slate"], serde_json::json!(true));
    }

    #[test]
    fn fetch_400_missing_column_points_to_0003_migration() {
        let msg = format_fetch_400_error(
            r#"{"code":"42703","message":"column episodes.files does not exist"}"#,
        );
        assert!(msg.contains("supabase/migrations/0003_multifile_and_blank_slate.sql"));
    }

    #[test]
    fn stored_session_round_trips_and_writes_atomically() {
        let dir = std::env::temp_dir().join(format!(
            "codestep-studio-session-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("session.json");

        let auth = AdminAuth::SupabaseUser {
            base_url: "https://example.supabase.co".to_string(),
            anon_key: "anon-key".to_string(),
            access_token: "access-123".to_string(),
            refresh_token: "refresh-456".to_string(),
            email: "admin@example.com".to_string(),
            expires_at_epoch: 1_900_000_000,
        };
        assert_eq!(auth.label(), "admin@example.com");
        assert!(!auth.is_service_key());

        let stored = StoredSession::from_auth(&auth).expect("should convert SupabaseUser");
        write_session_to_path(&path, &stored).unwrap();
        let reloaded = read_session_from_path(&path).expect("should read session back");
        assert_eq!(stored, reloaded);
        assert_eq!(reloaded.into_auth(), auth);

        let svc = AdminAuth::ServiceKey {
            base_url: "https://example.supabase.co".to_string(),
            service_key: "svc".to_string(),
        };
        assert_eq!(svc.label(), "service_role");
        assert!(svc.is_service_key());
        assert!(StoredSession::from_auth(&svc).is_none());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn debug_redacts_secrets() {
        let auth = AdminAuth::SupabaseUser {
            base_url: "https://example.supabase.co".to_string(),
            anon_key: "anon-key".to_string(),
            access_token: "super-secret-access".to_string(),
            refresh_token: "super-secret-refresh".to_string(),
            email: "admin@example.com".to_string(),
            expires_at_epoch: 1_900_000_000,
        };
        let auth_dbg = format!("{auth:?}");
        assert!(!auth_dbg.contains("super-secret-access"));
        assert!(!auth_dbg.contains("super-secret-refresh"));
        assert!(auth_dbg.contains("[REDACTED]"));

        let stored = StoredSession::from_auth(&auth).unwrap();
        let stored_dbg = format!("{stored:?}");
        assert!(!stored_dbg.contains("super-secret-access"));
        assert!(!stored_dbg.contains("super-secret-refresh"));
        assert!(stored_dbg.contains("[REDACTED]"));

        let svc = AdminAuth::ServiceKey {
            base_url: "https://example.supabase.co".to_string(),
            service_key: "super-secret-service-key".to_string(),
        };
        let svc_dbg = format!("{svc:?}");
        assert!(!svc_dbg.contains("super-secret-service-key"));
        assert!(svc_dbg.contains("[REDACTED]"));
    }
}
