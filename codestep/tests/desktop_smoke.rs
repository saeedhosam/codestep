#![cfg(feature = "desktop-smoke")]

use std::{
    io::{Read, Seek, SeekFrom},
    process::Command,
    thread,
    time::{Duration, Instant},
};

/// Use files rather than pipes so even verbose output cannot block the child
/// and a stuck descendant holding an inherited stream cannot block collection.
fn run_with_timeout(command: &mut Command, timeout: Duration) -> (bool, String, String) {
    let mut stdout = tempfile::tempfile().unwrap();
    let mut stderr = tempfile::tempfile().unwrap();
    let mut child = command
        .stdout(stdout.try_clone().unwrap())
        .stderr(stderr.try_clone().unwrap())
        .spawn()
        .unwrap();
    let start = Instant::now();
    let (success, reason) = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break (status.success(), status.to_string());
        }
        if start.elapsed() >= timeout {
            let _ = child.kill();
            let _ = child.wait();
            break (false, format!("timed out after {timeout:?}"));
        }
        thread::sleep(Duration::from_millis(50));
    };

    let mut out = Vec::new();
    stdout.seek(SeekFrom::Start(0)).unwrap();
    stdout.read_to_end(&mut out).unwrap();
    let mut err = Vec::new();
    stderr.seek(SeekFrom::Start(0)).unwrap();
    stderr.read_to_end(&mut err).unwrap();
    (
        success,
        String::from_utf8_lossy(&out).into_owned(),
        format!("{reason}\n{}", String::from_utf8_lossy(&err)),
    )
}

#[test]
fn desktop_lesson_and_challenge_survive_restart() {
    let data = tempfile::tempdir().unwrap();
    for mode in ["run", "resume"] {
        let (success, stdout, stderr) = run_with_timeout(
            Command::new(env!("CARGO_BIN_EXE_codestep"))
                .args(["--desktop-smoke", mode])
                .env("CODESTEP_SMOKE_DATA_DIR", data.path())
                .env_remove("CODESTEP_OPEN_COURSE"),
            Duration::from_secs(90),
        );
        assert!(
            success && stdout.contains(&format!("CodeStep desktop smoke {mode} passed")),
            "{mode}:\n{stdout}\n{stderr}",
        );
    }
}

#[test]
fn smoke_watchdog_stops_stalled_subprocess() {
    if std::env::var_os("CODESTEP_TEST_SMOKE_STALL").is_some() {
        thread::sleep(Duration::from_secs(10));
        return;
    }
    let (success, _, stderr) = run_with_timeout(
        Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "smoke_watchdog_stops_stalled_subprocess"])
            .env("CODESTEP_TEST_SMOKE_STALL", "1"),
        Duration::from_millis(200),
    );
    assert!(!success && stderr.contains("timed out"), "{stderr}");
}
