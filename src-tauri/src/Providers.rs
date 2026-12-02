//! HTTP adapters for Gemini, OpenAI-compatible endpoints, Anthropic and Ollama.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::time::Duration;

/// Default per-request timeout (large models on long batches can be slow).
pub const Timeout: Duration = Duration::from_secs(180);

const Gemini_Application_Programming_Interface_Base: &str =
    "https://generativelanguage.googleapis.com/v1beta/models";
const Openai_Application_Programming_Interface_Base: &str = "https://api.openai.com/v1";
const Anthropic_Application_Programming_Interface_Base: &str = "https://api.anthropic.com";
const Ollama_Application_Programming_Interface_Base: &str = "http://127.0.0.1:11434";

/// Connection/settings for one provider, as sent by the frontend.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Provider_Cfg {
    pub id: String,
    #[serde(default)]
    pub application_programming_interface_key: String,
    #[serde(default)]
    pub base_uniform_resource_locator: String,
    pub model: String,
}

impl Provider_Cfg {
    /// Test convenience constructor (only used by the generate.rs test suite).
    #[cfg(test)]
    pub fn new(
        id: &str,
        application_programming_interface_key: &str,
        base_uniform_resource_locator: &str,
        model: &str,
    ) -> Self {
        Self {
            id: id.to_string(),
            application_programming_interface_key: application_programming_interface_key
                .to_string(),
            base_uniform_resource_locator: base_uniform_resource_locator.to_string(),
            model: model.to_string(),
        }
    }
}

// ───────────────────────────── adapter ─────────────────────────────

pub enum Adapter {
    Gemini(Provider_Cfg),
    Open_Ai(Provider_Cfg),
    Anthropic(Provider_Cfg),
    Ollama(Provider_Cfg),
}

impl Adapter {
    pub fn new(cfg: Provider_Cfg) -> Result<Self, String> {
        match cfg.id.trim().to_lowercase().as_str() {
            "gemini" => Ok(Self::Gemini(cfg)),
            "openai" => Ok(Self::Open_Ai(cfg)),
            "anthropic" => Ok(Self::Anthropic(cfg)),
            "ollama" => Ok(Self::Ollama(cfg)),
            other => Err(format!(
                "Unknown AI provider « {other} ». Choose Gemini, OpenAI, Anthropic or Ollama."
            )),
        }
    }

    pub fn cfg(&self) -> &Provider_Cfg {
        match self {
            Self::Gemini(c) | Self::Open_Ai(c) | Self::Anthropic(c) | Self::Ollama(c) => c,
        }
    }

    pub fn model(&self) -> &str {
        self.cfg().model.trim()
    }

    /// Ollama runs locally and needs no key; every remote provider does.
    pub fn needs_key(&self) -> bool {
        !matches!(self, Self::Ollama(_))
    }

    /// Requests one completion; `strict` selects the strict output schema.
    pub async fn complete(
        &self,
        client: &reqwest::Client,
        system: &str,
        user: &str,
        Schema: &Value,
        strict: bool,
    ) -> Result<String, String> {
        match self {
            Self::Gemini(cfg) => Gemini_Complete(client, cfg, system, user, Schema, strict).await,
            Self::Open_Ai(cfg) => Openai_Complete(client, cfg, system, user, Schema, strict).await,
            Self::Anthropic(cfg) => {
                Anthropic_Complete(client, cfg, system, user, Schema, strict).await
            }
            Self::Ollama(cfg) => Ollama_Complete(client, cfg, system, user, Schema, strict).await,
        }
    }
}

// ───────────────────────────── Google Gemini ─────────────────────────────

async fn Gemini_Complete(
    client: &reqwest::Client,
    cfg: &Provider_Cfg,
    system: &str,
    user: &str,
    Schema: &Value,
    strict: bool,
) -> Result<String, String> {
    let base = if cfg.base_uniform_resource_locator.trim().is_empty() {
        Gemini_Application_Programming_Interface_Base
    } else {
        cfg.base_uniform_resource_locator
            .trim()
            .trim_end_matches('/')
    };
    let url = format!("{}/{}:generateContent", base, cfg.model.trim());

    let body = json!({
        "contents": [{ "role": "user", "parts": [{ "text": user }] }],
        "systemInstruction": { "parts": [{ "text": system }] },
        "generationConfig": {
            "temperature": 0.95,
            "topP": 0.95,
            "maxOutputTokens": 32768,
            "responseMimeType": "application/json",
            "responseSchema": Schema,
        }
    });

    let resp = client
        .post(&url)
        .header(
            "x-goog-api-key",
            cfg.application_programming_interface_key.trim(),
        )
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|e| Network_Error(&e))?;

    let status = resp.status().as_u16();
    let text = resp.text().await.unwrap_or_default();
    if !(200..300).contains(&status) {
        return Err(Http_Error(status, &text, &cfg.model));
    }

    let v: Value = serde_json::from_str(&text)
        .map_err(|_| "Unreadable response from Gemini (invalid JSON).".to_string())?;

    let _ = strict; // Gemini honours the schema itself.
    Gemini_Extract(&v)
}

