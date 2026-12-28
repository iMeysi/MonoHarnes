use crate::models::{ProviderKind, Settings};
use serde_json::{json, Value};
use std::time::Duration;

pub const NVIDIA_POPULAR_MODELS: &[&str] = &[
    "qwen/qwen2.5-coder-32b-instruct",
    "deepseek-ai/deepseek-r1",
    "meta/llama-3.3-70b-instruct",
    "nvidia/llama-3.1-nemotron-70b-instruct",
    "mistralai/codestral-22b-instruct-v0.1",
    "qwen/qwq-32b",
];

#[derive(Debug, Clone)]
pub struct LlmResponse {
    pub content: String,
    pub reasoning: String,
    pub resolved_google_model: Option<String>,
}

fn build_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(20))
        .timeout_read(Duration::from_secs(120))
        .build()
}

pub fn detect_provider_from_key(key: &str) -> Option<ProviderKind> {
    let k = key.trim();
    if k.starts_with("nvapi-") {
        Some(ProviderKind::Nvidia)
    } else if k.starts_with("AIza") {
        Some(ProviderKind::Google)
    } else if k.starts_with("sk-or-") {
        Some(ProviderKind::OpenRouter)
    } else if k.starts_with("gsk_") {
        Some(ProviderKind::Groq)
    } else if k.starts_with("sk-ant-") {
        Some(ProviderKind::Anthropic)
    } else if k.starts_with("xai-") {
        Some(ProviderKind::Xai)
    } else {
        None
    }
}

pub fn parse_api_error(raw: &str) -> String {
    if let Ok(v) = serde_json::from_str::<Value>(raw) {
        if let Some(msg) = v
            .get("error")
            .and_then(|e| e.get("message").or(Some(e)))
            .and_then(|m| m.as_str())
        {
            return msg.to_string();
        }
        if let Some(msg) = v.get("message").and_then(|m| m.as_str()) {
            return msg.to_string();
        }
        if let Some(msg) = v.get("detail").and_then(|m| m.as_str()) {
            return msg.to_string();
        }
    }
    raw.chars().take(300).collect()
}

fn trim_base(settings: &Settings) -> String {
    let b = settings.base_url.trim();
    let base = if b.is_empty() {
        settings.provider.default_base_url()
    } else {
        b
    };
    base.trim_end_matches('/').to_string()
}

