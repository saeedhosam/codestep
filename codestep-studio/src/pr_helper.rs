use crate::local_store::{safe_course_slug, save_local_course, validate_course};
use crate::supabase_admin::AdminCourse;
use std::path::{Path, PathBuf};
use std::process::Command;

const REPO_COMPARE_BASE: &str = "https://github.com/saeedhosam/codestep/compare/main...";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf()
}

/// Checks whether the GitHub CLI (`gh`) is installed and authenticated.
pub fn detect_gh_cli() -> bool {
    Command::new("gh")
        .args(["auth", "status"])
        .output()
        .is_ok_and(|o| o.status.success())
}

fn shell_single_quote(s: &str) -> String {
    let cleaned = s.replace(['\r', '\n'], " ");
    format!("'{}'", cleaned.replace('\'', "'\\''"))
}

/// Returns copyable shell-safe Git commands + GitHub Compare URL for contributors without `gh` CLI.
pub fn manual_pr_instructions(slug: &str, title: &str) -> String {
    let safe = safe_course_slug(slug).unwrap_or_else(|_| "course-update".to_string());
    let branch = format!("course/{safe}");
    let msg = shell_single_quote(&format!("content({safe}): update {}", title.trim()));
    format!(
        "git checkout -b {branch}\n\
         git add -- courses/{safe}.json\n\
         git commit -m {msg}\n\
         git push -u origin {branch}\n\n\
         Then open a Pull Request at:\n\
         {REPO_COMPARE_BASE}{branch}?expand=1"
    )
}

