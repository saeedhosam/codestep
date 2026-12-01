use crate::local_store::{safe_course_slug, save_local_course, validate_course};
use crate::supabase_admin::AdminCourse;
use std::path::{Path, PathBuf};
use std::process::Command;

const REPO_HTTPS_URL: &str = "https://github.com/saeedhosam/codestep";
const REPO_COMPARE_BASE: &str = "https://github.com/saeedhosam/codestep/compare/main...";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrOutcome {
    pub url: String,
    pub branch: String,
    pub file_path: PathBuf,
    pub updated_existing: bool,
}

/// Checks whether `workspace_root` is inside a Git working tree.
pub fn is_git_repo(workspace_root: &Path) -> bool {
    Command::new("git")
        .current_dir(workspace_root)
        .args(["rev-parse", "--is-inside-work-tree"])
        .output()
        .is_ok_and(|o| o.status.success())
}

/// Checks whether the GitHub CLI (`gh`) is installed and authenticated.
pub fn detect_gh_cli() -> bool {
    Command::new("gh")
        .args(["auth", "status"])
        .output()
        .is_ok_and(|o| o.status.success())
}

/// Validates and builds the contributor branch name (`course/<safe_slug>`).
pub fn branch_name_for_slug(slug: &str) -> Result<String, String> {
    let safe = safe_course_slug(slug);
    if safe.is_empty() {
        return Err(format!(
            "Course slug '{slug}' is empty or contains no valid characters for a Git branch."
        ));
    }
    if safe.starts_with('-') || safe.starts_with('.') || safe.contains("..") {
        return Err(format!(
            "Course slug '{slug}' is not a safe Git branch suffix."
        ));
    }
    Ok(format!("course/{safe}"))
}

fn shell_single_quote(s: &str) -> String {
    let cleaned = s.replace(['\r', '\n'], " ");
    format!("'{}'", cleaned.replace('\'', "'\\''"))
}

/// Returns copyable PR instructions tailored to whether `workspace_root` is a Git repository.
pub fn manual_pr_instructions(workspace_root: &Path, slug: &str, title: &str) -> String {
    let safe = {
        let s = safe_course_slug(slug);
        if s.is_empty() {
            "course-update".to_string()
        } else {
            s
        }
    };
    let branch = format!("course/{safe}");
    let msg = shell_single_quote(&format!("content({safe}): update {}", title.trim()));

    if is_git_repo(workspace_root) {
        format!(
            "git checkout -b {branch}\n\
             git add -- courses/{safe}.json\n\
             git commit -m {msg}\n\
             git push -u origin {branch}\n\n\
             Then open a Pull Request at:\n\
             {REPO_COMPARE_BASE}{branch}?expand=1"
        )
    } else {
        format!(
            "This workspace ({}) is not a Git checkout.\n\n\
             Option 1 — Git CLI:\n\
             1. Export `{safe}.json` using Export JSON.\n\
             2. Fork and clone {REPO_HTTPS_URL}\n\
             3. Copy `{safe}.json` into `courses/{safe}.json`\n\
             4. Run:\n\
                git checkout -b {branch}\n\
                git add -- courses/{safe}.json\n\
                git commit -m {msg}\n\
                git push -u origin {branch}\n\
             5. Open a Pull Request at {REPO_COMPARE_BASE}{branch}?expand=1\n\n\
             Option 2 — GitHub Web UI:\n\
             Export `{safe}.json` and upload it to `courses/` on your fork at {REPO_HTTPS_URL}, then click \"Contribute -> Open pull request\".",
            workspace_root.display()
        )
    }
}