/// Extracts the model text from a response and reports blocked or truncated answers.
pub fn Gemini_Extract(v: &Value) -> Result<String, String> {
    if let Some(block) = v
        .pointer("/promptFeedback/blockReason")
        .and_then(|x| x.as_str())
    {
        return Err(format!(
            "Request blocked by the Gemini safety filters ({block})."
        ));
    }

    let mut out = String::new();
    if let Some(parts) = v
        .pointer("/candidates/0/content/parts")
        .and_then(|x| x.as_array())
    {
        for p in parts {
            if p.get("thought").and_then(|x| x.as_bool()) == Some(true) {
                continue;
            }
            if let Some(t) = p.get("text").and_then(|x| x.as_str()) {
                out.push_str(t);
                break;
            }
        }
    }

    if out.trim().is_empty() {
        let finish = v
            .pointer("/candidates/0/finishReason")
            .and_then(|x| x.as_str())
            .unwrap_or("unknown");
        return match finish {
            "MAX_TOKENS" => Err(
                "The model's answer was truncated (token limit). Reduce the number of questions per generation."
                    .into(),
            ),
            "SAFETY" | "PROHIBITED_CONTENT" | "RECITATION" => {
                Err("The answer was blocked by the Gemini safety filters.".into())
            }
            other => Err(format!("Empty answer from the model (finishReason: {other}).")),
        };
    }
    Ok(out)
}

// ───────────────────────────── OpenAI (and compatible) ─────────────────────────────

/// POST `{baseUniformResourceLocator}/chat/completions` for OpenAI, OpenRouter, Groq, LM Studio and more.
async fn Openai_Complete(
    client: &reqwest::Client,
    cfg: &Provider_Cfg,
    system: &str,
    user: &str,
    Schema: &Value,
    strict: bool,
) -> Result<String, String> {
    let base = if cfg.base_uniform_resource_locator.trim().is_empty() {
        Openai_Application_Programming_Interface_Base
    } else {
        cfg.base_uniform_resource_locator
            .trim()
            .trim_end_matches('/')
    };
    let url = format!("{base}/chat/completions");

    // Three passes: strict json_schema → json_object → plain text request.
    let mut mode = if strict { 0 } else { 1 };

    loop {
        let response_format = match mode {
            0 => json!({
                "type": "json_schema",
                "json_schema": { "name": "questions", "strict": true, "schema": Openai_Strict(Schema) }
            }),
            1 => json!({ "type": "json_object" }),
            _ => Value::Null,
        };

        let mut body = json!({
            "model": cfg.model.trim(),
            "temperature": 0.95,
            "messages": [
                { "role": "system", "content": system },
                { "role": "user", "content": user }
            ],
        });
        if !response_format.is_null() {
            body["response_format"] = response_format;
        }

        let resp = client
            .post(&url)
            .bearer_auth(cfg.application_programming_interface_key.trim())
            .json(&body)
            .send()
            .await
            .map_err(|e| Network_Error(&e))?;

        let status = resp.status().as_u16();
        let text = resp.text().await.unwrap_or_default();

        if !(200..300).contains(&status) {
            let lower = text.to_lowercase();
            let schema_related = lower.contains("response_format")
                || lower.contains("json_schema")
                || lower.contains("schema")
                || lower.contains("strict");
            if status == 400 && schema_related && mode < 2 {
                mode += 1;
                continue;
            }
            return Err(Http_Error(status, &text, &cfg.model));
        }

        match Openai_Content(&text) {
            Ok(content) if !content.trim().is_empty() => return Ok(content),
            Ok(_) => {
                if mode < 2 {
                    mode += 1;
                    continue;
                }
                return Err("Empty answer from the model.".into());
            }
            Err(e) => return Err(e),
        }
    }
}

/// OpenAI's strict mode requires `additionalProperties: false` at every level.
fn Openai_Strict(Schema: &Value) -> Value {
    let mut s = Schema.clone();
    if let Some(obj) = s.as_object_mut() {
        obj.insert("additionalProperties".into(), json!(false));
    }
    s
}

