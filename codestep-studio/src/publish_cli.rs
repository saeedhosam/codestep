//! Headless course publishing and remote-wins pulling.
//!
//! ```text
//! codestep-studio --publish [--dry-run] [--force] <course.json>...
//! codestep-studio --pull    [--dry-run] [--workspace <dir>]
//! ```
//!
//! `--publish` is the only write path to Supabase. It reports what the remote row
//! currently contains, refuses to drop remote lessons unless `--force`, and writes
//! restorable pre-image snapshots before touching anything.
//!
//! `--pull` implements the sync model requested for this repo: the remote catalog is
//! authoritative, so every published course overwrites its `courses/<slug>.json`
//! copy verbatim. Each overwritten file is backed up first and nothing is ever
//! deleted, so a pull can add and replace courses but never remove one.

use crate::local_store::{
    courses_dir_for, safe_course_slug, save_local_course, validate_course_all,
};
use crate::supabase_admin::{
    AdminAuth, AdminCourse, build_upsert_payload, env_local_path, save_course,
    try_restore_admin_auth,
};
use codestep::courses::{fetch_catalog, fetch_remote_course};
use codestep::curriculum::CourseBundle;
use codestep::storage::data_dir;
use std::path::{Path, PathBuf};

const HELP: &str = "\
CodeStep Studio — headless course publishing and syncing

USAGE:
    codestep-studio --publish [--dry-run] [--force] <course.json>...
    codestep-studio --pull    [--dry-run] [--workspace <dir>]
    codestep-studio --help

COMMANDS:
    --publish        Validate and upsert explicit course files into Supabase
    --pull           Overwrite courses/<slug>.json from the remote catalog (remote wins)

OPTIONS:
    --dry-run        Report the remote/local delta without writing anything
    --force          Allow a publish that drops lessons which exist only on the remote
    --workspace DIR  Repo root for --pull (defaults to the git toplevel of the cwd)
    -h, --help       Print this help

CREDENTIALS:
    CODESTEP_SUPABASE_URL and CODESTEP_SUPABASE_SERVICE_KEY from the environment or
    .env.local. The key is only sent over HTTPS and only from a .env.local that is
    not group/world-readable.

REMOTE-WINS SYNC:
    `--pull` treats Supabase as the source of truth: local course files are
    overwritten, and the previous contents are copied to
    <data-dir>/backups/pull-<slug>-<timestamp>.json first.
    `--publish` is the only way to change the remote copy.

Without --publish/--pull the GUI launches normally.
";

/// Commands that short-circuit the GUI.
#[derive(Debug)]
enum Command {
    Help,
    Publish {
        paths: Vec<PathBuf>,
        dry_run: bool,
        force: bool,
    },
    Pull {
        workspace: Option<PathBuf>,
        dry_run: bool,
    },
}

/// Returns `None` when the process was launched with no arguments and should start the GUI.
pub fn handle_args() -> Option<Result<(), String>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match parse_args(&args) {
        Ok(None) => None,
        Ok(Some(Command::Help)) => {
            print!("{HELP}");
            Some(Ok(()))
        }
        Ok(Some(Command::Publish {
            paths,
            dry_run,
            force,
        })) => Some(run_publish(&paths, dry_run, force)),
        Ok(Some(Command::Pull { workspace, dry_run })) => {
            Some(run_pull(workspace.as_deref(), dry_run))
        }
        Err(err) => Some(Err(err)),
    }
}

