use std::{env, fmt, time::Duration};

use serde::{Deserialize, Serialize};

use crate::schemas::CodeIssue;

const DEFAULT_BASE_URL: &str = "https://api.openai.com/v1";
const DEFAULT_MODEL: &str = "gpt-4o-mini";
const OPENCODE_ZEN_BASE_URL: &str = "https://opencode.ai/zen/v1";
const OPENCODE_ZEN_DEFAULT_MODEL: &str = "big-pickle";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(60);

const SYSTEM_PROMPT: &str = r#"You are a senior Rust code reviewer.
Review the submitted Rust code and report real problems (bugs, panics, security issues, questionable style).
Respond with a single JSON object and nothing else:
{"issues": [{"line": 1, "severity": "error", "message": "...", "suggestion": "..."}]}
Rules:
- "line" is the 1-based line number in the submitted code;
- "severity" is one of "error", "warning", "info";
- "message" describes the problem;
- "suggestion" explains how to fix it;
- return {"issues": []} when the code has no problems."#;

#[derive(Debug, Clone)]
pub struct AiConfig {
    pub api_key: Option<String>,
    pub base_url: String,
    pub model: String,
}

impl AiConfig {
    pub fn from_env() -> Self {
        Self::resolve(env_var)
    }

    fn resolve(vars: impl Fn(&str) -> Option<String>) -> Self {
        let api_key = vars("AI_API_KEY");
        let opencode_api_key = vars("OPENCODE_API_KEY");

        let (base_url, default_model) = match vars("AI_BASE_URL") {
            Some(base_url) => (base_url, DEFAULT_MODEL),
            None if api_key.is_some() => (DEFAULT_BASE_URL.to_string(), DEFAULT_MODEL),
            None if opencode_api_key.is_some() => (
                OPENCODE_ZEN_BASE_URL.to_string(),
                OPENCODE_ZEN_DEFAULT_MODEL,
            ),
            None => (DEFAULT_BASE_URL.to_string(), DEFAULT_MODEL),
        };

        Self {
            api_key: api_key.or(opencode_api_key),
            base_url,
            model: vars("AI_MODEL").unwrap_or_else(|| default_model.to_string()),
        }
    }
}

fn env_var(name: &str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.trim().is_empty())
}

#[derive(Debug)]
pub enum AiError {
    Request(reqwest::Error),
    Api { status: u16, message: String },
    InvalidResponse(String),
}

impl fmt::Display for AiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AiError::Request(error) => write!(f, "AI request failed: {error}"),
            AiError::Api { status, message } => {
                write!(f, "AI provider returned HTTP {status}: {message}")
            }
            AiError::InvalidResponse(message) => write!(f, "Invalid AI response: {message}"),
        }
    }
}

impl std::error::Error for AiError {}

impl From<reqwest::Error> for AiError {
    fn from(error: reqwest::Error) -> Self {
        Self::Request(error)
    }
}

pub struct AiClient {
    http: reqwest::Client,
    config: AiConfig,
}

impl AiClient {
    pub fn new(config: AiConfig) -> Self {
        let http = reqwest::Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .build()
            .expect("failed to build the HTTP client");

        Self { http, config }
    }

    pub async fn review_code(&self, code: &str) -> Result<Vec<CodeIssue>, AiError> {
        if code.trim().is_empty() {
            return Ok(Vec::new());
        }

        let url = format!(
            "{}/chat/completions",
            self.config.base_url.trim_end_matches('/')
        );

        let request = ChatRequest {
            model: &self.config.model,
            temperature: 0.0,
            messages: vec![
                ChatMessage {
                    role: "system",
                    content: SYSTEM_PROMPT.to_string(),
                },
                ChatMessage {
                    role: "user",
                    content: format!("Review this Rust code:\n\n```rust\n{code}\n```"),
                },
            ],
        };

        let mut builder = self.http.post(url).json(&request);

        if let Some(api_key) = &self.config.api_key {
            builder = builder.bearer_auth(api_key);
        }

        let response = builder.send().await?;
        let status = response.status();
        let body = response.text().await?;

        if !status.is_success() {
            return Err(AiError::Api {
                status: status.as_u16(),
                message: body,
            });
        }

        let completion: ChatCompletion = serde_json::from_str(&body).map_err(|error| {
            AiError::InvalidResponse(format!("unexpected chat completion response: {error}"))
        })?;

        let content = completion
            .choices
            .into_iter()
            .next()
            .map(|choice| choice.message.content)
            .ok_or_else(|| AiError::InvalidResponse("the model returned no choices".to_string()))?;

        parse_issues(&content, code.lines().count())
    }
}

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    temperature: f32,
    messages: Vec<ChatMessage>,
}

