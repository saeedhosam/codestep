//! Short-lived, native pseudo-terminal for a CLI lesson. The GUI never runs
//! an unrestricted shell here; Cargo and the lesson executable own the PTY.
use super::{RunTermination, SandboxError, kill_process_tree};
use portable_pty::{CommandBuilder, PtySize, native_pty_system};
use std::io::{Read as _, Write as _};
use std::process::Command;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
    mpsc::{Receiver, SyncSender, sync_channel},
};
use std::time::{Duration, Instant};

const SCROLLBACK_LINES: usize = 600;

enum Input {
    Bytes(Vec<u8>),
    Resize(PtySize),
}

#[derive(Clone)]
pub struct LessonTerminal {
    input: SyncSender<Input>,
    pending: Arc<Mutex<Receiver<Input>>>,
    display: Arc<Mutex<Display>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TerminalCursor {
    pub row: usize,
    pub column: u16,
}

pub struct TerminalSnapshot {
    pub revision: u64,
    pub output: String,
    pub cursor: Option<TerminalCursor>,
}

struct Display {
    parser: vt100::Parser,
    revision: u64,
    size: PtySize,
}

impl LessonTerminal {
    pub fn new(rows: u16, cols: u16) -> Self {
        let (input, pending) = sync_channel(96);
        Self {
            input,
            pending: Arc::new(Mutex::new(pending)),
            display: Arc::new(Mutex::new(Display {
                parser: vt100::Parser::new(rows, cols, SCROLLBACK_LINES),
                revision: 0,
                size: PtySize {
                    rows,
                    cols,
                    pixel_width: 0,
                    pixel_height: 0,
                },
            })),
        }
    }

    pub fn write(&self, bytes: Vec<u8>) {
        if !bytes.is_empty() {
            let _ = self.input.try_send(Input::Bytes(bytes));
        }
    }

    pub fn resize(&self, rows: u16, cols: u16) {
        let _ = self.input.try_send(Input::Resize(PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        }));
    }

    pub fn snapshot_since(&self, revision: u64) -> Option<TerminalSnapshot> {
        let mut display = self.display.lock().ok()?;
        (display.revision != revision).then(|| {
            let revision = display.revision;
            let (output, cursor) = transcript(display.parser.screen_mut());
            TerminalSnapshot {
                revision,
                output,
                cursor,
            }
        })
    }

    fn clear_attempt(&self) {
        if let Ok(mut d) = self.display.lock() {
            d.parser = vt100::Parser::new(d.size.rows, d.size.cols, SCROLLBACK_LINES);
            d.revision = d.revision.wrapping_add(1);
        }
    }
}

// The vt100 viewport includes a slice of scrollback. Walk it from oldest to
// newest in page-sized steps, without duplicating rows where pages overlap.
fn transcript(screen: &mut vt100::Screen) -> (String, Option<TerminalCursor>) {
    let (rows, cols) = screen.size();
    screen.set_scrollback(usize::MAX);
    let mut back = screen.scrollback();
    let history_len = back;
    let mut lines = Vec::new();
    while back > 0 {
        let step = back.min(usize::from(rows));
        lines.extend(screen.rows(0, cols).take(step));
        back -= step;
        screen.set_scrollback(back);
    }
    let (row, column) = screen.cursor_position();
    let cursor = (!screen.hide_cursor()).then_some(TerminalCursor {
        row: history_len + usize::from(row),
        // vt100 may report the pending wrap position just beyond the row.
        column: column.min(cols.saturating_sub(1)),
    });
    lines.extend(screen.rows(0, cols));
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    (lines.join("\n"), cursor)
}

