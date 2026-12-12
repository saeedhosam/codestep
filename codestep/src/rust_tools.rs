//! Optional local tooling for the free Rust challenge editor.
//! Does not run learner binaries, Cargo builds, or proc macros.
use serde_json::{Value, json};
use std::{
    env, fs,
    io::{BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError, SyncSender},
    },
    thread,
    time::{Duration, Instant},
};
use url::Url;

const MAX_SOURCE: usize = 256 * 1024;
const MAX_FRAME: usize = 2 * 1024 * 1024;
const MAX_DOCS: usize = 24 * 1024;
const HOVER_LIMIT: Duration = Duration::from_secs(12);
const FORMAT_LIMIT: Duration = Duration::from_secs(5);
type ToolResult<T> = Result<T, String>;
static HOVER_IN_FLIGHT: AtomicBool = AtomicBool::new(false);
static FORMAT_IN_FLIGHT: AtomicBool = AtomicBool::new(false);

// Prevent rapid repeated keypresses from spawning a fleet of local tool
// processes even when the requesting UI has discarded the older task.
struct Permit(&'static AtomicBool);

impl Permit {
    fn acquire(slot: &'static AtomicBool, tool: &str) -> ToolResult<Self> {
        slot.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .map(|_| Self(slot))
            .map_err(|_| format!("{tool} is still working. Try again shortly."))
    }
}

impl Drop for Permit {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

pub struct RustTools;

impl RustTools {
    /// Runs a one-shot hover session. Call off the UI thread.
    pub fn hover(source: String, cursor_byte: usize) -> ToolResult<Option<String>> {
        check_size(&source)?;
        let position = utf16_position(&source, cursor_byte)?;
        let _permit = Permit::acquire(&HOVER_IN_FLIGHT, "rust-analyzer")?;
        let (_dir, mut server, project, root_uri, uri) = workspace(&source)?;
        hover_with(&mut server, &project, &root_uri, &uri, &source, position)
    }

    /// Explicit format action only, with no project or user rustfmt config.
    pub fn format(source: String) -> ToolResult<String> {
        check_size(&source)?;
        let _permit = Permit::acquire(&FORMAT_IN_FLIGHT, "rustfmt")?;
        let dir = tempfile::tempdir().map_err(setup_error)?;
        let config = dir.path().join("rustfmt.toml");
        fs::write(&config, "edition = \"2024\"\n").map_err(setup_error)?;
        let mut command = tool("rustfmt", dir.path())?;
        command.args(["--edition", "2024", "--emit", "stdout", "--config-path"]);
        command.arg(&config);
        format_with(command, source)
    }
}

fn check_size(source: &str) -> ToolResult<()> {
    if source.len() > MAX_SOURCE {
        Err("This file is too large for editor tooling.".into())
    } else {
        Ok(())
    }
}

fn utf16_position(text: &str, byte: usize) -> ToolResult<(usize, usize)> {
    let prefix = text
        .get(..byte)
        .ok_or_else(|| "The editor cursor is not on a character boundary.".to_string())?;
    let row = prefix.bytes().filter(|&b| b == b'\n').count();
    let col = prefix
        .rsplit('\n')
        .next()
        .unwrap_or("")
        .encode_utf16()
        .count();
    Ok((row, col))
}

fn setup_error(_: std::io::Error) -> String {
    "Could not prepare the temporary editor workspace.".into()
}

fn file_url(path: &Path) -> ToolResult<String> {
    Url::from_file_path(path)
        .map(String::from)
        .map_err(|_| "Could not identify the temporary editor file.".into())
}

fn tool(name: &str, cwd: &Path) -> ToolResult<Command> {
    let path = env::var_os("PATH").unwrap_or_default();
    let name_with_suffix = format!("{name}{}", env::consts::EXE_SUFFIX);
    let paths: Vec<_> = env::split_paths(&path)
        .filter(|p| p.is_absolute())
        .collect();
    let bin = paths
        .iter()
        .map(|p| p.join(&name_with_suffix))
        .find(|p| executable(p))
        .ok_or_else(|| format!("{name} is not installed on PATH."))?;
    let mut command = Command::new(bin);
    command
        .env_clear()
        .env("PATH", env::join_paths(paths).map_err(|_| "Invalid PATH.")?)
        .env("HOME", cwd)
        .env("USERPROFILE", cwd)
        .env("XDG_CONFIG_HOME", cwd)
        .env("APPDATA", cwd)
        .env("LOCALAPPDATA", cwd)
        .env("CARGO_HOME", cwd)
        .env("RUSTUP_AUTO_INSTALL", "0")
        .env("CARGO_NET_OFFLINE", "true")
        .current_dir(cwd);
    let rustup_home = env::var_os("RUSTUP_HOME")
        .filter(|p| Path::new(p).is_absolute())
        .map(PathBuf::from)
        .or_else(|| {
            env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
                .map(|p| p.join(".rustup"))
        });
    if let Some(home) = rustup_home {
        command.env("RUSTUP_HOME", home);
    }
    for key in ["SYSTEMROOT", "WINDIR", "TMP", "TEMP", "TMPDIR"] {
        if let Some(value) = env::var_os(key) {
            command.env(key, value);
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    Ok(command)
}

/// Query the installed compiler without building learner source. If unavailable,
/// local symbol hover can still work, but std documentation may be missing.
fn installed_sysroot(cwd: &Path) -> Option<PathBuf> {
    let mut command = tool("rustc", cwd).ok()?;
    command.args(["--print", "sysroot"]);
    let mut process = Process::spawn(command, "rustc", Stdio::null()).ok()?;
    process.0.stdin.take();
    let stdout = process.0.stdout.take()?;
    let (send, out) = mpsc::sync_channel(1);
    thread::spawn(move || {
        let _ = send.send(read_capped(stdout, 32 * 1024));
    });
    let bytes = receive(&out, Instant::now() + Duration::from_secs(2), "rustc")
        .ok()?
        .ok()?;
    let root = PathBuf::from(String::from_utf8(bytes).ok()?.trim());
    (root.is_absolute() && root.join("lib/rustlib/src/rust/library/core").is_dir()).then_some(root)
}

fn executable(path: &Path) -> bool {
    let Ok(metadata) = path.metadata() else {
        return false;
    };
    if !metadata.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        metadata.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

struct Process(Child);

impl Process {
    fn spawn(mut command: Command, name: &str, stderr: Stdio) -> ToolResult<Self> {
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(stderr)
            .spawn()
            .map(Self)
            .map_err(|_| format!("Could not start {name}. Check that it is installed."))
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn read_capped(stream: impl Read, cap: usize) -> ToolResult<Vec<u8>> {
    let mut bytes = Vec::new();
    stream
        .take((cap + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| "Could not read tool output.".to_string())?;
    if bytes.len() > cap {
        return Err("Editor tool output exceeded its size limit.".into());
    }
    Ok(bytes)
}

fn format_with(command: Command, source: String) -> ToolResult<String> {
    let mut process = Process::spawn(command, "rustfmt", Stdio::piped())?;
    let mut stdin = process.0.stdin.take().expect("piped stdin");
    let stdout = process.0.stdout.take().expect("piped stdout");
    let stderr = process.0.stderr.take().expect("piped stderr");
    let writer = thread::spawn(move || stdin.write_all(source.as_bytes()));
    let (send_out, out) = mpsc::sync_channel(1);
    let (send_err, err) = mpsc::sync_channel(1);
    thread::spawn(move || {
        let _ = send_out.send(read_capped(stdout, MAX_SOURCE * 4));
    });
    thread::spawn(move || {
        let _ = send_err.send(read_capped(stderr, MAX_DOCS));
    });
    let deadline = Instant::now() + FORMAT_LIMIT;
    let stdout = receive(&out, deadline, "rustfmt")??;
    let stderr = receive(&err, deadline, "rustfmt")??;
    loop {
        if let Some(status) = process
            .0
            .try_wait()
            .map_err(|_| "Could not wait for rustfmt.")?
        {
            if !status.success() {
                let detail = String::from_utf8_lossy(&stderr);
                return Err(if detail.trim().is_empty() {
                    "rustfmt could not format this file.".into()
                } else {
                    format!("rustfmt could not format this file:\n{}", detail.trim())
                });
            }
            break;
        }
        if Instant::now() >= deadline {
            return Err("rustfmt timed out.".into());
        }
        thread::sleep(Duration::from_millis(10));
    }
    writer
        .join()
        .ok()
        .and_then(Result::ok)
        .ok_or_else(|| "Could not send the source to rustfmt.".to_string())?;
    String::from_utf8(stdout).map_err(|_| "rustfmt returned invalid text.".into())
}

fn receive<T>(rx: &Receiver<T>, deadline: Instant, name: &str) -> ToolResult<T> {
    let timeout = deadline.saturating_duration_since(Instant::now());
    if timeout.is_zero() {
        return Err(format!("{name} timed out."));
    }
    rx.recv_timeout(timeout).map_err(|error| match error {
        RecvTimeoutError::Timeout => format!("{name} timed out."),
        RecvTimeoutError::Disconnected => {
            format!("{name} stopped before it could respond. Check that it is installed.")
        }
    })
}

struct Lsp {
    // Hold the process until after the protocol has ended. Drop kills/reaps on error.
    process: Process,
    outgoing: SyncSender<Value>,
    incoming: Receiver<ToolResult<Value>>,
    deadline: Instant,
    settings: Value,
    published: Value,
}

impl Lsp {
    fn start(command: Command, deadline: Instant) -> ToolResult<Self> {
        let mut process = Process::spawn(command, "rust-analyzer", Stdio::null())?;
        let mut stdin = process.0.stdin.take().expect("piped stdin");
        let stdout = process.0.stdout.take().expect("piped stdout");
        let (outgoing, written) = mpsc::sync_channel::<Value>(16);
        thread::spawn(move || {
            while let Ok(message) = written.recv() {
                let payload = message.to_string();
                if write!(stdin, "Content-Length: {}\r\n\r\n", payload.len())
                    .and_then(|_| stdin.write_all(payload.as_bytes()))
                    .and_then(|_| stdin.flush())
                    .is_err()
                {
                    break;
                }
            }
        });
        let (read, incoming) = mpsc::sync_channel(16);
        thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            loop {
                let message = read_frame(&mut reader);
                let failed = message.is_err();
                if read.send(message).is_err() || failed {
                    break;
                }
            }
        });
        Ok(Self {
            process,
            outgoing,
            incoming,
            deadline,
            settings: Value::Null,
            published: Value::Null,
        })
    }

    fn send(&self, message: Value) -> ToolResult<()> {
        self.outgoing
            .try_send(message)
            .map_err(|_| "Could not send a request to rust-analyzer.".to_string())
    }

    fn notify(&self, method: &str, params: Value) -> ToolResult<()> {
        self.send(json!({"jsonrpc":"2.0","method":method,"params":params}))
    }

    fn request(&mut self, id: u32, method: &str, params: Value) -> ToolResult<Value> {
        let request = json!({"jsonrpc":"2.0","id":id,"method":method,"params":params});
        let mut retries = 0;
        self.send(request.clone())?;
        loop {
            let message = receive(&self.incoming, self.deadline, "rust-analyzer")??;
            if let Some(method) = message["method"].as_str() {
                if method == "textDocument/publishDiagnostics" {
                    self.published = message["params"].clone();
                    continue;
                }
                if let Some(request_id) = message.get("id") {
                    if method == "workspace/configuration" {
                        let items = message["params"]["items"]
                            .as_array()
                            .map(Vec::as_slice)
                            .unwrap_or(&[]);
                        let settings: Vec<_> = items
                            .iter()
                            .map(|item| {
                                let section = item["section"].as_str().unwrap_or("rust-analyzer");
                                section.strip_prefix("rust-analyzer.").map_or_else(
                                    || {
                                        if section == "rust-analyzer" {
                                            self.settings.clone()
                                        } else {
                                            Value::Null
                                        }
                                    },
                                    |suffix| {
                                        suffix
                                            .split('.')
                                            .fold(&self.settings, |node, key| &node[key])
                                            .clone()
                                    },
                                )
                            })
                            .collect();
                        self.send(json!({"jsonrpc":"2.0","id":request_id,"result":settings}))?;
                    } else {
                        self.send(json!({"jsonrpc":"2.0","id":request_id,"error":{"code":-32601,"message":"Client method not supported"}}))?;
                    }
                }
                continue;
            }
            if message["id"].as_u64() != Some(u64::from(id)) {
                continue;
            }
            if let Some(error) = message.get("error") {
                // Do not display server paths/internal protocol payloads.
                let code = error["code"].as_i64().unwrap_or(0);
                // Index updates can invalidate a query (LSP ContentModified).
                // The worker serializes edits, so the document is still identical.
                if code == -32801 && method.starts_with("textDocument/") && retries < 4 {
                    let pause = Duration::from_millis(100 << retries);
                    if Instant::now() + pause < self.deadline {
                        thread::sleep(pause);
                        retries += 1;
                        self.send(request.clone())?;
                        continue;
                    }
                }
                return Err(format!("rust-analyzer could not answer ({code})."));
            }
            return message
                .get("result")
                .cloned()
                .ok_or_else(|| "rust-analyzer returned an incomplete response.".into());
        }
    }
}

fn read_frame(reader: &mut impl BufRead) -> ToolResult<Value> {
    let mut length = None;
    let mut header_budget = 4096;
    loop {
        let mut line = Vec::new();
        let size = reader
            .take(header_budget + 1)
            .read_until(b'\n', &mut line)
            .map_err(|_| "Could not read rust-analyzer output.")? as u64;
        if size == 0 {
            return Err(
                "rust-analyzer stopped before it could respond. Check that it is installed.".into(),
            );
        }
        if size > header_budget || line.last() != Some(&b'\n') {
            return Err("rust-analyzer sent invalid message headers.".into());
        }
        header_budget -= size;
        if line == b"\r\n" || line == b"\n" {
            break;
        }
        let line = std::str::from_utf8(&line)
            .map_err(|_| "rust-analyzer sent invalid message headers.")?;
        if let Some((name, digits)) = line.split_once(':')
            && name.eq_ignore_ascii_case("content-length")
        {
            if length.is_some() {
                return Err("rust-analyzer repeated Content-Length.".into());
            }
            length = Some(
                digits
                    .trim()
                    .parse::<usize>()
                    .map_err(|_| "rust-analyzer sent an invalid message size.")?,
            );
        }
    }
    let length = length
        .filter(|&n| n <= MAX_FRAME)
        .ok_or_else(|| "rust-analyzer sent an invalid message size.".to_string())?;
    let mut body = vec![0; length];
    reader
        .read_exact(&mut body)
        .map_err(|_| "rust-analyzer sent an incomplete message.")?;
    serde_json::from_slice(&body).map_err(|_| "rust-analyzer sent invalid JSON.".into())
}

fn workspace(source: &str) -> ToolResult<(tempfile::TempDir, Lsp, PathBuf, String, String)> {
    let dir = tempfile::tempdir().map_err(setup_error)?;
    let root = std::path::absolute(dir.path()).map_err(setup_error)?;
    let command = tool("rust-analyzer", &root)?;
    fs::create_dir(root.join("src")).map_err(setup_error)?;
    let file = root.join("src/lib.rs");
    fs::write(&file, source).map_err(setup_error)?;
    let uri = file_url(&file)?;
    let root_uri = file_url(&root)?;
    let project = root.join("rust-project.json");
    let mut graph = json!({
            "crates": [{
                "root_module": file,
                "display_name": "challenge",
                "edition": "2024",
                "deps": [],
                "is_workspace_member": true,
            }],
    });
    if let Some(sysroot) = installed_sysroot(&root) {
        graph["sysroot_src"] = json!(sysroot.join("lib/rustlib/src/rust/library"));
        graph["sysroot"] = json!(sysroot);
    }
    fs::write(&project, graph.to_string()).map_err(setup_error)?;
    let server = Lsp::start(command, Instant::now() + HOVER_LIMIT)?;

    Ok((dir, server, project, root_uri, uri))
}
fn open_document(
    server: &mut Lsp,
    project: &Path,
    root: &str,
    uri: &str,
    source: &str,
    live: bool,
) -> ToolResult<()> {
    server.settings = json!({
        // Explicit JSON project: no Cargo manifest, build.rs, or dependencies to run.
        "linkedProjects": [project],
        "cargo": {"buildScripts": {"enable": false}, "noDeps": true},
        "procMacro": {"enable": false},
        "checkOnSave": false,
        "check": {"enable": false}, "files":{"watcher":"client"},
        "diagnostics": {"enable": live},
    });
    let response = server.request(
        1,
        "initialize",
        json!({
            "processId": std::process::id(),
            "clientInfo": {"name": "CodeStep"},
            "rootUri": root,
            "workspaceFolders": [{"uri": root, "name": "CodeStep challenge"}],
            "capabilities": {
                "general": {"positionEncodings": ["utf-16"]},
                "workspace": {"configuration": true, "workspaceFolders": true},
                "textDocument": {"hover": {"contentFormat": ["plaintext", "markdown"]},
                 "publishDiagnostics":{"versionSupport":true},
                 "definition":{"linkSupport":true},
                 "codeAction":{"codeActionLiteralSupport":{"codeActionKind":{"valueSet":["quickfix","refactor"]}}}
                },
            },
            "initializationOptions": server.settings,
        }),
    )?;
    if response["capabilities"]["positionEncoding"]
        .as_str()
        .is_some_and(|encoding| encoding != "utf-16")
    {
        return Err("rust-analyzer did not accept UTF-16 positions.".into());
    }
    server.notify("initialized", json!({}))?;
    server.notify(
        "textDocument/didOpen",
        json!({
            "textDocument": {"uri": uri, "languageId": "rust", "version": 1, "text": source},
        }),
    )?;
    Ok(())
}

mod live;
pub use live::Analyzer;
fn hover_with(
    server: &mut Lsp,
    project: &Path,
    root: &str,
    uri: &str,
    source: &str,
    (line, character): (usize, usize),
) -> ToolResult<Option<String>> {
    open_document(server, project, root, uri, source, false)?;
    let mut docs = None;
    // One-shot RA can still be discovering the sysroot when the first hover returns null.
    // Retry boundedly to avoid mistaking initial indexing for a missing symbol.
    for id in 2..=5 {
        if id != 2 {
            let pause = Duration::from_millis(500 * u64::from(id - 2));
            if server.deadline.saturating_duration_since(Instant::now()) <= pause {
                break;
            }
            thread::sleep(pause);
        }
        let result = server.request(
            id,
            "textDocument/hover",
            json!({
                "textDocument": {"uri": uri},
                "position": {"line": line, "character": character},
            }),
        )?;
        docs = hover_docs(&result["contents"]);
        if docs.is_some() {
            break;
        }
    }
    // Clean shutdown for normal calls; Drop still kills/reaps stalled servers.
    server.deadline = Instant::now() + Duration::from_millis(250);
    let _ = server.notify("textDocument/didClose", json!({"textDocument":{"uri":uri}}));
    if server.request(6, "shutdown", Value::Null).is_ok() {
        let _ = server.notify("exit", Value::Null);
        while Instant::now() < server.deadline {
            if server.process.0.try_wait().ok().flatten().is_some() {
                break;
            }
            thread::sleep(Duration::from_millis(10));
        }
    }
    Ok(docs)
}

fn hover_docs(contents: &Value) -> Option<String> {
    fn item(value: &Value) -> Option<&str> {
        value.as_str().or_else(|| value["value"].as_str())
    }
    let mut result = if let Some(items) = contents.as_array() {
        items
            .iter()
            .filter_map(item)
            .collect::<Vec<_>>()
            .join("\n\n")
    } else {
        item(contents)?.to_owned()
    };
    if result.len() > MAX_DOCS {
        let mut index = MAX_DOCS;
        while !result.is_char_boundary(index) {
            index -= 1;
        }
        result.truncate(index);
        result.push('…');
    }
    let clean = result.trim();
    (!clean.is_empty()).then(|| clean.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn uses_utf16_offsets_after_unicode_and_newlines() {
        let source = "first\r\n🦀é abc";
        assert_eq!(
            utf16_position(source, "first\r\n🦀é ".len()).unwrap(),
            (1, 4)
        );
        assert!(utf16_position(source, 8).is_err());
        assert!(utf16_position(source, 100).is_err());
    }

    #[test]
    fn framing_is_bounded_and_byte_based() {
        let payload = r#"{"result":"🦀"}"#;
        let bytes = format!("content-length: {}\r\n\r\n{payload}", payload.len());
        assert_eq!(read_frame(&mut Cursor::new(bytes)).unwrap()["result"], "🦀");
        for broken in [
            "Content-Length: 99\r\n\r\n{}",
            "Content-Length: 9999999\r\n\r\n{}",
            "Content-Length: 2\r\nContent-Length: 2\r\n\r\n{}",
            "X-Header: arbitrary\r\n\r\n{}",
        ] {
            assert!(read_frame(&mut Cursor::new(broken)).is_err());
        }
        assert!(read_frame(&mut Cursor::new("x".repeat(4097))).is_err());
    }

    #[test]
    fn docs_formats_and_utf8_truncation() {
        assert_eq!(
            hover_docs(&json!({"kind":"plaintext","value":"fn main()"})).as_deref(),
            Some("fn main()")
        );
        assert_eq!(
            hover_docs(&json!(["Text", {"language":"rust","value":"let x = 1;"}])).as_deref(),
            Some("Text\n\nlet x = 1;")
        );
        assert_eq!(hover_docs(&Value::Null), None);
        let result = hover_docs(&json!("🦀".repeat(MAX_DOCS))).unwrap();
        assert!(result.len() <= MAX_DOCS + 3 && result.ends_with('…'));
    }

    #[test]
    fn budget_covers_waiting() {
        let (_tx, rx) = mpsc::sync_channel::<Value>(1);
        assert_eq!(
            receive(&rx, Instant::now() + Duration::from_millis(20), "mock").unwrap_err(),
            "mock timed out."
        );
    }

    #[test]
    #[ignore = "requires rustfmt already installed on PATH"]
    fn formats_real_source_and_reports_invalid_source() {
        let actual = RustTools::format("fn main(){let x=1; println!(\"{x}\");}".into()).unwrap();
        assert_eq!(
            actual,
            "fn main() {\n    let x = 1;\n    println!(\"{x}\");\n}\n"
        );
        assert!(
            RustTools::format("fn".into())
                .unwrap_err()
                .contains("could not format")
        );
    }

    #[test]
    #[ignore = "requires rust-analyzer already installed on PATH"]
    fn uses_real_lsp_for_local_function_docs() {
        let source = "/// Computes a widget count.\nfn widget_count() -> u32 { 7 }\nfn main() { let n = widget_count(); }";
        let offset = source.rfind("widget_count").unwrap();
        let docs = RustTools::hover(source.into(), offset).unwrap().unwrap();
        assert!(docs.contains("Computes a widget count."));
    }
}
