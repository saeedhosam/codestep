#![cfg(feature = "desktop-smoke")]

use std::process::Command;

#[test]
fn desktop_lesson_and_challenge_survive_restart() {
    let data = tempfile::tempdir().unwrap();
    for mode in ["run", "resume"] {
        let output = Command::new(env!("CARGO_BIN_EXE_codestep"))
            .args(["--desktop-smoke", mode])
            .env("CODESTEP_SMOKE_DATA_DIR", data.path())
            .env_remove("CODESTEP_OPEN_COURSE")
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            output.status.success()
                && stdout.contains(&format!("CodeStep desktop smoke {mode} passed")),
            "{mode}: {}\n{stdout}\n{stderr}",
            output.status,
        );
    }
}