pub(super) fn run_in_terminal(
    command: Command,
    terminal: &LessonTerminal,
    timeout: Duration,
    cancel: &AtomicBool,
) -> Result<(RunTermination, String, String), SandboxError> {
    terminal.clear_attempt();
    let mut cmd = CommandBuilder::new(command.get_program());
    cmd.args(command.get_args());
    if let Some(cwd) = command.get_current_dir() {
        cmd.cwd(cwd);
    }
    for (key, value) in command.get_envs() {
        if let Some(value) = value {
            cmd.env(key, value);
        } else {
            cmd.env_remove(key);
        }
    }
    cmd.env("TERM", "xterm-256color");
    let size = terminal
        .display
        .lock()
        .map_err(|_| SandboxError::SpawnFailed("Terminal is unavailable.".into()))?
        .size;
    let pair = native_pty_system().openpty(size).map_err(|e| {
        SandboxError::SpawnFailed(format!("Could not open the lesson terminal: {e}"))
    })?;
    let mut reader = pair.master.try_clone_reader().map_err(|e| {
        SandboxError::SpawnFailed(format!("Could not read the lesson terminal: {e}"))
    })?;
    let mut writer = pair.master.take_writer().map_err(|e| {
        SandboxError::SpawnFailed(format!("Could not write to the lesson terminal: {e}"))
    })?;
    let mut child = pair.slave.spawn_command(cmd).map_err(|e| {
        if e.downcast_ref::<std::io::Error>()
            .is_some_and(|io| io.kind() == std::io::ErrorKind::NotFound)
        {
            SandboxError::CargoNotFound
        } else {
            SandboxError::SpawnFailed(format!("Could not run Cargo in the lesson terminal: {e}"))
        }
    })?;
    drop(pair.slave);
    let master = pair.master;
    let display = terminal.display.clone();
    let (done_tx, done_rx) = sync_channel(1);
    let _ = std::thread::spawn(move || {
        let mut buf = [0; 8192];
        while let Ok(n) = reader.read(&mut buf) {
            if n == 0 {
                break;
            }
            let Ok(mut d) = display.lock() else { break };
            d.parser.process(&buf[..n]);
            d.revision = d.revision.wrapping_add(1);
        }
        let _ = done_tx.send(());
    });
    let pending = terminal.pending.clone();
    let display = terminal.display.clone();
    let done = Arc::new(AtomicBool::new(false));
    let input_done = done.clone();
    // Writes can block if the process is not reading. Keep them off both the
    // GUI thread and the child/timeout supervision loop.
    let _ = std::thread::spawn(move || {
        while !input_done.load(Ordering::Relaxed) {
            let input = pending
                .lock()
                .ok()
                .and_then(|r| r.recv_timeout(Duration::from_millis(25)).ok());
            if input_done.load(Ordering::Relaxed) {
                break;
            }
            match input {
                Some(Input::Bytes(bytes)) => {
                    if writer.write_all(&bytes).is_err() {
                        break;
                    }
                    let _ = writer.flush();
                }
                Some(Input::Resize(size)) => {
                    if master.resize(size).is_ok()
                        && let Ok(mut d) = display.lock()
                    {
                        d.size = size;
                        d.parser.screen_mut().set_size(size.rows, size.cols);
                        d.revision = d.revision.wrapping_add(1);
                    }
                }
                None => {}
            }
        }
    });

    let started = Instant::now();
    let termination = loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                break Ok(RunTermination::Exited {
                    ok: status.success(),
                    code: i32::try_from(status.exit_code()).unwrap_or(-1),
                });
            }
            Ok(None) if !cancel.load(Ordering::Relaxed) && started.elapsed() < timeout => {
                std::thread::sleep(Duration::from_millis(25));
            }
            result => {
                if let Some(pid) = child.process_id() {
                    kill_process_tree(pid);
                }
                let _ = child.kill();
                let _ = child.wait();
                break match result {
                    Err(err) => Err(SandboxError::PollFailed(format!(
                        "Could not monitor the terminal: {err}"
                    ))),
                    _ if cancel.load(Ordering::Relaxed) => Ok(RunTermination::Cancelled),
                    _ => Ok(RunTermination::TimedOut),
                };
            }
        }
    };
    done.store(true, Ordering::Relaxed);
    // Under normal exit the PTY drains promptly. Never let a descendant that
    // inherited a terminal handle hold up the lesson UI.
    let _ = done_rx.recv_timeout(Duration::from_secs(2));
    let output = terminal
        .snapshot_since(u64::MAX)
        .map(|snapshot| snapshot.output)
        .unwrap_or_default();
    Ok((
        termination?,
        String::new(),
        if output.is_empty() {
            output
        } else {
            output + "\n"
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrollback_is_ordered_and_ansi_updates_the_screen() {
        let mut parser = vt100::Parser::new(3, 30, 30);
        parser.process(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\n\x1b[31msix\x1b[0m");
        assert_eq!(
            transcript(parser.screen_mut()).0,
            "one\ntwo\nthree\nfour\nfive\nsix"
        );
    }

    #[test]
    fn cursor_follows_scrollback_and_blank_prompt_without_changing_copied_text() {
        let mut parser = vt100::Parser::new(3, 30, 30);
        parser.process(b"one\r\ntwo\r\nthree\r\nfour\r\n");
        let (text, cursor) = transcript(parser.screen_mut());
        assert_eq!(text, "one\ntwo\nthree\nfour");
        assert_eq!(cursor, Some(TerminalCursor { row: 4, column: 0 }));
        parser.process(b"42");
        let (text, cursor) = transcript(parser.screen_mut());
        assert!(text.ends_with("42"));
        assert_eq!(cursor, Some(TerminalCursor { row: 4, column: 2 }));
        parser.process(b"\x1b[?25l");
        let (hidden_text, cursor) = transcript(parser.screen_mut());
        assert_eq!(hidden_text, text);
        assert_eq!(cursor, None);
        parser.process(b"\x1b[?25h");
        assert!(transcript(parser.screen_mut()).1.is_some());
    }

    #[cfg(unix)]
    #[test]
    fn native_terminal_exposes_a_tty_and_accepts_interactive_input() {
        let terminal = LessonTerminal::new(12, 80);
        let feed = terminal.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(100));
            feed.write(b"hello\r".to_vec());
        });
        let mut command = Command::new("sh");
        command.args([
            "-c",
            "test -t 0 && test -t 1 && read word && printf 'got:%s\\n' \"$word\"",
        ]);
        let (status, _, output) = run_in_terminal(
            command,
            &terminal,
            Duration::from_secs(4),
            &AtomicBool::new(false),
        )
        .unwrap();
        assert_eq!(status, RunTermination::Exited { ok: true, code: 0 });
        assert!(output.contains("got:hello"), "{output}");
    }
}
