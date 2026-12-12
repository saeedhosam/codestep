//! GPUI providers share one isolated analyzer per challenge. Results belong to a draft.
use crate::CodeStepApp;
use anyhow::Result;
use codestep::rust_tools::Analyzer;
use gpui::{App, Context, Entity, SharedString, Task, Window};
use gpui_component::input::{
    CodeActionProvider, CompletionProvider, DefinitionProvider, EditorState, HoverProvider, Rope,
    RopeExt,
};
use gpui_component::{WindowExt as _, notification::Notification};
use lsp_types::{
    CodeAction, CompletionContext, CompletionResponse, Diagnostic, Hover, LocationLink,
};
use serde_json::{Value, json};
use std::{ops::Range, rc::Rc, time::Duration};

struct Provider(Analyzer);
impl Provider {
    fn fetch<T: serde::de::DeserializeOwned + 'static>(
        &self,
        method: &'static str,
        text: &Rope,
        params: Value,
        cx: &App,
    ) -> Task<Result<T>> {
        let request = self.0.clone().query(method, text.to_string(), params);
        cx.spawn(async move |_| {
            let value = request.await.map_err(anyhow::Error::msg)?;
            Ok(serde_json::from_value(value)?)
        })
    }
}
impl HoverProvider for Provider {
    fn hover(
        &self,
        text: &Rope,
        i: usize,
        _: &mut Window,
        cx: &mut App,
    ) -> Task<Result<Option<Hover>>> {
        self.fetch(
            "textDocument/hover",
            text,
            json!({"position":text.offset_to_position(i)}),
            cx,
        )
    }
}
impl CompletionProvider for Provider {
    fn completions(
        &self,
        text: &Rope,
        i: usize,
        trigger: CompletionContext,
        _: &mut Window,
        cx: &mut App,
    ) -> Task<Result<CompletionResponse>> {
        self.fetch(
            "textDocument/completion",
            text,
            json!({"position":text.offset_to_position(i),"context":trigger}),
            cx,
        )
    }
    fn is_completion_trigger(&self, _: usize, s: &str, _: &mut App) -> bool {
        s == "." || s == ":"
    }
}
impl DefinitionProvider for Provider {
    fn definitions(
        &self,
        text: &Rope,
        i: usize,
        _: &mut Window,
        cx: &mut App,
    ) -> Task<Result<Vec<LocationLink>>> {
        self.fetch(
            "textDocument/definition",
            text,
            json!({"position":text.offset_to_position(i)}),
            cx,
        )
    }
}
impl CodeActionProvider for Provider {
    fn id(&self) -> SharedString {
        "rust-analyzer".into()
    }
    fn code_actions(
        &self,
        state: Entity<EditorState>,
        range: Range<usize>,
        _: &mut Window,
        cx: &mut App,
    ) -> Task<Result<Vec<CodeAction>>> {
        let text = state.read(cx).text();
        let params = json!({"range":{"start":text.offset_to_position(range.start),"end":text.offset_to_position(range.end)},"context":{"diagnostics":[]}});
        let source = text.clone();
        let task =
            self.fetch::<Option<Vec<CodeAction>>>("textDocument/codeAction", text, params, cx);
        cx.spawn(async move |cx| {
            let mut items = task.await?.unwrap_or_default();
            if !cx.update(|cx| state.read(cx).text() == &source) {
                items.clear();
            }
            Ok(items)
        })
    }
    fn perform_code_action(
        &self,
        state: Entity<EditorState>,
        action: CodeAction,
        _: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Task<Result<()>> {
        if let Some(mut edits) = action
            .edit
            .and_then(|e| e.changes)
            .and_then(|m| m.into_values().next())
        {
            edits.sort_by_key(|edit| std::cmp::Reverse(edit.range.start));
            state.update(cx, |s, cx| {
                s.apply_lsp_edits(&edits, window, cx);
                cx.emit(gpui_component::input::InputEvent::Change);
                cx.notify()
            });
        }
        Task::ready(Ok(()))
    }
}

impl CodeStepApp {
    pub(crate) fn inspect_symbol(
        &mut self,
        references: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(server) = self.challenge.analyzer.clone() else {
            return;
        };
        let Some(editor) = self.challenge.editor.clone() else {
            return;
        };
        let text = editor.read(cx).text().clone();
        let pos = editor.read(cx).cursor_position();
        self.challenge.help_job=Some(cx.spawn_in(window,async move|this,cx|{
            let (method,params)=if references{
                ("textDocument/references",json!({"position":pos,"context":{"includeDeclaration":true}}))
            }else{("textDocument/signatureHelp",json!({"position":pos}))};
            let value=server.query(method,text.to_string(),params).await;
            let _=this.update_in(cx,|view,window,cx|{
                if view.challenge.editor.as_ref()!=Some(&editor)||editor.read(cx).text()!=&text||editor.read(cx).cursor_position()!=pos{return;}
                let message=match value{
                    Err(_)=>"Rust analysis is unavailable. Check that rust-analyzer and rust-src are installed.".to_string(),
                    Ok(v) if references=>{
                       let mut rows=v.as_array().into_iter().flatten().filter_map(|e|e["range"]["start"]["line"].as_u64().map(|i|i+1)).collect::<Vec<_>>();
                       rows.sort_unstable();rows.dedup();
                       if rows.is_empty(){"No references in this draft.".to_string()}else{format!("References on lines {}",rows.iter().map(u64::to_string).collect::<Vec<_>>().join(", "))}
                    }
                    Ok(v)=>v["signatures"][0]["label"].as_str().unwrap_or("Place the cursor inside a function call.").to_string()
                };
                window.push_notification(Notification::info(message),cx);
            });
        }));
    }
    pub(super) fn attach_analyzer(&mut self, editor: &Entity<EditorState>, cx: &mut Context<Self>) {
        let analyzer = Analyzer::start();
        let provider = Rc::new(Provider(analyzer.clone()));
        editor.update(cx, |s, _| {
            let lsp = s.lsp_mut();
            lsp.hover_provider = Some(provider.clone());
            lsp.completion_provider = Some(provider.clone());
            lsp.definition_provider = Some(provider.clone());
            lsp.code_action_providers.push(provider);
        });
        self.challenge.analyzer = Some(analyzer);
        self.refresh_diagnostics(editor, cx);
    }