fn Openai_Content(body: &str) -> Result<String, String> {
    let v: Value = serde_json::from_str(body).map_err(|_| {
        "Unreadable response from the application programming interface (invalid JSON).".to_string()
    })?;

    // Surface provider-level errors delivered with HTTP 200.
    if let Some(err) = v.get("error") {
        let msg = err
            .get("message")
            .and_then(|m| m.as_str())
            .unwrap_or("unknown error");
        return Err(format!("Application programming interface error: {msg}"));
    }

    let content = v.pointer("/choices/0/message/content");
    match content {
        Some(Value::String(s)) => Ok(s.clone()),
        // Some compatible servers return an array of content parts.
        Some(Value::Array(parts)) => {
            let mut out = String::new();
            for p in parts {
                if let Some(t) = p.get("text").and_then(|x| x.as_str()) {
                    out.push_str(t);
                }
            }
            Ok(out)
        }
        _ => Err("No content in the application programming interface response.".into()),
    }
}

// ───────────────────────────── Anthropic (Claude) ─────────────────────────────

async fn Anthropic_Complete(
    client: &reqwest::Client,
    cfg: &Provider_Cfg,
    system: &str,
    user: &str,
    Schema: &Value,
    strict: bool,
) -> Result<String, String> {
    let base = if cfg.base_uniform_resource_locator.trim().is_empty() {
        Anthropic_Application_Programming_Interface_Base
    } else {
        cfg.base_uniform_resource_locator
            .trim()
            .trim_end_matches('/')
    };
    let url = format!("{base}/v1/messages");

    // Two passes: forced tool call → plain text request.
    let mut mode = if strict { 0 } else { 1 };

    loop {
        let mut body = json!({
            "model": cfg.model.trim(),
            "max_tokens": 16384,
            "system": system,
            "messages": [{ "role": "user", "content": user }],
        });
        if mode == 0 {
            body["tools"] = json!([{
                "name": "emit_questions",
                "description": "Return the requested multiple-choice questions as structured data.",
                "input_schema": Schema,
            }]);
            body["tool_choice"] = json!({ "type": "tool", "name": "emit_questions" });
        }

        let resp = client
            .post(&url)
            .header(
                "x-api-key",
                cfg.application_programming_interface_key.trim(),
            )
            .header("anthropic-version", "2023-06-01")
            .json(&body)
            .send()
            .await
            .map_err(|e| Network_Error(&e))?;

        let status = resp.status().as_u16();
        let text = resp.text().await.unwrap_or_default();

        if !(200..300).contains(&status) {
            let lower = text.to_lowercase();
            let tool_related = lower.contains("tool") || lower.contains("input_schema");
            if status == 400 && tool_related && mode == 0 {
                mode = 1;
                continue;
            }
            return Err(Http_Error(status, &text, &cfg.model));
        }

        match Anthropic_Content(&text) {
            Ok(content) if !content.trim().is_empty() => return Ok(content),
            Ok(_) => return Err("Empty answer from the model.".into()),
            Err(e) => return Err(e),
        }
    }
}

fn Anthropic_Content(body: &str) -> Result<String, String> {
    let v: Value = serde_json::from_str(body).map_err(|_| {
        "Unreadable response from the application programming interface (invalid JSON).".to_string()
    })?;

    if let Some(err) = v.get("error") {
        let msg = err
            .get("message")
            .and_then(|m| m.as_str())
            .unwrap_or("unknown error");
        return Err(format!("Application programming interface error: {msg}"));
    }

    let blocks = v
        .pointer("/content")
        .and_then(|c| c.as_array())
        .ok_or_else(|| {
            "No content in the application programming interface response.".to_string()
        })?;

    // Preferred path: the forced tool call carries the structured payload.
    for b in blocks {
        if b.get("type").and_then(|t| t.as_str()) == Some("tool_use") {
            if let Some(input) = b.get("input") {
                return serde_json::to_string(input)
                    .map_err(|e| format!("Unreadable tool payload ({e})."));
            }
        }
    }
    // Fallback: plain text answer.
    let mut out = String::new();
    for b in blocks {
        if b.get("type").and_then(|t| t.as_str()) == Some("text") {
            if let Some(t) = b.get("text").and_then(|x| x.as_str()) {
                out.push_str(t);
            }
        }
    }
    Ok(out)
}

// ───────────────────────────── Ollama (local) ─────────────────────────────