pub fn fetch_models(settings: &Settings) -> Result<Vec<String>, String> {
    let agent = build_agent();
    let key = settings.api_key.trim();

    if settings.provider.needs_api_key() && key.is_empty() {
        return Err(format!(
            "API key is required for {}.",
            settings.provider.display_name()
        ));
    }

    match settings.provider {
        ProviderKind::Google => {
            let url = format!(
                "https://generativelanguage.googleapis.com/v1beta/models?key={}",
                key
            );
            let resp = agent.get(&url).call().map_err(map_ureq_err)?;
            let body = resp.into_string().map_err(|e| e.to_string())?;
            let v: Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;
            let mut out = Vec::new();
            if let Some(arr) = v.get("models").and_then(|m| m.as_array()) {
                for m in arr {
                    let supports_gen = m
                        .get("supportedGenerationMethods")
                        .and_then(|x| x.as_array())
                        .map(|methods| {
                            methods
                                .iter()
                                .any(|s| s.as_str() == Some("generateContent"))
                        })
                        .unwrap_or(false);
                    if supports_gen {
                        if let Some(name) = m.get("name").and_then(|n| n.as_str()) {
                            out.push(name.trim_start_matches("models/").to_string());
                        }
                    }
                }
            }
            if out.is_empty() {
                Err("Connected, but no generateContent models were returned.".to_string())
            } else {
                Ok(out)
            }
        }
        ProviderKind::Anthropic => Ok(vec![
            "claude-sonnet-4-20250514".to_string(),
            "claude-3-7-sonnet-latest".to_string(),
            "claude-3-5-sonnet-latest".to_string(),
            "claude-3-5-haiku-latest".to_string(),
        ]),
        _ => {
            let base = trim_base(settings);
            let url = format!("{}/models", base);
            let mut req = agent.get(&url).set("User-Agent", "MonoAI-Rust/3.0");
            if !key.is_empty() {
                req = req.set("Authorization", &format!("Bearer {}", key));
            }
            let resp = req.call().map_err(map_ureq_err)?;
            let body = resp.into_string().map_err(|e| e.to_string())?;
            let v: Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;
            let mut models: Vec<String> = Vec::new();
            let list = v
                .get("data")
                .and_then(|d| d.as_array())
                .or_else(|| v.get("models").and_then(|d| d.as_array()));
            if let Some(arr) = list {
                for item in arr {
                    if let Some(id) = item
                        .get("id")
                        .or_else(|| item.get("name"))
                        .and_then(|x| x.as_str())
                    {
                        models.push(id.to_string());
                    }
                }
            }
            if settings.provider == ProviderKind::Nvidia {
                let non_chat_keywords = [
                    "embed", "rerank", "clip", "stable-diffusion", "flux",
                    "whisper", "parakeet", "riva", "canary", "e5-", "bge-",
                    "deplot", "kosmos", "corrdiff", "fourcast", "alphafold",
                    "esm", "molmim", "diffdock", "guard", "parse", "ocr",
                    "retriever", "edify", "trellis", "cosmos-predict",
                ];
                let chat_models: Vec<String> = models
                    .into_iter()
                    .filter(|m| {
                        let low = m.to_lowercase();
                        !non_chat_keywords.iter().any(|kw| low.contains(kw))
                    })
                    .collect();
                let mut prioritized: Vec<String> = NVIDIA_POPULAR_MODELS
                    .iter()
                    .filter(|m| chat_models.iter().any(|x| x == *m))
                    .map(|m| (*m).to_string())
                    .collect();
                for m in chat_models {
                    if !prioritized.contains(&m) {
                        prioritized.push(m);
                    }
                }
                if prioritized.is_empty() {
                    prioritized = NVIDIA_POPULAR_MODELS
                        .iter()
                        .map(|m| (*m).to_string())
                        .collect();
                }
                return Ok(prioritized);
            }
            if models.is_empty() {
                Err("Connected, but no models were returned.".to_string())
            } else {
                Ok(models)
            }
        }
    }
}

pub fn call_llm(
    settings: &Settings,
    system_prompt: &str,
    history: &[(String, String)],
) -> Result<LlmResponse, String> {
    let key = settings.api_key.trim();
    if settings.provider.needs_api_key() && key.is_empty() {
        return Err(format!(
            "No API key configured for {}. Open Settings to add your key.",
            settings.provider.display_name()
        ));
    }

    match settings.provider {
        ProviderKind::Google => call_google(settings, system_prompt, history),
        ProviderKind::Anthropic => call_anthropic(settings, system_prompt, history),
        _ => call_openai_compat(settings, system_prompt, history),
    }
}

fn map_ureq_err(err: ureq::Error) -> String {
    match err {
        ureq::Error::Status(code, resp) => {
            let body = resp.into_string().unwrap_or_default();
            format!("HTTP {}: {}", code, parse_api_error(&body))
        }
        ureq::Error::Transport(t) => format!("Network error: {}", t),
    }
}

fn discover_best_google_model(settings: &Settings) -> Option<String> {
    let models = fetch_models(settings).ok()?;
    let preferred = [
        "gemini-3.8-flash",
        "gemini-3-flash",
        "gemini-3-pro",
        "gemini-2.5-flash",
        "gemini-2.5-pro",
        "gemini-2.0-flash",
    ];
    for pref in preferred {
        if let Some(found) = models.iter().find(|m| m.contains(pref)) {
            return Some(found.clone());
        }
    }
    models.into_iter().next()
}