fn parse_args(args: &[String]) -> Result<Option<Command>, String> {
    if args.is_empty() {
        return Ok(None);
    }

    let mut publish = false;
    let mut pull = false;
    let mut dry_run = false;
    let mut force = false;
    let mut workspace: Option<PathBuf> = None;
    let mut paths = Vec::new();
    let mut iter = args.iter();

    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(Some(Command::Help)),
            "--publish" => publish = true,
            "--pull" => pull = true,
            "--dry-run" => dry_run = true,
            "--force" => force = true,
            "--workspace" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "--workspace requires a directory".to_string())?;
                workspace = Some(PathBuf::from(value));
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown flag '{other}'\n\n{HELP}"));
            }
            other => paths.push(PathBuf::from(other)),
        }
    }

    match (publish, pull) {
        (false, false) => Err(format!(
            "no command given; expected --publish or --pull\n\n{HELP}"
        )),
        (true, true) => Err("--publish and --pull are separate commands".to_string()),
        (true, false) => {
            if workspace.is_some() {
                return Err("--workspace only applies to --pull".to_string());
            }
            if paths.is_empty() {
                return Err(format!(
                    "no course files given; pass <course.json>\n\n{HELP}"
                ));
            }
            Ok(Some(Command::Publish {
                paths,
                dry_run,
                force,
            }))
        }
        (false, true) => {
            if !paths.is_empty() {
                return Err("--pull does not take course paths; use --workspace".to_string());
            }
            if force {
                return Err("--force only applies to --publish".to_string());
            }
            Ok(Some(Command::Pull { workspace, dry_run }))
        }
    }
}

fn run_publish(paths: &[PathBuf], dry_run: bool, force: bool) -> Result<(), String> {
    let mut auth = if dry_run { None } else { Some(admin_auth()?) };

    for path in paths {
        publish_file(path, dry_run, force, auth.as_mut())?;
    }
    Ok(())
}

/// Validates the privileged credential surface before any network write.
fn admin_auth() -> Result<AdminAuth, String> {
    #[cfg(unix)]
    if let Some(path) = env_local_path() {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(meta) = std::fs::metadata(&path)
            && meta.permissions().mode() & 0o077 != 0
            && std::fs::read_to_string(&path)
                .map(|raw| raw.contains("CODESTEP_SUPABASE_SERVICE_KEY"))
                .unwrap_or(false)
        {
            return Err(format!(
                "{} contains a service key but is readable by other users.\nRun: chmod 600 {}",
                path.display(),
                path.display()
            ));
        }
    }

    let auth = try_restore_admin_auth().ok_or_else(|| {
        "no Supabase credentials found.\n\
         Set CODESTEP_SUPABASE_URL and CODESTEP_SUPABASE_SERVICE_KEY in the environment or \
         .env.local, or sign in through the studio GUI."
            .to_string()
    })?;
    if !auth.base_url().starts_with("https://") {
        return Err(
            "refusing to send a service key to a non-HTTPS CODESTEP_SUPABASE_URL".to_string(),
        );
    }
    Ok(auth)
}

fn publish_file(
    path: &Path,
    dry_run: bool,
    force: bool,
    auth: Option<&mut AdminAuth>,
) -> Result<(), String> {
    let raw = std::fs::read_to_string(path)
        .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
    let mut course: AdminCourse = serde_json::from_str(&raw)
        .map_err(|e| format!("invalid course JSON in {}: {e}", path.display()))?;
    course.local_file_slug = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .map(String::from);

    let errors = validate_course_all(&course);
    if !errors.is_empty() {
        let mut msg = format!("{} failed validation:", path.display());
        for err in errors {
            msg.push_str("\n  - ");
            msg.push_str(&err);
        }
        return Err(msg);
    }

    let remote = fetch_remote_bundle(&course.bundle.slug)?;
    let delta = compute_delta(remote.as_ref(), &course.bundle);
    print_delta(path, &course.bundle, remote.as_ref(), &delta);

    if dry_run {
        let payload = build_upsert_payload(&course);
        let bytes = serde_json::to_string(&payload)
            .map(|s| s.len())
            .unwrap_or(0);
        println!("DRY RUN — nothing was written ({bytes} byte payload)");
        return Ok(());
    }

    if !delta.dropped.is_empty() && !force {
        let mut msg = format!(
            "refusing to publish '{}': {} remote lesson(s) would be deleted.",
            course.bundle.slug,
            delta.dropped.len()
        );
        for lesson in &delta.dropped {
            msg.push_str(&format!(
                "\n  - ch.{} {} \"{}\"",
                lesson.chapter, lesson.id, lesson.title
            ));
        }
        msg.push_str("\nRe-run with --force if this removal is intentional.");
        return Err(msg);
    }

    let backups = backup_dir()?;
    snapshot_local(path, &course.bundle.slug, &backups)?;
    if let Some(remote) = remote.as_ref() {
        snapshot_remote(remote, &backups)?;
    }

    let Some(auth) = auth else {
        return Err("internal error: missing credentials for a real publish".to_string());
    };
    let remote_id = save_course(auth, &course)?;
    println!(
        "PUBLISHED {} v{} · {} chapters · {} lessons -> {remote_id}",
        course.bundle.slug,
        course.bundle.version,
        course.bundle.chapters.len(),
        course.bundle.total_lessons()
    );
    println!("  snapshot: {}", backups.display());
    Ok(())
}

