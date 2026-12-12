//! A bounded serial queue per challenge. Only the learner’s document is sent.
use super::*;
use futures_channel::oneshot;

struct Job {
    method: &'static str,
    source: String,
    params: Value,
    reply: oneshot::Sender<ToolResult<Value>>,
}
#[derive(Clone)]
pub struct Analyzer(SyncSender<Job>);

impl Analyzer {
    pub fn start() -> Self {
        let (tx, rx) = mpsc::sync_channel::<Job>(8);
        thread::spawn(move || {
            let Ok(first) = rx.recv() else { return };
            let Ok((_dir, mut server, project, root, uri)) = workspace(&first.source) else {
                return;
            };
            if open_document(&mut server, &project, &root, &uri, &first.source, true).is_err() {
                return;
            }
            let mut text = first.source.clone();
            let mut id = 1;
            let mut version = 1;
            for mut job in std::iter::once(first).chain(rx) {
                if job.reply.is_canceled() {
                    continue;
                }
                id += 1;
                server.deadline = Instant::now() + HOVER_LIMIT;
                if job.source != text {
                    text = job.source;
                    version = id;
                    let change = json!({
                        "textDocument":{"uri":uri,"version":id},
                        "contentChanges":[{"text":text}]
                    });
                    if server.notify("textDocument/didChange", change).is_err() {
                        break;
                    }
                }
                job.params["textDocument"] = json!({"uri":uri});
                let mut result = server.request(id, job.method, job.params);
                // Native diagnostics may be pushed alongside a pull response.
                let published = &server.published;
                if job.method == "textDocument/diagnostic"
                    && published["uri"] == uri
                    && published["version"] == version
                    && published["diagnostics"].is_array()
                {
                    result = Ok(json!({"items":published["diagnostics"]}));
                }
                if let Ok(value) = &mut result {
                    // Do not offer navigation or changes outside this isolated file.
                    if job.method == "textDocument/definition"
                        && let Some(links) = value.as_array_mut()
                    {
                        links.retain(|link| link["targetUri"] == uri);
                    }
                    if job.method == "textDocument/references"
                        && let Some(links) = value.as_array_mut()
                    {
                        links.retain(|item| item["uri"] == uri);
                    }
                    if job.method == "textDocument/codeAction"
                        && let Some(actions) = value.as_array_mut()
                    {
                        actions.retain(|action| {
                            action["edit"]["changes"]
                                .as_object()
                                .is_some_and(|m| m.len() == 1 && m.contains_key(&uri))
                                && action["command"].is_null()
                                && action["edit"]["documentChanges"].is_null()
                        });
                    }
                }
                let _ = job.reply.send(result);
            }
        });
        Self(tx)
    }
    pub async fn query(
        self,
        method: &'static str,
        source: String,
        params: Value,
    ) -> ToolResult<Value> {
        check_size(&source)?;
        let (reply, rx) = oneshot::channel();
        self.0
            .try_send(Job {
                method,
                source,
                params,
                reply,
            })
            .map_err(|_| "Analyzer busy or unavailable")?;
        rx.await.map_err(|_| "Analyzer unavailable")?
    }
}

#[test]
#[ignore = "requires local rust-analyzer"]
fn live_session_tracks_changes() {
    let server = Analyzer::start();
    let mut seen = false;
    for (source, invalid) in [("fn f(){let x = ;}", true), ("pub fn f(){}", false)] {
        for _ in 0..100 {
            let response =
                server
                    .clone()
                    .query("textDocument/diagnostic", source.into(), json!({}));
            let value = futures::executor::block_on(response);

            if let Ok(items) = value
                && items["items"]
                    .as_array()
                    .is_some_and(|v| v.is_empty() != invalid)
            {
                seen = true;
                break;
            }
            thread::sleep(Duration::from_millis(250));
        }
        assert!(seen, "diagnostics for {source}");
        seen = false;
    }
    let source = "pub fn size(n: u32) -> u32 { n }\npub fn read() -> u32 { size(3) }";
    let query = |method, character| {
        let request = server.clone().query(
            method,
            source.to_string(),
            json!({"position":{"line":1,"character":character}}),
        );
        futures::executor::block_on(request).unwrap()
    };
    let hover = query("textDocument/hover", 24);
    assert!(hover.to_string().contains("size"), "{hover}");
    let locations = query("textDocument/definition", 24);
    assert_eq!(locations[0]["targetRange"]["start"]["line"], 0);
    let signature = query("textDocument/signatureHelp", 28);
    assert!(
        signature["signatures"][0]["label"]
            .as_str()
            .is_some_and(|s| s.contains("size"))
    );
    let completion = query("textDocument/completion", 25);
    assert!(completion.to_string().contains("size"));
}