fn extract_suggested_google_model(err_text: &str, current: &str) -> Option<String> {
    let mut idx = 0;
    while let Some(pos) = err_text[idx..].find("models/") {
        let start = idx + pos + 7;
        let rest = &err_text[start..];
        let end = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-'))
            .unwrap_or(rest.len());
        let cand = &rest[..end];
        if !cand.is_empty() && cand != current {
            return Some(cand.to_string());
        }
        idx = start + end;
    }
    None
}

fn call_google(
    settings: &Settings,
    system_prompt: &str,
    history: &[(String, String)],
) -> Result<LlmResponse, String> {
    let agent = build_agent();
    let key = settings.api_key.trim();

    let tier_default = match settings.mono_tier.as_str() {
        "Mono 3 Pro" => "gemini-2.5-pro",
        "Mono 2.5 Lite" => "gemini-2.0-flash-lite",
        _ => "gemini-2.5-flash",
    };

    let mut model = if !settings.custom_model.trim().is_empty() {
        settings.custom_model.trim().trim_start_matches("models/").to_string()
    } else if !settings.active_google_model.trim().is_empty() {
        settings.active_google_model.trim().trim_start_matches("models/").to_string()
    } else {
        tier_default.to_string()
    };

    let contents: Vec<Value> = history
        .iter()
        .map(|(role, content)| {
            json!({
                "role": if role == "user" { "user" } else { "model" },
                "parts": [{ "text": content }]
            })
        })
        .collect();

    let payload = json!({
        "system_instruction": { "parts": [{ "text": system_prompt }] },
        "contents": contents,
        "generationConfig": { "temperature": settings.temperature }
    });
    let payload_str = payload.to_string();

    let send_once = |m_name: &str| -> Result<String, (u16, String)> {
        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
            m_name, key
        );
        match agent
            .post(&url)
            .set("Content-Type", "application/json")
            .send_string(&payload_str)
        {
            Ok(resp) => resp.into_string().map_err(|e| (0, e.to_string())),
            Err(ureq::Error::Status(code, resp)) => {
                Err((code, resp.into_string().unwrap_or_default()))
            }
            Err(ureq::Error::Transport(t)) => Err((0, t.to_string())),
        }
    };

    let mut resolved: Option<String> = None;
    let body = match send_once(&model) {
        Ok(b) => b,
        Err((code, err_text)) => {
            let fallback = extract_suggested_google_model(&err_text, &model)
                .or_else(|| discover_best_google_model(settings));
            if let Some(alt) = fallback {
                if alt != model {
                    model = alt.clone();
                    resolved = Some(alt);
                    send_once(&model)
                        .map_err(|(c, e)| format!("HTTP {}: {}", c, parse_api_error(&e)))?
                } else {
                    return Err(format!("HTTP {}: {}", code, parse_api_error(&err_text)));
                }
            } else {
                return Err(format!("HTTP {}: {}", code, parse_api_error(&err_text)));
            }
        }
    };

    let v: Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    let mut text = String::new();
    if let Some(parts) = v
        .get("candidates")
        .and_then(|c| c.get(0))
        .and_then(|c| c.get("content"))
        .and_then(|c| c.get("parts"))
        .and_then(|p| p.as_array())
    {
        for p in parts {
            if let Some(t) = p.get("text").and_then(|x| x.as_str()) {
                text.push_str(t);
            }
        }
    }
    if text.is_empty() {
        return Err("Empty response returned by Google API.".to_string());
    }
    Ok(LlmResponse {
        content: text,
        reasoning: String::new(),
        resolved_google_model: resolved,
    })
}