#[derive(Serialize)]
struct ChatMessage {
    role: &'static str,
    content: String,
}

#[derive(Deserialize)]
struct ChatCompletion {
    #[serde(default)]
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: Message,
}

#[derive(Deserialize)]
struct Message {
    #[serde(default)]
    content: String,
}

#[derive(Deserialize)]
struct AiReview {
    #[serde(default)]
    issues: Vec<AiIssue>,
}

#[derive(Deserialize)]
struct AiIssue {
    #[serde(default)]
    line: usize,
    #[serde(default = "default_severity")]
    severity: String,
    #[serde(default)]
    message: String,
    #[serde(default)]
    suggestion: String,
}

fn default_severity() -> String {
    "warning".to_string()
}

fn parse_issues(content: &str, total_lines: usize) -> Result<Vec<CodeIssue>, AiError> {
    let json = extract_json(content).ok_or_else(|| {
        AiError::InvalidResponse(format!(
            "no JSON object found in the model output: {content}"
        ))
    })?;

    let review: AiReview = serde_json::from_str(json)
        .map_err(|error| AiError::InvalidResponse(format!("invalid review JSON: {error}")))?;

    let max_line = total_lines.max(1);

    Ok(review
        .issues
        .into_iter()
        .map(|issue| CodeIssue {
            line: issue.line.clamp(1, max_line),
            serenity: issue.severity,
            message: issue.message,
            suggestion: issue.suggestion,
        })
        .collect())
}

fn extract_json(content: &str) -> Option<&str> {
    let start = content.find('{')?;
    let end = content.rfind('}')?;

    (end > start).then(|| &content[start..=end])
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn resolve_from(pairs: &[(&str, &str)]) -> AiConfig {
        let vars: HashMap<&str, &str> = pairs.iter().copied().collect();

        AiConfig::resolve(|name| vars.get(name).map(|value| value.to_string()))
    }

    #[test]
    fn uses_openai_by_default() {
        let config = resolve_from(&[]);

        assert_eq!(config.base_url, DEFAULT_BASE_URL);
        assert_eq!(config.model, DEFAULT_MODEL);
        assert_eq!(config.api_key, None);
    }

    #[test]
    fn switches_to_opencode_zen_with_opencode_key() {
        let config = resolve_from(&[("OPENCODE_API_KEY", "zen-key")]);

        assert_eq!(config.base_url, OPENCODE_ZEN_BASE_URL);
        assert_eq!(config.model, OPENCODE_ZEN_DEFAULT_MODEL);
        assert_eq!(config.api_key.as_deref(), Some("zen-key"));
    }

    #[test]
    fn prefers_openai_key_over_opencode_key() {
        let config = resolve_from(&[
            ("AI_API_KEY", "openai-key"),
            ("OPENCODE_API_KEY", "zen-key"),
        ]);

        assert_eq!(config.base_url, DEFAULT_BASE_URL);
        assert_eq!(config.api_key.as_deref(), Some("openai-key"));
    }

    #[test]
    fn explicit_base_url_and_model_override_presets() {
        let config = resolve_from(&[
            ("OPENCODE_API_KEY", "zen-key"),
            ("AI_BASE_URL", "http://localhost:11434/v1"),
            ("AI_MODEL", "llama3.1"),
        ]);

        assert_eq!(config.base_url, "http://localhost:11434/v1");
        assert_eq!(config.model, "llama3.1");
        assert_eq!(config.api_key.as_deref(), Some("zen-key"));
    }
}
