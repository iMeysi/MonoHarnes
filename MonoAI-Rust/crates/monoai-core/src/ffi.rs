use crate::harness::{compute_unified_diff, lint_file, run_harness_turn, run_simple_chat_turn};
use crate::models::{
    load_state_from_path, now_ms, save_state_to_path, AppState, EffortLevel, HarnessMode, ProviderKind,
};
use crate::providers::{detect_provider_from_key, fetch_models};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

struct Runtime {
    state_path: PathBuf,
    state: AppState,
}

static RUNTIME: OnceLock<Mutex<Runtime>> = OnceLock::new();

fn with_runtime<F>(f: F) -> Value
where
    F: FnOnce(&mut Runtime) -> Value,
{
    let lock = RUNTIME.get_or_init(|| {
        Mutex::new(Runtime {
            state_path: PathBuf::from("monoai_state.json"),
            state: AppState::default(),
        })
    });
    match lock.lock() {
        Ok(mut rt) => f(&mut rt),
        Err(_) => json!({ "ok": false, "error": "Runtime mutex poisoned" }),
    }
}

pub fn handle_rpc_json(req_str: &str) -> String {
    let req: Value = match serde_json::from_str(req_str) {
        Ok(v) => v,
        Err(e) => return json!({ "ok": false, "error": format!("Invalid JSON: {}", e) }).to_string(),
    };
    let action = req.get("action").and_then(|a| a.as_str()).unwrap_or("");
    let resp = with_runtime(|rt| dispatch_action(rt, action, &req));
    resp.to_string()
}

