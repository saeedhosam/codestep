use crate::CodeStepApp;
use codestep::{
    courses::LINE_LEDGER_SLUG, curriculum::CourseBundle, sandbox::effective_cargo_toml,
};
use gpui::{AppContext as _, Context, PathPromptOptions, Window, px};
use gpui_component::{
    Disableable as _, Sizable as _, WindowExt as _, button::Button, notification::Notification,
};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

const FINAL_LESSON: &str = "line-ledger-finish";

fn write_project(
    parent: &Path,
    course: &CourseBundle,
    files: &BTreeMap<String, String>,
) -> Result<PathBuf, String> {
    let manifest = effective_cargo_toml(&course.slug, course.runner_kind, &course.runner_config)
        .ok_or("This project has no Cargo manifest.")?;
    let folder = tempfile::Builder::new()
        .prefix("line-ledger-")
        .tempdir_in(parent)
        .map_err(|err| format!("Could not create the project folder: {err}"))?;
    course_validate::sync_sandbox_files(
        folder.path(),
        &manifest,
        &course.runner_config.extra_files,
        files,
    )?;
    Ok(folder.keep())
}

impl CodeStepApp {
    pub(crate) fn is_export_lesson(&self) -> bool {
        self.active_course().slug == LINE_LEDGER_SLUG
            && self.current_lesson().id == FINAL_LESSON
            && !self.challenge_is_open()
    }

    pub(crate) fn render_export_button(&self, cx: &mut Context<Self>) -> Button {
        let (_, _, errors, _, done) = self.stats();
        Button::new("export-line-ledger")
            .rounded(px(0.0))
            .small()
            .outline()
            .label("Export project")
            .disabled(!done || errors > 0)
            .tooltip("Finish the lesson to export its Cargo project")
            .on_click(cx.listener(|this, _, window, cx| this.export_project(window, cx)))
    }

    fn export_project(&self, window: &Window, cx: &mut Context<Self>) {
        let (_, _, errors, _, done) = self.stats();
        if !self.is_export_lesson() || !done || errors > 0 {
            return;
        }
        let course = self.active_course().clone();
        let files = self.assemble_lesson_files();
        let selection = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Choose a folder for the Cargo project".into()),
        });
        cx.spawn_in(window, async move |_, cx| {
            let result = match selection.await {
                Ok(Ok(Some(paths))) => {
                    let Some(parent) = paths.into_iter().next() else {
                        return;
                    };
                    cx.background_spawn(async move { write_project(&parent, &course, &files) })
                        .await
                }
                Ok(Ok(None)) => return,
                Ok(Err(err)) => Err(format!("Could not open the folder picker: {err}")),
                Err(_) => return,
            };
            let _ = cx.update(|window, cx| match result {
                Ok(path) => {
                    window.push_notification(
                        Notification::success(format!(
                            "Exported Cargo project to {}",
                            path.display()
                        )),
                        cx,
                    );
                    cx.reveal_path(&path);
                }
                Err(error) => window.push_notification(Notification::error(error), cx),
            });
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use codestep::{courses::bundled_course, syntax::strip_source_annotations};
    use std::{fs, process::Command};

    #[test]
    fn exported_line_ledger_project_runs_and_tests_offline() {
        let course = bundled_course(LINE_LEDGER_SLUG).unwrap();
        let lesson = course.chapters[0].lessons.last().unwrap();
        assert_eq!(lesson.id, FINAL_LESSON);
        let files = lesson
            .resolved_files()
            .into_iter()
            .map(|(path, source)| (path, strip_source_annotations(&source)))
            .collect();
        let destination = tempfile::tempdir().unwrap();
        let project = write_project(destination.path(), &course, &files).unwrap();
        assert_eq!(
            fs::read_to_string(project.join("src/main.rs")).unwrap(),
            files["src/main.rs"]
        );
        assert_ne!(
            project,
            write_project(destination.path(), &course, &files).unwrap()
        );
        for args in [
            &["run", "--offline", "--quiet", "--", "supplies.txt"][..],
            &["test", "--offline", "--quiet"][..],
        ] {
            let output = Command::new("cargo")
                .args(args)
                .current_dir(&project)
                .env("CARGO_TARGET_DIR", project.join("target"))
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
            if args[0] == "run" {
                assert!(String::from_utf8_lossy(&output.stdout).contains("3 entries, 10 units"));
            }
        }
    }
}