fn call_anthropic(
    settings: &Settings,
    system_prompt: &str,
    history: &[(String, String)],
) -> Result<LlmResponse, String> {
    let agent = build_agent();
    let base = trim_base(settings);
    let model = if !settings.custom_model.trim().is_empty() {
        settings.custom_model.trim().to_string()
    } else {
        ProviderKind::Anthropic.default_model().to_string()
    };

    let messages: Vec<Value> = history
        .iter()
        .map(|(role, content)| {
            json!({
                "role": if role == "user" { "user" } else { "assistant" },
                "content": content
            })
        })
        .collect();

    let payload = json!({
        "model": model,
        "max_tokens": 4096,
        "system": system_prompt,
        "messages": messages,
    });

    let resp = agent
        .post(&format!("{}/messages", base))
        .set("Content-Type", "application/json")
        .set("x-api-key", settings.api_key.trim())
        .set("anthropic-version", "2023-06-01")
        .send_string(&payload.to_string())
        .map_err(map_ureq_err)?;

    let body = resp.into_string().map_err(|e| e.to_string())?;
    let v: Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    let mut text = String::new();
    if let Some(arr) = v.get("content").and_then(|c| c.as_array()) {
        for block in arr {
            if let Some(t) = block.get("text").and_then(|x| x.as_str()) {
                text.push_str(t);
            }
        }
    }
    Ok(LlmResponse {
        content: text,
        reasoning: String::new(),
        resolved_google_model: None,
    })
}

fn call_openai_compat(
    settings: &Settings,
    system_prompt: &str,
    history: &[(String, String)],
) -> Result<LlmResponse, String> {
    let agent = build_agent();
    let base = trim_base(settings);
    let key = settings.api_key.trim();

    let mut model = if !settings.custom_model.trim().is_empty() {
        settings.custom_model.trim().to_string()
    } else {
        settings.provider.default_model().to_string()
    };

    if model.is_empty() {
        let fetched = fetch_models(settings)?;
        model = fetched
            .into_iter()
            .next()
            .ok_or_else(|| "No active model found on provider.".to_string())?;
    }

    let mut messages = vec![json!({ "role": "system", "content": system_prompt })];
    for (role, content) in history {
        messages.push(json!({
            "role": if role == "user" { "user" } else { "assistant" },
            "content": content
        }));
    }

    let payload = json!({
        "model": model,
        "messages": messages,
        "temperature": settings.temperature,
        "max_tokens": 4096,
        "stream": false
    });

    let mut req = agent
        .post(&format!("{}/chat/completions", base))
        .set("Content-Type", "application/json")
        .set("User-Agent", "MonoAI-Rust/3.0");
    if !key.is_empty() {
        req = req.set("Authorization", &format!("Bearer {}", key));
    }
    if settings.provider == ProviderKind::OpenRouter {
        req = req
            .set("HTTP-Referer", "https://monoai.app")
            .set("X-Title", "MonoAI Rust Harness");
    }

    let resp = req
        .send_string(&payload.to_string())
        .map_err(map_ureq_err)?;
    let body = resp.into_string().map_err(|e| e.to_string())?;
    let v: Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;

    let msg = v
        .get("choices")
        .and_then(|c| c.get(0))
        .and_then(|c| c.get("message"));

    let mut content = match msg.and_then(|m| m.get("content")) {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(arr)) => arr
            .iter()
            .filter_map(|part| part.get("text").and_then(|t| t.as_str()))
            .collect::<Vec<_>>()
            .join(""),
        _ => String::new(),
    };

    let reasoning = msg
        .and_then(|m| m.get("reasoning_content").or_else(|| m.get("reasoning")))
        .and_then(|r| r.as_str())
        .unwrap_or("")
        .to_string();

    if content.trim().is_empty() && !reasoning.trim().is_empty() {
        content = reasoning.clone();
    }

    if content.trim().is_empty() && reasoning.trim().is_empty() {
        return Err("Empty response returned by model.".to_string());
    }

    Ok(LlmResponse {
        content,
        reasoning,
        resolved_google_model: None,
    })
}