fn fetch_remote_bundle(slug: &str) -> Result<Option<CourseBundle>, String> {
    match fetch_remote_course(slug) {
        Ok(bundle) => Ok(Some(bundle)),
        Err(err) if err.contains("was not found in the remote catalog") => Ok(None),
        Err(err) => Err(err),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct LessonRef {
    chapter: String,
    id: String,
    title: String,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
struct Delta {
    added: Vec<LessonRef>,
    dropped: Vec<LessonRef>,
}

fn compute_delta(remote: Option<&CourseBundle>, local: &CourseBundle) -> Delta {
    let mut delta = Delta::default();
    let Some(remote) = remote else {
        return delta;
    };

    let local_ids: std::collections::HashSet<&str> = local
        .chapters
        .iter()
        .flat_map(|chapter| chapter.lessons.iter().map(|lesson| lesson.id.as_str()))
        .collect();
    let remote_ids: std::collections::HashSet<&str> = remote
        .chapters
        .iter()
        .flat_map(|chapter| chapter.lessons.iter().map(|lesson| lesson.id.as_str()))
        .collect();

    for chapter in &remote.chapters {
        for lesson in &chapter.lessons {
            if !local_ids.contains(lesson.id.as_str()) {
                delta.dropped.push(LessonRef {
                    chapter: chapter.number.clone(),
                    id: lesson.id.clone(),
                    title: lesson.title.clone(),
                });
            }
        }
    }
    for chapter in &local.chapters {
        for lesson in &chapter.lessons {
            if !remote_ids.contains(lesson.id.as_str()) {
                delta.added.push(LessonRef {
                    chapter: chapter.number.clone(),
                    id: lesson.id.clone(),
                    title: lesson.title.clone(),
                });
            }
        }
    }
    delta
}

fn print_delta(path: &Path, local: &CourseBundle, remote: Option<&CourseBundle>, delta: &Delta) {
    println!("{} — {}", path.display(), local.slug);
    match remote {
        Some(remote) => println!(
            "  remote: v{} · {} chapters · {} lessons",
            remote.version,
            remote.chapters.len(),
            remote.total_lessons()
        ),
        None => println!("  remote: (no existing course)"),
    }
    println!(
        "  local:  v{} · {} chapters · {} lessons",
        local.version,
        local.chapters.len(),
        local.total_lessons()
    );
    if !delta.dropped.is_empty() {
        println!("  drops {} remote lesson(s):", delta.dropped.len());
        for lesson in &delta.dropped {
            println!(
                "    - ch.{} {} \"{}\"",
                lesson.chapter, lesson.id, lesson.title
            );
        }
    }
    if !delta.added.is_empty() {
        println!("  adds {} lesson(s):", delta.added.len());
        for lesson in &delta.added {
            println!(
                "    + ch.{} {} \"{}\"",
                lesson.chapter, lesson.id, lesson.title
            );
        }
    }
    if delta.added.is_empty() && delta.dropped.is_empty() {
        println!("  no lesson-set changes");
    }
}

fn backup_dir() -> Result<PathBuf, String> {
    let dir = data_dir()
        .unwrap_or_else(|| PathBuf::from(".codestep-backups"))
        .join("backups");
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("failed to create backup dir {}: {e}", dir.display()))?;
    Ok(dir)
}

fn timestamp() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

fn snapshot_local(path: &Path, slug: &str, backup_dir: &Path) -> Result<(), String> {
    let target = backup_dir.join(format!("{slug}-{}-local.json", timestamp()));
    std::fs::copy(path, &target)
        .map_err(|e| format!("failed to snapshot {}: {e}", path.display()))?;
    Ok(())
}

fn snapshot_remote(remote: &CourseBundle, backup_dir: &Path) -> Result<(), String> {
    let snapshot = AdminCourse::from_bundle(remote.clone(), true);
    let json = serde_json::to_string_pretty(&snapshot)
        .map_err(|e| format!("failed to serialize remote snapshot: {e}"))?;
    let target = backup_dir.join(format!("{}-{}-remote.json", remote.slug, timestamp()));
    std::fs::write(&target, json)
        .map_err(|e| format!("failed to write {}: {e}", target.display()))?;
    Ok(())
}

fn run_pull(workspace: Option<&Path>, dry_run: bool) -> Result<(), String> {
    let workspace = match workspace {
        Some(dir) => {
            if !dir.is_dir() {
                return Err(format!("--workspace {} is not a directory", dir.display()));
            }
            dir.to_path_buf()
        }
        None => git_toplevel()?,
    };
    let courses_dir = courses_dir_for(&workspace);

    let catalog = fetch_catalog()?;
    if catalog.is_empty() {
        return Err(
            "the remote catalog returned no published courses; refusing to sync from an empty result"
                .to_string(),
        );
    }

    let mut replaced = 0usize;
    let mut created = 0usize;
    for summary in &catalog {
        let bundle = fetch_remote_course(&summary.slug)?;
        let target = courses_dir.join(format!("{}.json", safe_course_slug(&bundle.slug)));
        let existed = target.is_file();

        if dry_run {
            println!(
                "would {} {} (remote v{} · {} lessons)",
                if existed { "overwrite" } else { "create" },
                target.display(),
                bundle.version,
                bundle.total_lessons()
            );
            continue;
        }

        if existed {
            let dir = backup_dir()?;
            let backup = dir.join(format!("pull-{}-{}.json", bundle.slug, timestamp()));
            std::fs::copy(&target, &backup)
                .map_err(|e| format!("failed to back up {}: {e}", target.display()))?;
            println!("backup: {}", backup.display());
        }

        let course = AdminCourse::from_bundle(bundle, true);
        let written = save_local_course(&workspace, &course)?;
        if existed {
            replaced += 1;
        } else {
            created += 1;
        }
        println!("pulled {} -> {}", course.bundle.slug, written.display());
    }

    if dry_run {
        println!(
            "DRY RUN — nothing was written ({} remote course(s))",
            catalog.len()
        );
    } else {
        println!("PULL COMPLETE — {replaced} overwritten, {created} created, 0 deleted");
    }
    Ok(())
}

fn git_toplevel() -> Result<PathBuf, String> {
    let output = std::process::Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .map_err(|e| format!("failed to run git: {e}"))?;
    if !output.status.success() {
        return Err("not inside a git repository; pass --workspace <repo-root>".to_string());
    }
    let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if path.is_empty() {
        return Err("git returned an empty workspace root".to_string());
    }
    Ok(PathBuf::from(path))
}

#[cfg(test)]
mod tests {
    use super::{Command, Delta, LessonRef, compute_delta, parse_args};
    use codestep::curriculum::{ChapterData, CourseBundle, LessonData};
    use std::collections::BTreeMap;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    fn bundle(version: u32, lessons: &[(&str, &str)]) -> CourseBundle {
        CourseBundle {
            slug: "demo".to_string(),
            title: "Demo".to_string(),
            tagline: String::new(),
            description: String::new(),
            language: "Rust".to_string(),
            difficulty: "Beginner".to_string(),
            accent_color: 0x22d3ee,
            version,
            runner_kind: codestep::curriculum::RunnerKind::RustCli,
            runner_config: Default::default(),
            chapters: vec![ChapterData {
                number: "01".to_string(),
                title: "One".to_string(),
                lessons: lessons
                    .iter()
                    .map(|(id, title)| LessonData {
                        id: (*id).to_string(),
                        number: "01".to_string(),
                        title: (*title).to_string(),
                        subtitle: String::new(),
                        active_file: "src/main.rs".to_string(),
                        project_files: Vec::new(),
                        lore: String::new(),
                        source: String::new(),
                        files: BTreeMap::new(),
                        blank_slate: true,
                    })
                    .collect(),
            }],
        }
    }

    #[test]
    fn no_args_launches_gui() {
        assert!(parse_args(&[]).unwrap().is_none());
    }

    #[test]
    fn help_is_recognized_from_any_position() {
        assert!(matches!(
            parse_args(&args(&["--publish", "a.json", "--help"])).unwrap(),
            Some(Command::Help)
        ));
    }

    #[test]
    fn publish_requires_an_explicit_path() {
        let err = parse_args(&args(&["--publish"])).unwrap_err();
        assert!(err.contains("no course files given"));
    }

    #[test]
    fn all_is_no_longer_accepted() {
        let err = parse_args(&args(&["--publish", "--all"])).unwrap_err();
        assert!(err.contains("unknown flag '--all'"));
    }

    #[test]
    fn publish_parses_dry_run_force_and_paths() {
        match parse_args(&args(&[
            "--publish",
            "--dry-run",
            "--force",
            "courses/a.json",
        ]))
        .unwrap()
        {
            Some(Command::Publish {
                paths,
                dry_run,
                force,
            }) => {
                assert!(dry_run);
                assert!(force);
                assert_eq!(paths.len(), 1);
            }
            _ => panic!("expected publish command"),
        }
    }

    #[test]
    fn pull_parses_workspace_and_rejects_paths() {
        match parse_args(&args(&["--pull", "--workspace", "/tmp/repo"])).unwrap() {
            Some(Command::Pull { workspace, dry_run }) => {
                assert_eq!(workspace.unwrap().to_string_lossy(), "/tmp/repo");
                assert!(!dry_run);
            }
            _ => panic!("expected pull command"),
        }
        assert!(parse_args(&args(&["--pull", "courses/a.json"])).is_err());
    }

    #[test]
    fn publish_and_pull_are_mutually_exclusive() {
        let err = parse_args(&args(&["--publish", "--pull"])).unwrap_err();
        assert!(err.contains("separate commands"));
    }

    #[test]
    fn unknown_flags_are_rejected() {
        let err = parse_args(&args(&["--nope"])).unwrap_err();
        assert!(err.contains("unknown flag"));
    }

    #[test]
    fn delta_reports_dropped_and_added_lessons() {
        let remote = bundle(1, &[("a", "A"), ("b", "B")]);
        let local = bundle(2, &[("a", "A"), ("c", "C")]);
        let delta = compute_delta(Some(&remote), &local);
        assert_eq!(
            delta.dropped,
            vec![LessonRef {
                chapter: "01".to_string(),
                id: "b".to_string(),
                title: "B".to_string(),
            }]
        );
        assert_eq!(
            delta.added,
            vec![LessonRef {
                chapter: "01".to_string(),
                id: "c".to_string(),
                title: "C".to_string(),
            }]
        );
    }

    #[test]
    fn delta_is_empty_for_first_publish() {
        let local = bundle(2, &[("a", "A")]);
        assert_eq!(compute_delta(None, &local), Delta::default());
    }
}