    pub(super) fn refresh_diagnostics(
        &mut self,
        editor: &Entity<EditorState>,
        cx: &mut Context<Self>,
    ) {
        let Some(server) = self.challenge.analyzer.clone() else {
            return;
        };
        let editor = editor.clone();
        let text = editor.read(cx).text().clone();
        let initial = self.challenge.analysis.is_empty() || self.challenge.analysis == "Indexing…";
        self.challenge.analysis = if initial {
            "Indexing…"
        } else {
            "Checking…"
        }
        .into();
        self.challenge.analysis_job = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(360))
                .await;
            // During workspace discovery rust-analyzer can return an empty set.
            // Allow a later push to catch up with didChange. Edits cancel these retries.
            let mut findings = None;
            for delay in if initial {
                &[0, 800, 2400, 3800][..]
            } else {
                &[0, 350, 750][..]
            } {
                if *delay != 0 {
                    cx.background_executor()
                        .timer(Duration::from_millis(*delay))
                        .await;
                }
                let result = server
                    .clone()
                    .query("textDocument/diagnostic", text.to_string(), json!({}))
                    .await;
                findings = result.ok().and_then(|r| {
                    serde_json::from_value::<Vec<Diagnostic>>(r["items"].clone()).ok()
                });
                if findings.as_ref().is_none_or(|v| !v.is_empty()) {
                    break;
                }
            }
            let _ = this.update(cx, |this, cx| {
                if this.challenge.editor.as_ref() != Some(&editor)
                    || editor.read(cx).text() != &text
                {
                    return;
                }
                this.challenge.analysis = match &findings {
                    None => "LSP offline".into(),
                    Some(v) if v.is_empty() => "rust-analyzer".into(),
                    Some(v) => format!("{} diagnostics", v.len()),
                };
                editor.update(cx, |s, cx| {
                    if let Some(d) = s.diagnostics_mut() {
                        d.reset(&text);
                        d.extend(findings.unwrap_or_default());
                    }
                    cx.notify()
                });
                cx.notify();
            });
        }));
    }
}