async fn Ollama_Complete(
    client: &reqwest::Client,
    cfg: &Provider_Cfg,
    system: &str,
    user: &str,
    Schema: &Value,
    strict: bool,
) -> Result<String, String> {
    let base = if cfg.base_uniform_resource_locator.trim().is_empty() {
        Ollama_Application_Programming_Interface_Base
    } else {
        cfg.base_uniform_resource_locator
            .trim()
            .trim_end_matches('/')
    };
    let url = format!("{base}/api/chat");

    // Two passes: schema-constrained decoding → plain JSON mode.
    let mut mode = if strict { 0 } else { 1 };

    loop {
        // `format` accepts either a JSON schema object or the literal "json".
        let format = if mode == 0 {
            Schema.clone()
        } else {
            json!("json")
        };
        let body = json!({
            "model": cfg.model.trim(),
            "stream": false,
            "messages": [
                { "role": "system", "content": system },
                { "role": "user", "content": user }
            ],
            "format": format,
        });

        let mut Req = client.post(&url).json(&body);
        if !cfg.application_programming_interface_key.trim().is_empty() {
            Req = Req.bearer_auth(cfg.application_programming_interface_key.trim());
        }
        let resp = Req.send().await.map_err(|e| Network_Error(&e))?;

        let status = resp.status().as_u16();
        let text = resp.text().await.unwrap_or_default();

        if !(200..300).contains(&status) {
            let lower = text.to_lowercase();
            if status == 400 && lower.contains("format") && mode == 0 {
                mode = 1;
                continue;
            }
            return Err(Http_Error(status, &text, &cfg.model));
        }

        let v: Value = serde_json::from_str(&text)
            .map_err(|_| "Unreadable response from Ollama (invalid JSON).".to_string())?;

        if let Some(err) = v.get("error") {
            let msg = err.as_str().unwrap_or("unknown error");
            return Err(format!("Ollama error: {msg}"));
        }

        let content = v
            .pointer("/message/content")
            .and_then(|c| c.as_str())
            .unwrap_or_default();
        if content.trim().is_empty() {
            if mode == 0 {
                mode = 1;
                continue;
            }
            return Err(
                "Empty answer from the model. Is the model pulled (`ollama pull …`)?".into(),
            );
        }
        return Ok(content.to_string());
    }
}

// ───────────────────────────── error mapping ─────────────────────────────

pub fn Network_Error(e: &reqwest::Error) -> String {
    if e.is_timeout() {
        "Timeout: the AI provider took too long to answer. Try again.".into()
    } else if e.is_connect() {
        "Could not connect to the AI provider. Check your Internet connection (and that Ollama is running, if you use it).".into()
    } else if e.is_body() || e.is_decode() {
        "Incomplete response from the AI provider. Try again.".into()
    } else {
        format!("Network error: {e}")
    }
}

/// Maps a non-2xx HTTP answer to a short, user-facing error message.
pub fn Http_Error(status: u16, body: &str, model: &str) -> String {
    let lower = body.to_lowercase();
    let snippet = Sanitize(body);

    if status == 400
        && (lower.contains("application programming interface key")
            || lower.contains("api key")
            || lower.contains("application_programming_interface_key")
            || lower.contains("x-goog-api-key")
            || lower.contains("authorization"))
    {
        return "Invalid application programming interface key. Check the key in the settings."
            .into();
    }
    if status == 401 || status == 403 {
        return "Application programming interface key refused (access denied). Check your key and your project quotas.".into();
    }
    if status == 404
        || lower.contains("not found")
        || lower.contains("model_not_found")
        || lower.contains("no such model")
    {
        return format!("Model not found: « {model} ». Pick another model.");
    }
    if status == 429
        || lower.contains("quota")
        || lower.contains("resource_exhausted")
        || lower.contains("rate limit")
    {
        return "Rate limit or quota reached. Wait a few minutes before retrying.".into();
    }
    if status >= 500 {
        return "The AI service is temporarily unavailable. Try again in a moment.".into();
    }
    format!("HTTP {status}: {snippet}")
}

/// Compacts an error body for display and masks any application programming interface key it may contain.
pub fn Sanitize(body: &str) -> String {
    let mut out = String::with_capacity(body.len().min(400));
    let chars: Vec<char> = body.replace('\n', " ").chars().collect();
    let mut i = 0;
    while i < chars.len() {
        // Start of a Google application programming interface key: "AIza" + alphanumeric characters.
        if chars[i] == 'A' && chars[i + 1..].starts_with(&['I', 'z', 'a']) {
            let mut j = i + 4;
            while j < chars.len() && chars[j].is_ascii_alphanumeric() {
                j += 1;
            }
            if j - i >= 20 {
                out.push_str("[key hidden]");
                i = j;
                continue;
            }
        }
        out.push(chars[i]);
        if out.len() >= 400 {
            out.push('…');
            break;
        }
        i += 1;
    }
    if out.trim().is_empty() {
        "empty response".to_string()
    } else {
        out
    }
}