/// Validates and saves `courses/<slug>.json`, switches to (or creates from `main`) branch
/// `course/<slug>`, commits the course JSON, pushes to `origin`, and opens or updates a PR via `gh`.
pub fn create_course_pr(course: &AdminCourse) -> Result<String, String> {
    validate_course(course)?;
    let safe_slug = safe_course_slug(&course.bundle.slug)?;
    let rel_path = format!("courses/{safe_slug}.json");
    let branch = format!("course/{safe_slug}");
    let root = repo_root();

    // Ensure git is available and repo is a git worktree.
    let status_out = Command::new("git")
        .current_dir(&root)
        .args(["rev-parse", "--is-inside-work-tree"])
        .output()
        .map_err(|e| format!("Failed to run git: {e}"))?;
    if !status_out.status.success() {
        let file_path = save_local_course(course)?;
        return Err(format!(
            "Saved {}, but this directory is not a Git repository.",
            file_path.display()
        ));
    }

    // Switch to existing `course/<safe_slug>` branch (preserving prior commits),
    // or create a fresh one from `main` if available.
    let branch_exists = Command::new("git")
        .current_dir(&root)
        .args([
            "show-ref",
            "--verify",
            "--quiet",
            &format!("refs/heads/{branch}"),
        ])
        .status()
        .is_ok_and(|s| s.success());

    let checkout = if branch_exists {
        Command::new("git")
            .current_dir(&root)
            .args(["checkout", &branch])
            .output()
    } else {
        let has_main = Command::new("git")
            .current_dir(&root)
            .args(["show-ref", "--verify", "--quiet", "refs/heads/main"])
            .status()
            .is_ok_and(|s| s.success());
        if has_main {
            Command::new("git")
                .current_dir(&root)
                .args(["checkout", "-b", &branch, "main"])
                .output()
        } else {
            Command::new("git")
                .current_dir(&root)
                .args(["checkout", "-b", &branch])
                .output()
        }
    }
    .map_err(|e| format!("Failed to switch branch: {e}"))?;

    if !checkout.status.success() {
        return Err(format!(
            "git checkout {branch} failed (commit or stash local changes first): {}",
            String::from_utf8_lossy(&checkout.stderr)
        ));
    }

    // Save the course JSON on the target branch.
    let _file_path = save_local_course(course)?;

    // Stage this course file (and any tracked old slug file if renamed).
    let mut stage_paths = vec![rel_path.clone()];
    if let Some(old_slug) = &course.local_file_slug
        && let Ok(old_safe) = safe_course_slug(old_slug)
        && old_safe != safe_slug
    {
        let old_rel = format!("courses/{old_safe}.json");
        let is_tracked = Command::new("git")
            .current_dir(&root)
            .args(["ls-files", "--error-unmatch", "--", &old_rel])
            .status()
            .is_ok_and(|s| s.success());
        if is_tracked {
            stage_paths.push(old_rel);
        }
    }

    let mut add_cmd = Command::new("git");
    add_cmd.current_dir(&root).args(["add", "-A", "--"]);
    for p in &stage_paths {
        add_cmd.arg(p);
    }
    let add = add_cmd
        .output()
        .map_err(|e| format!("Failed to stage {rel_path}: {e}"))?;
    if !add.status.success() {
        return Err(format!(
            "git add failed: {}",
            String::from_utf8_lossy(&add.stderr)
        ));
    }

    // Commit if there are staged changes for this course.
    let mut diff_cmd = Command::new("git");
    diff_cmd
        .current_dir(&root)
        .args(["diff", "--cached", "--quiet", "--"]);
    for p in &stage_paths {
        diff_cmd.arg(p);
    }
    let diff_cached = diff_cmd
        .status()
        .map_err(|e| format!("Failed to check staged diff: {e}"))?;
    if !diff_cached.success() {
        let commit_msg = format!(
            "content({safe_slug}): update {}",
            course.bundle.title.trim()
        );
        let mut commit_cmd = Command::new("git");
        commit_cmd
            .current_dir(&root)
            .args(["commit", "-m", &commit_msg, "--"]);
        for p in &stage_paths {
            commit_cmd.arg(p);
        }
        let commit = commit_cmd
            .output()
            .map_err(|e| format!("Failed to commit: {e}"))?;
        if !commit.status.success() {
            return Err(format!(
                "git commit failed: {}",
                String::from_utf8_lossy(&commit.stderr)
            ));
        }
    }

    // Push branch to origin.
    let push = Command::new("git")
        .current_dir(&root)
        .args(["push", "-u", "origin", &branch])
        .output()
        .map_err(|e| format!("Failed to push branch: {e}"))?;
    if !push.status.success() {
        return Err(format!(
            "git push failed (fork the repo and set origin to your fork first): {}",
            String::from_utf8_lossy(&push.stderr)
        ));
    }

    // If an OPEN PR already exists for this branch, return its URL cleanly.
    if let Ok(existing) = Command::new("gh")
        .current_dir(&root)
        .args([
            "pr",
            "view",
            &branch,
            "--json",
            "url,state",
            "-q",
            "select(.state == \"OPEN\") | .url",
        ])
        .output()
        && existing.status.success()
    {
        let url = String::from_utf8_lossy(&existing.stdout).trim().to_string();
        if !url.is_empty() {
            return Ok(url);
        }
    }

    // Otherwise create a new PR with `gh pr create`.
    let pr_title = format!("content({safe_slug}): {}", course.bundle.title.trim());
    let pr_body = format!(
        "## Course Submission\n\n\
         - **Course:** {} (`{}`)\n\
         - **Language:** {} · **Difficulty:** {}\n\
         - **Seasons:** {} · **Episodes:** {}\n\
         - **File:** `{}`\n\n\
         Submitted via CodeStep Studio Contributor Mode.",
        course.bundle.title,
        safe_slug,
        course.bundle.language,
        course.bundle.difficulty,
        course.bundle.seasons.len(),
        course.bundle.total_episodes(),
        rel_path
    );
    let pr = Command::new("gh")
        .current_dir(&root)
        .args(["pr", "create", "--title", &pr_title, "--body", &pr_body])
        .output()
        .map_err(|e| format!("Failed to run gh pr create: {e}"))?;
    if !pr.status.success() {
        return Err(format!(
            "gh pr create failed: {}",
            String::from_utf8_lossy(&pr.stderr)
        ));
    }

    Ok(String::from_utf8_lossy(&pr.stdout).trim().to_string())
}