/// Validates and saves `courses/<slug>.json`, switches to (or creates from `main`) branch
/// `course/<slug>`, commits the course JSON, pushes to `origin`, and opens or updates a PR via `gh`.
pub fn create_course_pr(workspace_root: &Path, course: &AdminCourse) -> Result<PrOutcome, String> {
    validate_course(course)?;
    let branch = branch_name_for_slug(&course.bundle.slug)?;
    let safe_slug = safe_course_slug(&course.bundle.slug);
    let rel_path = format!("courses/{safe_slug}.json");

    if !is_git_repo(workspace_root) {
        let file_path = save_local_course(workspace_root, course)?;
        return Err(format!(
            "Saved {}, but {} is not a Git repository. Export the JSON or point Studio to a Git clone to open a PR automatically.",
            file_path.display(),
            workspace_root.display()
        ));
    }

    // Switch to existing `course/<safe_slug>` branch (preserving prior commits),
    // or create a fresh one from `main` if available.
    let branch_exists = Command::new("git")
        .current_dir(workspace_root)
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
            .current_dir(workspace_root)
            .args(["checkout", &branch])
            .output()
    } else {
        let has_main = Command::new("git")
            .current_dir(workspace_root)
            .args(["show-ref", "--verify", "--quiet", "refs/heads/main"])
            .status()
            .is_ok_and(|s| s.success());
        if has_main {
            Command::new("git")
                .current_dir(workspace_root)
                .args(["checkout", "-b", &branch, "main"])
                .output()
        } else {
            Command::new("git")
                .current_dir(workspace_root)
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
    let file_path = save_local_course(workspace_root, course)?;

    // Stage this course file (and any tracked old slug file if renamed).
    let mut stage_paths = vec![rel_path.clone()];
    if let Some(old_slug) = &course.local_file_slug {
        let old_safe = safe_course_slug(old_slug);
        if !old_safe.is_empty() && old_safe != safe_slug {
            let old_rel = format!("courses/{old_safe}.json");
            let is_tracked = Command::new("git")
                .current_dir(workspace_root)
                .args(["ls-files", "--error-unmatch", "--", &old_rel])
                .status()
                .is_ok_and(|s| s.success());
            if is_tracked {
                stage_paths.push(old_rel);
            }
        }
    }

    let mut add_cmd = Command::new("git");
    add_cmd
        .current_dir(workspace_root)
        .args(["add", "-A", "--"]);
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
        .current_dir(workspace_root)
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
            .current_dir(workspace_root)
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
        .current_dir(workspace_root)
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
        .current_dir(workspace_root)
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
            return Ok(PrOutcome {
                url,
                branch,
                file_path,
                updated_existing: true,
            });
        }
    }

    // Otherwise create a new PR with `gh pr create`.
    let pr_title = format!("content({safe_slug}): {}", course.bundle.title.trim());
    let pr_body = format!(
        "## Course Submission\n\n\
         - **Course:** {} (`{}`)\n\
         - **Language:** {} · **Difficulty:** {}\n\
         - **Chapters:** {} · **Lessons:** {}\n\
         - **File:** `{}`\n\n\
         Submitted via CodeStep Studio.",
        course.bundle.title,
        safe_slug,
        course.bundle.language,
        course.bundle.difficulty,
        course.bundle.chapters.len(),
        course.bundle.total_lessons(),
        rel_path
    );
    let pr = Command::new("gh")
        .current_dir(workspace_root)
        .args(["pr", "create", "--title", &pr_title, "--body", &pr_body])
        .output()
        .map_err(|e| format!("Failed to run gh pr create: {e}"))?;
    if !pr.status.success() {
        return Err(format!(
            "gh pr create failed: {}",
            String::from_utf8_lossy(&pr.stderr)
        ));
    }

    Ok(PrOutcome {
        url: String::from_utf8_lossy(&pr.stdout).trim().to_string(),
        branch,
        file_path,
        updated_existing: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn branch_name_for_slug_validates_and_formats() {
        assert_eq!(
            branch_name_for_slug("rust-the-book").unwrap(),
            "course/rust-the-book"
        );
        assert!(branch_name_for_slug("").is_err());
        assert!(branch_name_for_slug("///").is_err());
        assert!(branch_name_for_slug("-leading-dash").is_err());
    }

    #[test]
    fn manual_pr_instructions_adapts_to_non_git_workspace() {
        let dir =
            std::env::temp_dir().join(format!("codestep-studio-pr-nongit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        assert!(!is_git_repo(&dir));
        let instructions = manual_pr_instructions(&dir, "my-course", "My Course");
        assert!(instructions.contains("not a Git checkout"));
        assert!(instructions.contains("Export `my-course.json`"));
        assert!(instructions.contains("course/my-course"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn manual_pr_instructions_for_git_repo_includes_git_commands() {
        // Current repo workspace is a git repo.
        let cwd = std::env::current_dir().unwrap();
        if is_git_repo(&cwd) {
            let instructions = manual_pr_instructions(&cwd, "my-course", "My's Course");
            assert!(instructions.contains("git checkout -b course/my-course"));
            assert!(instructions.contains("git add -- courses/my-course.json"));
            assert!(instructions.contains("git push -u origin course/my-course"));
            assert!(!instructions.contains("not a Git checkout"));
        }
    }
}
