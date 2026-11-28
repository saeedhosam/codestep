use serde::{Deserialize, Serialize};
use std::process::Command;

const OPERATOR_SYSTEM_PROMPT: &str = include_str!("../../MENTOR_PROMPT.md");

#[derive(Clone, Debug)]
pub struct MentorConfig {
    pub base_url: String,
    pub api_key: Option<String>,
    pub model: String,
}

impl MentorConfig {
    pub fn load() -> Self {
        let mut cfg = Self {
            base_url: std::env::var("MENTOR_BASE_URL")
                .unwrap_or_else(|_| "https://opencode.ai/zen/go/v1".to_string()),
            api_key: std::env::var("MENTOR_API_KEY").ok().filter(|s| !s.is_empty()),
            model: std::env::var("MENTOR_MODEL")
                .unwrap_or_else(|_| "deepseek-v4.1-flash".to_string()),
        };

        if let Ok(home) = std::env::var("HOME") {
            let toml_path = format!("{home}/.config/learn-gpui/mentor.toml");
            if let Ok(raw) = std::fs::read_to_string(toml_path) {
                for line in raw.lines() {
                    let line = line.trim();
                    if line.is_empty() || line.starts_with('#') {
                        continue;
                    }
                    if let Some((k, v)) = line.split_once('=') {
                        let key = k.trim();
                        let val = v.trim().trim_matches('"').trim_matches('\'');
                        match key {
                            "base_url" if std::env::var("MENTOR_BASE_URL").is_err() => {
                                cfg.base_url = val.to_string();
                            }
                            "api_key" if cfg.api_key.is_none() && !val.is_empty() => {
                                cfg.api_key = Some(val.to_string());
                            }
                            "model" if std::env::var("MENTOR_MODEL").is_err() => {
                                cfg.model = val.to_string();
                            }
                            _ => {}
                        }
                    }
                }
            }
        }

        cfg
    }
}

#[derive(Clone, Copy, Debug)]
pub enum MentorAction {
    Diagnose,
    Hint(usize),
    Overdrive,
}

#[derive(Clone, Debug)]
pub struct MentorContext {
    pub episode_num: &'static str,
    pub episode_title: &'static str,
    pub episode_path: &'static str,
    pub rust_unlock: &'static str,
    pub last_output: String,
    pub consecutive_errors: usize,
    pub offline_hints: [&'static str; 3],
    pub overdrive_prompt: &'static str,
}

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: Vec<ChatMessage<'a>>,
    temperature: f32,
    max_tokens: u32,
}

#[derive(Serialize)]
struct ChatMessage<'a> {
    role: &'a str,
    content: &'a str,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<ChatChoice>,
}

#[derive(Deserialize)]
struct ChatChoice {
    message: ChatChoiceMessage,
}

#[derive(Deserialize)]
struct ChatChoiceMessage {
    content: String,
}

pub fn ask_operator(action: MentorAction, ctx: &MentorContext) -> String {
    let config = MentorConfig::load();
    let Some(api_key) = config.api_key.as_deref() else {
        return offline_fallback(action, ctx);
    };

    let diff = Command::new("git")
        .args(["diff", "--", ctx.episode_path])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default();

    let mode_instruction = match action {
        MentorAction::Diagnose => {
            "Mode: DIAGNOSE. Inspect the diff and cargo output. If errors repeat, call out guessing or escalate 1 tier. End with 1 diagnostic question or 10s experiment."
                .to_string()
        }
        MentorAction::Hint(tier) => format!(
            "Mode: HINT TIER {tier}/3. Respect the 4-tier escalation ladder; give ONLY Tier {tier} support, never jump ahead."
        ),
        MentorAction::Overdrive => format!(
            "Mode: OVERDRIVE. Learner is ready for a stretch challenge. Issue a crisp unguided constraint building on: {}",
            ctx.overdrive_prompt
        ),
    };

    let user_payload = format!(
        "Episode: {} ({})\nRust Unlock: {}\nConsecutive Errors: {}\n{}\n\nLast Cargo Output:\n{}\n\nGit Diff:\n{}",
        ctx.episode_num,
        ctx.episode_title,
        ctx.rust_unlock,
        ctx.consecutive_errors,
        mode_instruction,
        truncate(&ctx.last_output, 1600),
        truncate(&diff, 1600),
    );

    let url = format!("{}/chat/completions", config.base_url.trim_end_matches('/'));
    let body = ChatRequest {
        model: &config.model,
        messages: vec![
            ChatMessage {
                role: "system",
                content: OPERATOR_SYSTEM_PROMPT,
            },
            ChatMessage {
                role: "user",
                content: &user_payload,
            },
        ],
        temperature: 0.4,
        max_tokens: 600,
    };

    match ureq::post(&url)
        .set("Authorization", &format!("Bearer {api_key}"))
        .set("Content-Type", "application/json")
        .set("x-opencode-session", "learn-gpui-operator")
        .send_json(serde_json::to_value(&body).unwrap_or_default())
    {
        Ok(resp) => match resp.into_json::<ChatResponse>() {
            Ok(parsed) => parsed
                .choices
                .into_iter()
                .next()
                .map(|c| c.message.content.trim().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "OPERATOR // Empty response from endpoint.".to_string()),
            Err(err) => format!("OPERATOR // Parse error: {err}"),
        },
        Err(err) => format!("OPERATOR // Connection error ({}): {err}", config.model),
    }
}

fn offline_fallback(action: MentorAction, ctx: &MentorContext) -> String {
    match action {
        MentorAction::Diagnose => {
            if ctx.consecutive_errors >= 3 {
                format!(
                    "OFFLINE OPERATOR // {} consecutive errors detected. Stop editing blindly—read the first `error[...]` line in the console, or step back into `{}` for 15 seconds.",
                    ctx.consecutive_errors, ctx.episode_path
                )
            } else if ctx.last_output.contains("error") {
                "OFFLINE OPERATOR // Compiler pushed back. Read only the first error in Console Output—what ownership or type contract did it reject?\n(Set MENTOR_API_KEY + MENTOR_BASE_URL for live DeepSeek v4.1 Flash mentoring.)".to_string()
            } else {
                format!(
                    "OFFLINE OPERATOR // Build is clean on Ep {} ({}). Run the Lab, break one load-bearing line on purpose, and observe what changes.",
                    ctx.episode_num, ctx.episode_title
                )
            }
        }
        MentorAction::Hint(tier) => {
            let idx = tier.saturating_sub(1).min(2);
            format!("OFFLINE OPERATOR // {}", ctx.offline_hints[idx])
        }
        MentorAction::Overdrive => format!(
            "OFFLINE OPERATOR // OVERDRIVE: {}",
            ctx.overdrive_prompt
        ),
    }
}

fn truncate(s: &str, max_chars: usize) -> &str {
    if s.len() <= max_chars {
        return s;
    }
    let mut end = max_chars;
    while !s.is_char_boundary(end) && end > 0 {
        end -= 1;
    }
    &s[..end]
}