fn dispatch_action(rt: &mut Runtime, action: &str, req: &Value) -> Value {
    match action {
        "init" => {
            if let Some(dir) = req.get("dataDir").and_then(|d| d.as_str()) {
                rt.state_path = PathBuf::from(dir).join("monoai_rust_state.json");
                rt.state = load_state_from_path(&rt.state_path);
            }
            json!({ "ok": true, "state": &rt.state })
        }
        "get_state" => json!({ "ok": true, "state": &rt.state }),
        "detect_provider" => {
            let key = req.get("apiKey").and_then(|x| x.as_str()).unwrap_or("");
            let detected = detect_provider_from_key(key).map(|p| p.key_name());
            json!({ "ok": true, "provider": detected })
        }
        "save_settings" => {
            if let Some(p) = req.get("provider").and_then(|x| x.as_str()) {
                rt.state.settings.provider = ProviderKind::from_key_name(p);
            }
            if let Some(k) = req.get("apiKey").and_then(|x| x.as_str()) {
                rt.state.settings.api_key = k.trim().to_string();
            }
            if let Some(u) = req.get("baseUrl").and_then(|x| x.as_str()) {
                rt.state.settings.base_url = if u.trim().is_empty() {
                    rt.state.settings.provider.default_base_url().to_string()
                } else {
                    u.trim().to_string()
                };
            }
            if let Some(m) = req.get("customModel").and_then(|x| x.as_str()) {
                rt.state.settings.custom_model = m.trim().to_string();
            }
            if let Some(mode) = req.get("harnessMode").and_then(|x| x.as_str()) {
                rt.state.settings.harness_mode = HarnessMode::from_str_name(mode);
            }
            if let Some(ar) = req.get("autoRun").and_then(|x| x.as_bool()) {
                rt.state.settings.auto_run = ar;
            }
            if let Some(th) = req.get("thinking").and_then(|x| x.as_bool()) {
                rt.state.settings.thinking = th;
            }
            if let Some(t) = req.get("temperature").and_then(|x| x.as_f64()) {
                rt.state.settings.temperature = (t as f32).clamp(0.0, 1.5);
            }
            if let Some(ms) = req.get("maxSteps").and_then(|x| x.as_u64()) {
                rt.state.settings.max_steps = (ms as usize).clamp(1, 15);
            }
            if let Some(dm) = req.get("darkMode").and_then(|x| x.as_bool()) {
                rt.state.settings.dark_mode = dm;
            }
            if let Some(ef) = req.get("effects").and_then(|x| x.as_bool()) {
                rt.state.settings.effects = ef;
            }
            if let Some(rtl) = req.get("uiRtl").and_then(|x| x.as_bool()) {
                rt.state.settings.ui_rtl = rtl;
            }
            if let Some(eff) = req.get("effort").and_then(|x| x.as_str()) {
                rt.state.settings.effort = EffortLevel::from_str_name(eff);
            }
            if let Some(v) = req.get("strictArch").and_then(|x| x.as_bool()) {
                rt.state.settings.strict_arch_plugin = v;
            }
            if let Some(v) = req.get("security").and_then(|x| x.as_bool()) {
                rt.state.settings.security_plugin = v;
            }
            if let Some(v) = req.get("bilingual").and_then(|x| x.as_bool()) {
                rt.state.settings.bilingual_plugin = v;
            }
            if let Some(v) = req.get("math").and_then(|x| x.as_bool()) {
                rt.state.settings.math_plugin = v;
            }
            if let Some(sp) = req.get("simplePersona").and_then(|x| x.as_str()) {
                rt.state.settings.simple_persona = sp.trim().to_lowercase();
            }
            rt.state.settings.active_google_model.clear();
            let _ = save_state_to_path(&rt.state_path, &rt.state);
            json!({ "ok": true, "state": &rt.state })
        }
        "fetch_models" => {
            let mut temp = rt.state.settings.clone();
            if let Some(p) = req.get("provider").and_then(|x| x.as_str()) {
                temp.provider = ProviderKind::from_key_name(p);
            }
            if let Some(k) = req.get("apiKey").and_then(|x| x.as_str()) {
                temp.api_key = k.trim().to_string();
            }
            if let Some(u) = req.get("baseUrl").and_then(|x| x.as_str()) {
                temp.base_url = u.trim().to_string();
            }
            match fetch_models(&temp) {
                Ok(models) => json!({ "ok": true, "models": models }),
                Err(e) => json!({ "ok": false, "error": e }),
            }
        }
        "new_chat" => {
            let exit_proj = req.get("exitProject").and_then(|x| x.as_bool()).unwrap_or(false);
            if exit_proj {
                rt.state.active_project_id = None;
            }
            rt.state.active_chat_id = None;
            let _ = save_state_to_path(&rt.state_path, &rt.state);
            json!({ "ok": true, "state": &rt.state })
        }
        "select_chat" => {
            let id = req.get("chatId").and_then(|x| x.as_str()).unwrap_or("");
            if let Some(chat) = rt.state.chats.iter().find(|c| c.id == id) {
                rt.state.active_chat_id = Some(chat.id.clone());
                rt.state.active_project_id = chat.project_id.clone();
                let _ = save_state_to_path(&rt.state_path, &rt.state);
            }
            json!({ "ok": true, "state": &rt.state })
        }
        "rename_chat" => {
            let id = req.get("chatId").and_then(|x| x.as_str()).unwrap_or("");
            let title = req.get("title").and_then(|x| x.as_str()).unwrap_or("");
            rt.state.rename_chat(id, title.to_string());
            let _ = save_state_to_path(&rt.state_path, &rt.state);
            json!({ "ok": true, "state": &rt.state })
        }
        "delete_chat" => {
            let id = req.get("chatId").and_then(|x| x.as_str()).unwrap_or("");
            rt.state.delete_chat(id);
            let _ = save_state_to_path(&rt.state_path, &rt.state);
            json!({ "ok": true, "state": &rt.state })
        }
        "create_project" => {
            let name = req.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let desc = req.get("desc").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let instr = req.get("instructions").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let id = rt.state.create_project(name, desc, instr);
            let _ = save_state_to_path(&rt.state_path, &rt.state);
            json!({ "ok": true, "projectId": id, "state": &rt.state })
        }
        "update_project" => {
            let id = req.get("projectId").and_then(|x| x.as_str()).unwrap_or("");
            let name = req.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let desc = req.get("desc").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let instr = req.get("instructions").and_then(|x| x.as_str()).unwrap_or("").to_string();
            rt.state.update_project(id, name, desc, instr);
            let _ = save_state_to_path(&rt.state_path, &rt.state);
            json!({ "ok": true, "state": &rt.state })
        }
        "select_project" => {
            let id = req.get("projectId").and_then(|x| x.as_str()).unwrap_or("");
            if id.is_empty() {
                rt.state.active_project_id = None;
            } else {
                rt.state.active_project_id = Some(id.to_string());
            }
            rt.state.active_chat_id = None;
            let _ = save_state_to_path(&rt.state_path, &rt.state);
            json!({ "ok": true, "state": &rt.state })
        }
        "star_project" => {
            let id = req.get("projectId").and_then(|x| x.as_str()).unwrap_or("");
            if let Some(p) = rt.state.projects.iter_mut().find(|x| x.id == id) {
                p.starred = !p.starred;
                p.updated_at = now_ms();
            }
            let _ = save_state_to_path(&rt.state_path, &rt.state);
            json!({ "ok": true, "state": &rt.state })
        }
        "delete_project" => {
            let id = req.get("projectId").and_then(|x| x.as_str()).unwrap_or("");
            rt.state.delete_project(id);
            let _ = save_state_to_path(&rt.state_path, &rt.state);
            json!({ "ok": true, "state": &rt.state })
        }
        "write_file" => {
            let path = req.get("path").and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
            let content = req.get("content").and_then(|x| x.as_str()).unwrap_or("").to_string();
            if !path.is_empty() {
                let scope = rt.state.active_scope_mut();
                scope.files.insert(path.clone(), content.clone());
                if path.eq_ignore_ascii_case("mono.md") {
                    scope.instructions = content;
                }
                scope.updated_at = now_ms();
                let _ = save_state_to_path(&rt.state_path, &rt.state);
            }
            json!({ "ok": true, "state": &rt.state })
        }
        "delete_file" => {
            let path = req.get("path").and_then(|x| x.as_str()).unwrap_or("");
            rt.state.active_scope_mut().files.remove(path);
            let _ = save_state_to_path(&rt.state_path, &rt.state);
            json!({ "ok": true, "state": &rt.state })
        }
        "update_knowledge" => {
            let instr = req.get("instructions").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let notes = req.get("notes").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let scope = rt.state.active_scope_mut();
            scope.instructions = instr;
            scope.notes = notes;
            scope.updated_at = now_ms();
            let _ = save_state_to_path(&rt.state_path, &rt.state);
            json!({ "ok": true, "state": &rt.state })
        }
        "lint_file" => {
            let path = req.get("path").and_then(|x| x.as_str()).unwrap_or("");
            let content = rt
                .state
                .active_scope()
                .files
                .get(path)
                .cloned()
                .unwrap_or_default();
            match lint_file(path, &content) {
                Ok(()) => json!({ "ok": true, "errors": [] }),
                Err(errs) => json!({ "ok": false, "errors": errs }),
            }
        }
        "get_diff" => {
            let scope = rt.state.active_scope();
            let Some(cp) = scope.checkpoints.last() else {
                return json!({ "ok": true, "diff": "No checkpoints yet. Run an Agent edit first." });
            };
            let mut out = String::new();
            let mut all_paths: Vec<String> = cp.files.keys().chain(scope.files.keys()).cloned().collect();
            all_paths.sort();
            all_paths.dedup();
            for p in all_paths {
                let a = cp.files.get(&p).map(|s| s.as_str()).unwrap_or("");
                let b = scope.files.get(&p).map(|s| s.as_str()).unwrap_or("");
                if a != b {
                    out.push_str(&format!("=== {} ===\n{}\n", p, compute_unified_diff(a, b)));
                }
            }
            if out.is_empty() {
                out = "Workspace matches latest checkpoint.".to_string();
            }
            json!({ "ok": true, "diff": out })
        }
        "restore_checkpoint" => {
            let cp_id = req.get("checkpointId").and_then(|x| x.as_str()).unwrap_or("");
            let target_id = if cp_id.is_empty() {
                rt.state
                    .active_scope()
                    .checkpoints
                    .last()
                    .map(|c| c.id.clone())
                    .unwrap_or_default()
            } else {
                cp_id.to_string()
            };
            match rt.state.restore_checkpoint(&target_id) {
                Ok(label) => {
                    let _ = save_state_to_path(&rt.state_path, &rt.state);
                    json!({ "ok": true, "label": label, "state": &rt.state })
                }
                Err(e) => json!({ "ok": false, "error": e }),
            }
        }
        "send_message" => {
            let text = req.get("text").and_then(|x| x.as_str()).unwrap_or("").trim();
            if text.is_empty() {
                return json!({ "ok": false, "error": "Empty prompt" });
            }
            // Handle slash commands directly
            let mut actual_text = text.to_string();
            if let Some(rest) = text.strip_prefix("/plan") {
                rt.state.settings.harness_mode = HarnessMode::Plan;
                actual_text = if rest.trim().is_empty() {
                    "Analyze the current workspace and produce an architecture plan.".to_string()
                } else {
                    rest.trim().to_string()
                };
            } else if let Some(rest) = text.strip_prefix("/review") {
                rt.state.settings.harness_mode = HarnessMode::Review;
                actual_text = if rest.trim().is_empty() {
                    "Audit all workspace files for bugs, edge cases, and improvements.".to_string()
                } else {
                    rest.trim().to_string()
                };
            } else if let Some(rest) = text.strip_prefix("/init") {
                rt.state.settings.harness_mode = HarnessMode::Agent;
                actual_text = format!(
                    "Inspect workspace files and write a crisp MONO.md project rulebook. {}",
                    rest.trim()
                );
            } else if let Some(rest) = text.strip_prefix("/fix") {
                rt.state.settings.harness_mode = HarnessMode::Agent;
                actual_text = format!(
                    "Inspect workspace files, check for syntax or logic bugs, and patch them cleanly. {}",
                    rest.trim()
                );
            }

            let res = run_harness_turn(
                &mut rt.state,
                &actual_text,
                false,
                |_| true,
                |_| {},
            );
            match res {
                Ok(msg) => {
                    let _ = save_state_to_path(&rt.state_path, &rt.state);
                    json!({ "ok": true, "message": msg, "state": &rt.state })
                }
                Err(e) => {
                    if let Some(cid) = rt.state.active_chat_id.clone() {
                        if let Some(chat) = rt.state.chats.iter_mut().find(|c| c.id == cid) {
                            chat.messages.push(crate::models::ChatMessage {
                                role: "assistant".to_string(),
                                mode: rt.state.settings.harness_mode,
                                content: format!("⚠️ API Error: {}\n\nTap Mono Core · Settings to verify your API key, provider, or selected model.", e),
                                thought: String::new(),
                                tool_runs: Vec::new(),
                                checkpoint_id: None,
                                ts: now_ms(),
                            });
                            chat.updated_at = now_ms();
                        }
                    }
                    let _ = save_state_to_path(&rt.state_path, &rt.state);
                    json!({ "ok": false, "error": e, "state": &rt.state })
                }
            }
        }
        "new_simple_chat" => {
            rt.state.active_simple_chat_id = None;
            let _ = save_state_to_path(&rt.state_path, &rt.state);
            json!({ "ok": true, "state": &rt.state })
        }
        "select_simple_chat" => {
            let id = req.get("chatId").and_then(|x| x.as_str()).unwrap_or("");
            if rt.state.simple_chats.iter().any(|c| c.id == id) {
                rt.state.active_simple_chat_id = Some(id.to_string());
                let _ = save_state_to_path(&rt.state_path, &rt.state);
            }
            json!({ "ok": true, "state": &rt.state })
        }
        "rename_simple_chat" => {
            let id = req.get("chatId").and_then(|x| x.as_str()).unwrap_or("");
            let title = req.get("title").and_then(|x| x.as_str()).unwrap_or("");
            rt.state.rename_simple_chat(id, title.to_string());
            let _ = save_state_to_path(&rt.state_path, &rt.state);
            json!({ "ok": true, "state": &rt.state })
        }
        "delete_simple_chat" => {
            let id = req.get("chatId").and_then(|x| x.as_str()).unwrap_or("");
            rt.state.delete_simple_chat(id);
            let _ = save_state_to_path(&rt.state_path, &rt.state);
            json!({ "ok": true, "state": &rt.state })
        }
        "send_simple_message" => {
            let text = req.get("text").and_then(|x| x.as_str()).unwrap_or("").trim();
            if text.is_empty() {
                return json!({ "ok": false, "error": "Empty message" });
            }
            let res = run_simple_chat_turn(&mut rt.state, text);
            match res {
                Ok(msg) => {
                    let _ = save_state_to_path(&rt.state_path, &rt.state);
                    json!({ "ok": true, "message": msg, "state": &rt.state })
                }
                Err(e) => {
                    if let Some(cid) = rt.state.active_simple_chat_id.clone() {
                        if let Some(chat) = rt.state.simple_chats.iter_mut().find(|c| c.id == cid) {
                            chat.messages.push(crate::models::ChatMessage {
                                role: "assistant".to_string(),
                                mode: HarnessMode::Chat,
                                content: format!("⚠️ API Error: {}\n\nTap Mono Core · Settings to verify your API key, provider, or selected model.", e),
                                thought: String::new(),
                                tool_runs: Vec::new(),
                                checkpoint_id: None,
                                ts: now_ms(),
                            });
                            chat.updated_at = now_ms();
                        }
                    }
                    let _ = save_state_to_path(&rt.state_path, &rt.state);
                    json!({ "ok": false, "error": e, "state": &rt.state })
                }
            }
        }
        "save_library" => {
            let title = req.get("title").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let content = req.get("content").and_then(|x| x.as_str()).unwrap_or("").to_string();
            if !content.trim().is_empty() {
                rt.state.save_to_library(title, content);
                let _ = save_state_to_path(&rt.state_path, &rt.state);
            }
            json!({ "ok": true, "state": &rt.state })
        }
        "delete_library" => {
            let id = req.get("id").and_then(|x| x.as_str()).unwrap_or("");
            rt.state.delete_library_item(id);
            let _ = save_state_to_path(&rt.state_path, &rt.state);
            json!({ "ok": true, "state": &rt.state })
        }
        _ => json!({ "ok": false, "error": format!("Unknown action: {}", action) }),
    }
}
