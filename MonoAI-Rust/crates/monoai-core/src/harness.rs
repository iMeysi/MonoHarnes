use crate::models::{
    now_ms, AppState, ChatMessage, ChatSession, EffortLevel, HarnessMode, ToolRunRecord,
};
use crate::providers::call_llm;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone)]
pub struct ToolCall {
    pub name: String,
    pub path: String,
    pub query: String,
    pub cmd: String,
    pub body: String,
}

#[derive(Debug, Clone)]
pub enum HarnessProgress {
    StepStarted { step: usize, max_steps: usize },
    ToolExecuted(ToolRunRecord),
    Completed(ChatMessage),
}

pub fn build_repo_map(files: &BTreeMap<String, String>) -> String {
    if files.is_empty() {
        return "(Workspace is empty)".to_string();
    }
    let mut lines_out = Vec::new();
    for (path, content) in files {
        let lines: Vec<&str> = content.lines().collect();
        let ext = path.rsplit('.').next().unwrap_or("").to_lowercase();
        let mut syms: Vec<String> = Vec::new();

        for (i, line) in lines.iter().enumerate() {
            let trimmed = line.trim();
            let sym = match ext.as_str() {
                "rs" => extract_after_keywords(trimmed, &["pub fn ", "pub async fn ", "fn ", "async fn ", "pub struct ", "struct ", "pub enum ", "enum ", "pub trait ", "trait "]),
                "py" => extract_after_keywords(trimmed, &["def ", "async def ", "class "]),
                "js" | "ts" | "mjs" => extract_after_keywords(trimmed, &["export function ", "export async function ", "function ", "async function ", "class "]),
                "java" | "kt" => extract_after_keywords(trimmed, &["public class ", "class ", "fun ", "interface "]),
                _ => None,
            };
            if let Some(s) = sym {
                syms.push(format!("{}:{}", s, i + 1));
                if syms.len() >= 14 {
                    break;
                }
            }
        }
        let sym_str = if syms.is_empty() {
            String::new()
        } else {
            format!("  [{}]", syms.join(", "))
        };
        lines_out.push(format!("- {} ({} lines){}", path, lines.len(), sym_str));
    }
    lines_out.join("\n")
}

fn extract_after_keywords(trimmed: &str, prefixes: &[&str]) -> Option<String> {
    for p in prefixes {
        if let Some(rest) = trimmed.strip_prefix(p) {
            let ident: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '$')
                .collect();
            if !ident.is_empty() {
                return Some(ident);
            }
        }
    }
    None
}

pub fn lint_file(path: &str, content: &str) -> Result<(), Vec<String>> {
    let ext = path.rsplit('.').next().unwrap_or("").to_lowercase();
    let mut errors = Vec::new();

    match ext.as_str() {
        "json" => {
            if let Err(e) = serde_json::from_str::<serde_json::Value>(content) {
                errors.push(format!("JSON syntax error: {}", e));
            }
        }
        "rs" | "js" | "ts" | "java" | "kt" | "c" | "cpp" | "css" => {
            if let Err(msg) = check_delimiters(content) {
                errors.push(msg);
            }
        }
        "html" | "htm" => {
            for tag in ["script", "style", "head", "body"] {
                let open_pat = format!("<{}", tag);
                let close_pat = format!("</{}>", tag);
                let lower = content.to_lowercase();
                let opens = lower.matches(&open_pat).count();
                let closes = lower.matches(&close_pat).count();
                if opens != closes {
                    errors.push(format!(
                        "Unbalanced <{}> tags ({} open, {} close)",
                        tag, opens, closes
                    ));
                }
            }
        }
        _ => {}
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

fn check_delimiters(src: &str) -> Result<(), String> {
    let mut stack: Vec<(char, usize)> = Vec::new();
    let chars: Vec<char> = src.chars().collect();
    let n = chars.len();
    let mut i = 0;
    let mut line = 1usize;
    let mut in_str: Option<char> = None;
    let mut in_line_comment = false;
    let mut in_block_comment = false;

    while i < n {
        let ch = chars[i];
        let nxt = if i + 1 < n { chars[i + 1] } else { '\0' };

        if ch == '\n' {
            line += 1;
            in_line_comment = false;
            i += 1;
            continue;
        }
        if in_line_comment {
            i += 1;
            continue;
        }
        if in_block_comment {
            if ch == '*' && nxt == '/' {
                in_block_comment = false;
                i += 2;
                continue;
            }
            i += 1;
            continue;
        }
        if let Some(quote) = in_str {
            if ch == '\\' {
                i += 2;
                continue;
            }
            if ch == quote {
                in_str = None;
            }
            i += 1;
            continue;
        }
        if ch == '/' && nxt == '/' {
            in_line_comment = true;
            i += 2;
            continue;
        }
        if ch == '/' && nxt == '*' {
            in_block_comment = true;
            i += 2;
            continue;
        }
        if ch == '"' {
            in_str = Some(ch);
            i += 1;
            continue;
        }
        match ch {
            '{' | '(' | '[' => stack.push((ch, line)),
            '}' | ')' | ']' => {
                let expected = match ch {
                    '}' => '{',
                    ')' => '(',
                    ']' => '[',
                    _ => unreachable!(),
                };
                match stack.pop() {
                    Some((open, _)) if open == expected => {}
                    Some((open, open_line)) => {
                        return Err(format!(
                            "Mismatched delimiter '{}' (line {}) closed by '{}' (line {})",
                            open, open_line, ch, line
                        ));
                    }
                    None => {
                        return Err(format!("Unexpected closing '{}' at line {}", ch, line));
                    }
                }
            }
            _ => {}
        }
        i += 1;
    }

    if let Some((open, open_line)) = stack.last() {
        return Err(format!(
            "Unclosed '{}' opened at line {}",
            open, open_line
        ));
    }
    Ok(())
}

pub fn apply_search_replace(original: &str, patch_body: &str) -> Result<(String, usize), String> {
    let mut blocks: Vec<(String, String)> = Vec::new();
    let mut rest = patch_body;

    while let Some(s_pos) = rest.find("<<<<<<< SEARCH") {
        let after_s = &rest[s_pos + "<<<<<<< SEARCH".len()..];
        let after_s = after_s
            .strip_prefix("\r\n")
            .or_else(|| after_s.strip_prefix('\n'))
            .unwrap_or(after_s);

        let eq_pos = after_s
            .find("\n=======")
            .ok_or_else(|| "Malformed patch: missing ======= separator.".to_string())?;
        let search_part = after_s[..eq_pos].trim_end_matches('\r').to_string();

        let after_eq = &after_s[eq_pos + "\n=======".len()..];
        let after_eq = after_eq
            .strip_prefix("\r\n")
            .or_else(|| after_eq.strip_prefix('\n'))
            .unwrap_or(after_eq);

        let (rep_pos, marker_len) = if let Some(p) = after_eq.find("\n>>>>>>> REPLACE") {
            (p, "\n>>>>>>> REPLACE".len())
        } else if let Some(p) = after_eq.find(">>>>>>> REPLACE") {
            (p, ">>>>>>> REPLACE".len())
        } else {
            return Err("Malformed patch: missing >>>>>>> REPLACE terminator.".to_string());
        };
        let replace_part = after_eq[..rep_pos].trim_end_matches('\r').to_string();
        blocks.push((search_part, replace_part));

        let advance = rep_pos + marker_len;
        if advance >= after_eq.len() {
            break;
        }
        rest = &after_eq[advance..];
    }

    if blocks.is_empty() {
        return Err("No valid <<<<<<< SEARCH / ======= / >>>>>>> REPLACE block found.".to_string());
    }

    let mut updated = original.to_string();
    for (idx, (search, replace)) in blocks.iter().enumerate() {
        if let Some(pos) = updated.find(search.as_str()) {
            let mut next = String::with_capacity(updated.len() + replace.len());
            next.push_str(&updated[..pos]);
            next.push_str(replace);
            next.push_str(&updated[pos + search.len()..]);
            updated = next;
            continue;
        }
        // Fuzzy trimmed-line fallback for ordinary models with minor indentation drift
        let mut orig_lines: Vec<String> = updated.lines().map(|l| l.to_string()).collect();
        let search_lines: Vec<String> = search.lines().map(|l| l.trim().to_string()).collect();
        if search_lines.is_empty() || search_lines.len() > orig_lines.len() {
            return Err(format!(
                "SEARCH block #{} did not match. Call read_file to inspect exact lines first.",
                idx + 1
            ));
        }
        let mut found_at = None;
        for i in 0..=(orig_lines.len() - search_lines.len()) {
            if (0..search_lines.len()).all(|k| orig_lines[i + k].trim() == search_lines[k]) {
                found_at = Some(i);
                break;
            }
        }
        if let Some(start) = found_at {
            let rep_lines: Vec<String> = replace.lines().map(|l| l.to_string()).collect();
            orig_lines.splice(start..start + search_lines.len(), rep_lines);
            updated = orig_lines.join("\n") + "\n";
        } else {
            return Err(format!(
                "SEARCH block #{} did not match file content. Call read_file first.",
                idx + 1
            ));
        }
    }

    Ok((updated, blocks.len()))
}

pub fn compute_unified_diff(old_text: &str, new_text: &str) -> String {
    let a: Vec<&str> = old_text.lines().collect();
    let b: Vec<&str> = new_text.lines().collect();
    if a.len() > 350 || b.len() > 350 {
        let mut out = format!("... Large file diff ({} -> {} lines) ...\n", a.len(), b.len());
        for line in b.iter().take(30) {
            out.push_str("+ ");
            out.push_str(line);
            out.push('\n');
        }
        return out;
    }

    let n = a.len();
    let m = b.len();
    let mut dp = vec![vec![0u16; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            dp[i][j] = if a[i] == b[j] {
                dp[i + 1][j + 1] + 1
            } else {
                dp[i + 1][j].max(dp[i][j + 1])
            };
        }
    }

    let mut ops: Vec<(char, &str)> = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        if a[i] == b[j] {
            ops.push((' ', a[i]));
            i += 1;
            j += 1;
        } else if dp[i + 1][j] >= dp[i][j + 1] {
            ops.push(('-', a[i]));
            i += 1;
        } else {
            ops.push(('+', b[j]));
            j += 1;
        }
    }
    while i < n {
        ops.push(('-', a[i]));
        i += 1;
    }
    while j < m {
        ops.push(('+', b[j]));
        j += 1;
    }

    let mut keep = vec![false; ops.len()];
    for (k, (tag, _)) in ops.iter().enumerate() {
        if *tag != ' ' {
            let lo = k.saturating_sub(2);
            let hi = (k + 2).min(ops.len().saturating_sub(1));
            for slot in &mut keep[lo..=hi] {
                *slot = true;
            }
        }
    }

    let mut out = String::new();
    let mut skipped = false;
    for (k, (tag, line)) in ops.iter().enumerate() {
        if keep[k] {
            out.push(*tag);
            out.push(' ');
            out.push_str(line);
            out.push('\n');
            skipped = false;
        } else if !skipped {
            out.push_str("  ...\n");
            skipped = true;
        }
    }
    if out.is_empty() {
        "(no changes)".to_string()
    } else {
        out
    }
}

pub fn parse_tool_calls(raw: &str) -> Vec<ToolCall> {
    let mut calls = Vec::new();
    let mut cursor = 0;

    while let Some(open_rel) = raw[cursor..].find("<mono_tool") {
        let open_idx = cursor + open_rel;
        let after_tag = &raw[open_idx + "<mono_tool".len()..];
        let Some(gt_rel) = after_tag.find('>') else {
            break;
        };
        let attr_str = &after_tag[..gt_rel];
        let body_start = open_idx + "<mono_tool".len() + gt_rel + 1;

        let Some(close_rel) = raw[body_start..].find("</mono_tool>") else {
            break;
        };
        let body_raw = &raw[body_start..body_start + close_rel];
        let body_no_prefix = body_raw
            .strip_prefix("\r\n")
            .or_else(|| body_raw.strip_prefix('\n'))
            .unwrap_or(body_raw);
        let body = body_no_prefix
            .strip_suffix("\r\n")
            .or_else(|| body_no_prefix.strip_suffix('\n'))
            .unwrap_or(body_no_prefix)
            .to_string();

        calls.push(ToolCall {
            name: parse_xml_attr(attr_str, "name").to_lowercase(),
            path: parse_xml_attr(attr_str, "path")
                .trim_start_matches('/')
                .to_string(),
            query: parse_xml_attr(attr_str, "query"),
            cmd: parse_xml_attr(attr_str, "cmd"),
            body,
        });
        cursor = body_start + close_rel + "</mono_tool>".len();
    }
    calls
}

fn parse_xml_attr(attrs: &str, key: &str) -> String {
    for quote in ['"', '\''] {
        let needle = format!("{}={}", key, quote);
        if let Some(pos) = attrs.find(&needle) {
            let rest = &attrs[pos + needle.len()..];
            if let Some(end) = rest.find(quote) {
                return rest[..end].to_string();
            }
        }
    }
    String::new()
}

pub fn extract_plan_and_clean(raw: &str) -> (String, String) {
    let mut thoughts = Vec::new();
    let mut cleaned = raw.to_string();

    for (open, close) in [("<mono_plan>", "</mono_plan>"), ("<think>", "</think>")] {
        loop {
            if let Some(s) = cleaned.find(open) {
                if let Some(e_rel) = cleaned[s + open.len()..].find(close) {
                    let e = s + open.len() + e_rel;
                    let inner = cleaned[s + open.len()..e].trim().to_string();
                    if !inner.is_empty() {
                        thoughts.push(inner);
                    }
                    cleaned.replace_range(s..e + close.len(), "");
                    continue;
                }
            }
            break;
        }
    }

    // Strip all <mono_tool ...>...</mono_tool>
    loop {
        if let Some(s) = cleaned.find("<mono_tool") {
            if let Some(e_rel) = cleaned[s..].find("</mono_tool>") {
                cleaned.replace_range(s..s + e_rel + "</mono_tool>".len(), "");
                continue;
            }
        }
        break;
    }

    (thoughts.join("\n\n"), cleaned.trim().to_string())
}

pub fn build_system_prompt(state: &AppState, mode: HarnessMode, allow_shell: bool) -> String {
    let scope = state.active_scope();
    let repo_map = build_repo_map(&scope.files);
    let mut parts = vec![
        "You are MonoAI Harness (Native Rust Core) — an elite software engineering agent."
            .to_string(),
        "Produce clean, modular, verified, production-grade code with zero placeholder stubs."
            .to_string(),
    ];

    let eff_rule = match state.settings.effort {
        EffortLevel::Low => "Be brief and direct.",
        EffortLevel::Medium => "Balance clarity and completeness.",
        EffortLevel::High => "Think deeply about edge cases and architecture.",
        EffortLevel::Max => "Apply senior staff-engineer rigor: complete implementations, defensive error handling, and verified output.",
    };
    parts.push(format!("Effort: {}", eff_rule));

    if state.settings.strict_arch_plugin {
        parts.push("Enforce clean modular architecture and zero TODO placeholders.".to_string());
    }
    if state.settings.security_plugin {
        parts.push("Audit every change for security flaws, null/panic safety, and edge cases.".to_string());
    }
    if state.settings.bilingual_plugin {
        parts.push("Respond naturally in the user's language (fluent Persian when Persian is used) while keeping code clean English.".to_string());
    }
    if state.settings.math_plugin {
        parts.push("State invariants and complexity before implementing complex math or algorithms.".to_string());
    }

    if !scope.instructions.trim().is_empty() {
        parts.push(format!("=== MONO.md (Project Rules) ===\n{}", scope.instructions));
    }
    if !scope.notes.trim().is_empty() {
        parts.push(format!("=== Architecture Notes ===\n{}", scope.notes));
    }
    parts.push(format!("=== LIVE WORKSPACE REPO MAP ===\n{}", repo_map));

    match mode {
        HarnessMode::Agent => {
            let mut proto = String::from(
                "=== HARNESS TOOL PROTOCOL (FOLLOW EXACTLY) ===\n\
                You run in an autonomous engineering loop. Emit <mono_tool> blocks (NEVER inside markdown code fences) to inspect, patch, write, and verify code. The harness returns <mono_result> with automatic static lint checks.\n\n\
                TOOLS:\n\
                1) <mono_tool name=\"list_files\"></mono_tool>\n\
                2) <mono_tool name=\"read_file\" path=\"main.rs\"></mono_tool>\n\
                3) <mono_tool name=\"search_code\" query=\"symbol\"></mono_tool>\n\
                4) Surgical patch (PREFERRED for existing files):\n\
                <mono_tool name=\"patch_file\" path=\"main.rs\">\n\
                <<<<<<< SEARCH\n\
                exact existing lines\n\
                =======\n\
                new lines\n\
                >>>>>>> REPLACE\n\
                </mono_tool>\n\
                5) Create or replace file:\n\
                <mono_tool name=\"write_file\" path=\"file.rs\">\n\
                complete file content\n\
                </mono_tool>\n\
                6) <mono_tool name=\"delete_file\" path=\"old.rs\"></mono_tool>\n"
            );
            if allow_shell {
                proto.push_str(
                    "7) Run native shell command (user approves before execution):\n\
                    <mono_tool name=\"run_command\" cmd=\"cargo check\"></mono_tool>\n"
                );
            }
            proto.push_str(
                "\nWORKFLOW:\n\
                - Start with a crisp 3-5 step plan inside <mono_plan>...</mono_plan>.\n\
                - Always read existing files before patching.\n\
                - If <mono_result> reports ANY lint or command error, fix it immediately.\n\
                - When verified clean, reply concisely WITHOUT <mono_tool> tags."
            );
            parts.push(proto);
        }
        HarnessMode::Plan => {
            parts.push(
                "=== PLAN MODE (READ-ONLY ARCHITECT) ===\n\
                Do NOT write or modify files. You may call read_file or search_code to inspect code first.\n\
                Output an actionable blueprint inside <mono_plan>...</mono_plan> covering files, data flow, edge cases, and verification."
                    .to_string(),
            );
        }
        HarnessMode::Review => {
            parts.push(
                "=== REVIEW MODE (STRICT AUDITOR) ===\n\
                Read workspace files with read_file before judging. Do NOT modify files.\n\
                Group findings by: Critical Bugs, Edge Cases / Security, and Architecture Improvements."
                    .to_string(),
            );
        }
        HarnessMode::Chat => {
            if state.settings.thinking {
                parts.push("Optionally place brief reasoning inside <think>...</think> before your final answer.".to_string());
            }
        }
    }

    parts.join("\n\n")
}

pub fn load_local_folder_into_scope(state: &mut AppState, folder: &Path) -> Result<usize, String> {
    let mut loaded = BTreeMap::new();
    collect_dir_files(folder, folder, &mut loaded, 0)?;
    state.save_checkpoint(&format!("Before opening folder {}", folder.display()));
    let scope = state.active_scope_mut();
    scope.local_dir = folder.to_string_lossy().to_string();
    let count = loaded.len();
    if !loaded.is_empty() {
        scope.files = loaded;
    }
    Ok(count)
}

fn collect_dir_files(
    root: &Path,
    dir: &Path,
    out: &mut BTreeMap<String, String>,
    depth: usize,
) -> Result<(), String> {
    if depth > 4 || out.len() >= 180 {
        return Ok(());
    }
    let skip = [
        ".git",
        "target",
        "node_modules",
        "__pycache__",
        ".venv",
        "venv",
        "dist",
        "build",
        ".gradle",
    ];
    let entries = fs::read_dir(dir).map_err(|e| e.to_string())?;
    for entry in entries.flatten() {
        let p = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if skip.contains(&name.as_str()) || name.starts_with('.') {
            continue;
        }
        if p.is_dir() {
            let _ = collect_dir_files(root, &p, out, depth + 1);
        } else if p.is_file() {
            if let Ok(meta) = p.metadata() {
                if meta.len() > 200_000 {
                    continue;
                }
            }
            if let Ok(content) = fs::read_to_string(&p) {
                if let Ok(rel) = p.strip_prefix(root) {
                    let rel_str = rel.to_string_lossy().replace('\\', "/");
                    out.insert(rel_str, content);
                }
            }
        }
    }
    Ok(())
}

pub fn sync_file_to_local_dir(local_dir: &str, rel_path: &str, content: &str) {
    if local_dir.trim().is_empty() {
        return;
    }
    let root = PathBuf::from(local_dir);
    let target = root.join(rel_path);
    if let Some(parent) = target.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(target, content);
}

pub fn delete_file_from_local_dir(local_dir: &str, rel_path: &str) {
    if local_dir.trim().is_empty() {
        return;
    }
    let target = PathBuf::from(local_dir).join(rel_path);
    if target.is_file() {
        let _ = fs::remove_file(target);
    }
}

pub fn run_native_shell_command(cwd: &str, cmd: &str) -> (bool, String) {
    let work_dir = if !cwd.trim().is_empty() && Path::new(cwd).is_dir() {
        PathBuf::from(cwd)
    } else {
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
    };

    let output = if cfg!(target_os = "windows") {
        Command::new("cmd")
            .args(["/C", cmd])
            .current_dir(&work_dir)
            .output()
    } else {
        Command::new("sh")
            .args(["-c", cmd])
            .current_dir(&work_dir)
            .output()
    };

    match output {
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let stderr = String::from_utf8_lossy(&out.stderr);
            let mut combined = String::new();
            if !stdout.is_empty() {
                combined.push_str(&stdout);
            }
            if !stderr.is_empty() {
                if !combined.is_empty() {
                    combined.push_str("\n[stderr]\n");
                }
                combined.push_str(&stderr);
            }
            if combined.trim().is_empty() {
                combined = format!("Exit code: {:?}", out.status.code());
            }
            if combined.chars().count() > 16000 {
                combined = combined.chars().take(16000).collect();
                combined.push_str("\n...[truncated]");
            }
            (out.status.success(), combined)
        }
        Err(e) => (false, format!("Failed to spawn shell: {}", e)),
    }
}

pub fn run_harness_turn<FApprove, FProgress>(
    state: &mut AppState,
    user_text: &str,
    allow_shell: bool,
    mut approve_fn: FApprove,
    mut progress_fn: FProgress,
) -> Result<ChatMessage, String>
where
    FApprove: FnMut(&ToolCall) -> bool,
    FProgress: FnMut(HarnessProgress),
{
    let mode = state.settings.harness_mode;

    // Ensure active chat exists
    let chat_id = match state.active_chat_id.clone() {
        Some(id) if state.chats.iter().any(|c| c.id == id) => id,
        _ => {
            let title: String = user_text
                .trim()
                .chars()
                .take(48)
                .collect();
            let chat = ChatSession {
                id: crate::models::make_id("chat"),
                project_id: state.active_project_id.clone(),
                title: if title.is_empty() { "New Chat".to_string() } else { title },
                messages: Vec::new(),
                updated_at: now_ms(),
            };
            let id = chat.id.clone();
            state.chats.insert(0, chat);
            state.active_chat_id = Some(id.clone());
            id
        }
    };

    if let Some(chat) = state.chats.iter_mut().find(|c| c.id == chat_id) {
        chat.messages.push(ChatMessage {
            role: "user".to_string(),
            mode,
            content: user_text.to_string(),
            thought: String::new(),
            tool_runs: Vec::new(),
            checkpoint_id: None,
            ts: now_ms(),
        });
        chat.updated_at = now_ms();
    }

    let mut loop_history: Vec<(String, String)> = state
        .chats
        .iter()
        .find(|c| c.id == chat_id)
        .map(|c| {
            c.messages
                .iter()
                .map(|m| (m.role.clone(), m.content.clone()))
                .collect()
        })
        .unwrap_or_default();

    let max_steps = if mode == HarnessMode::Chat {
        1
    } else {
        state.settings.max_steps.clamp(1, 15)
    };

    let mut combined_thought = String::new();
    let mut tool_runs: Vec<ToolRunRecord> = Vec::new();
    let mut checkpoint_id: Option<String> = None;
    let mut final_text = String::new();

    for step in 1..=max_steps {
        progress_fn(HarnessProgress::StepStarted { step, max_steps });
        let sys_prompt = build_system_prompt(state, mode, allow_shell);
        let resp = call_llm(&state.settings, &sys_prompt, &loop_history)?;

        if let Some(resolved) = resp.resolved_google_model {
            state.settings.active_google_model = resolved;
        }
        if !resp.reasoning.trim().is_empty() {
            if !combined_thought.is_empty() {
                combined_thought.push_str("\n\n");
            }
            combined_thought.push_str(resp.reasoning.trim());
        }

        let (plan_txt, clean_txt) = extract_plan_and_clean(&resp.content);
        if !plan_txt.is_empty() && !combined_thought.contains(&plan_txt) {
            if !combined_thought.is_empty() {
                combined_thought.push_str("\n\n");
            }
            combined_thought.push_str(&plan_txt);
        }

        let calls = if mode == HarnessMode::Chat {
            Vec::new()
        } else {
            parse_tool_calls(&resp.content)
        };

        if calls.is_empty() {
            final_text = if clean_txt.is_empty() {
                resp.content.trim().to_string()
            } else {
                clean_txt
            };
            break;
        }

        let has_mutation = calls
            .iter()
            .any(|c| matches!(c.name.as_str(), "write_file" | "patch_file" | "delete_file"));
        if has_mutation && checkpoint_id.is_none() {
            let label: String = user_text.chars().take(36).collect();
            checkpoint_id = Some(state.save_checkpoint(&label));
        }

        let mut results_xml = Vec::new();
        for call in &calls {
            let (rec, xml) = execute_tool_call(state, call, mode, allow_shell, &mut approve_fn);
            progress_fn(HarnessProgress::ToolExecuted(rec.clone()));
            tool_runs.push(rec);
            results_xml.push(xml);
        }

        loop_history.push(("assistant".to_string(), resp.content));
        loop_history.push((
            "user".to_string(),
            format!(
                "{}\n\nContinue. If any lint or command error occurred, fix it immediately. Otherwise provide your concise final summary.",
                results_xml.join("\n\n")
            ),
        ));

        if step == max_steps {
            final_text = if !clean_txt.is_empty() {
                clean_txt
            } else {
                format!(
                    "Completed {} harness step(s). Review the modified files or ask me to continue.",
                    max_steps
                )
            };
        }
    }

    let assistant_msg = ChatMessage {
        role: "assistant".to_string(),
        mode,
        content: final_text,
        thought: combined_thought,
        tool_runs,
        checkpoint_id,
        ts: now_ms(),
    };

    if let Some(chat) = state.chats.iter_mut().find(|c| c.id == chat_id) {
        chat.messages.push(assistant_msg.clone());
        chat.updated_at = now_ms();
    }

    progress_fn(HarnessProgress::Completed(assistant_msg.clone()));
    Ok(assistant_msg)
}

fn execute_tool_call<FApprove>(
    state: &mut AppState,
    call: &ToolCall,
    mode: HarnessMode,
    allow_shell: bool,
    approve_fn: &mut FApprove,
) -> (ToolRunRecord, String)
where
    FApprove: FnMut(&ToolCall) -> bool,
{
    let read_only = matches!(mode, HarnessMode::Plan | HarnessMode::Review);
    let target = if !call.path.is_empty() {
        call.path.clone()
    } else if !call.query.is_empty() {
        call.query.clone()
    } else if !call.cmd.is_empty() {
        call.cmd.clone()
    } else {
        "workspace".to_string()
    };

    match call.name.as_str() {
        "list_files" => {
            let map = build_repo_map(&state.active_scope().files);
            let count = state.active_scope().files.len();
            let rec = ToolRunRecord {
                name: "list_files".to_string(),
                target,
                status: "ok".to_string(),
                status_label: format!("{} files", count),
                output: map.clone(),
                diff: String::new(),
            };
            (rec, format!("<mono_result tool=\"list_files\">\n{}\n</mono_result>", map))
        }
        "read_file" => {
            let scope = state.active_scope();
            if let Some(content) = scope.files.get(&call.path) {
                let numbered: String = content
                    .lines()
                    .enumerate()
                    .map(|(i, l)| format!("{}: {}", i + 1, l))
                    .collect::<Vec<_>>()
                    .join("\n");
                let lc = content.lines().count();
                let rec = ToolRunRecord {
                    name: "read_file".to_string(),
                    target: call.path.clone(),
                    status: "ok".to_string(),
                    status_label: format!("{} lines", lc),
                    output: numbered.chars().take(4000).collect(),
                    diff: String::new(),
                };
                let body: String = numbered.chars().take(24000).collect();
                (
                    rec,
                    format!(
                        "<mono_result tool=\"read_file\" path=\"{}\">\n{}\n</mono_result>",
                        call.path, body
                    ),
                )
            } else {
                let avail: Vec<String> = scope.files.keys().cloned().collect();
                let rec = ToolRunRecord {
                    name: "read_file".to_string(),
                    target: call.path.clone(),
                    status: "err".to_string(),
                    status_label: "Not found".to_string(),
                    output: format!("File not found: {}", call.path),
                    diff: String::new(),
                };
                (
                    rec,
                    format!(
                        "<mono_result tool=\"read_file\" path=\"{}\" status=\"error\">Not found. Available: {}</mono_result>",
                        call.path,
                        avail.join(", ")
                    ),
                )
            }
        }
        "search_code" => {
            let q = if !call.query.is_empty() {
                call.query.trim()
            } else {
                call.body.trim()
            };
            let low = q.to_lowercase();
            let mut hits = Vec::new();
            for (p, content) in &state.active_scope().files {
                for (i, line) in content.lines().enumerate() {
                    if line.to_lowercase().contains(&low) {
                        hits.push(format!("{}:{}: {}", p, i + 1, line.trim()));
                        if hits.len() >= 60 {
                            break;
                        }
                    }
                }
            }
            let out = if hits.is_empty() {
                format!("No matches for \"{}\"", q)
            } else {
                hits.join("\n")
            };
            let rec = ToolRunRecord {
                name: "search_code".to_string(),
                target: q.to_string(),
                status: "ok".to_string(),
                status_label: format!("{} hits", hits.len()),
                output: out.clone(),
                diff: String::new(),
            };
            (
                rec,
                format!(
                    "<mono_result tool=\"search_code\" query=\"{}\">\n{}\n</mono_result>",
                    q, out
                ),
            )
        }
        "write_file" | "patch_file" | "delete_file" | "run_command" => {
            if read_only {
                let rec = ToolRunRecord {
                    name: call.name.clone(),
                    target,
                    status: "err".to_string(),
                    status_label: "Blocked (read-only)".to_string(),
                    output: "Mutations disabled in Plan/Review mode.".to_string(),
                    diff: String::new(),
                };
                return (
                    rec,
                    format!(
                        "<mono_result tool=\"{}\" status=\"blocked\">Read-only mode active.</mono_result>",
                        call.name
                    ),
                );
            }

            let needs_approval = call.name == "run_command" || !state.settings.auto_run;
            if needs_approval && !approve_fn(call) {
                let rec = ToolRunRecord {
                    name: call.name.clone(),
                    target,
                    status: "denied".to_string(),
                    status_label: "Denied".to_string(),
                    output: "User denied this action.".to_string(),
                    diff: String::new(),
                };
                return (
                    rec,
                    format!(
                        "<mono_result tool=\"{}\" status=\"denied\">User denied this action.</mono_result>",
                        call.name
                    ),
                );
            }

            if call.name == "run_command" {
                if !allow_shell {
                    let rec = ToolRunRecord {
                        name: "run_command".to_string(),
                        target,
                        status: "err".to_string(),
                        status_label: "Unavailable".to_string(),
                        output: "Shell execution is disabled on this platform.".to_string(),
                        diff: String::new(),
                    };
                    return (
                        rec,
                        "<mono_result tool=\"run_command\" status=\"error\">Shell not available.</mono_result>"
                            .to_string(),
                    );
                }
                let cmd_str = if !call.cmd.is_empty() {
                    call.cmd.as_str()
                } else {
                    call.body.as_str()
                };
                let cwd = state.active_scope().local_dir.clone();
                let (ok, output) = run_native_shell_command(&cwd, cmd_str);
                let rec = ToolRunRecord {
                    name: "run_command".to_string(),
                    target: cmd_str.to_string(),
                    status: if ok { "ok" } else { "err" }.to_string(),
                    status_label: if ok { "Exit 0" } else { "Failed" }.to_string(),
                    output: output.clone(),
                    diff: String::new(),
                };
                return (
                    rec,
                    format!(
                        "<mono_result tool=\"run_command\" status=\"{}\">\n{}\n</mono_result>",
                        if ok { "ok" } else { "error" },
                        output
                    ),
                );
            }

            if call.name == "delete_file" {
                let local_dir = state.active_scope().local_dir.clone();
                state.active_scope_mut().files.remove(&call.path);
                delete_file_from_local_dir(&local_dir, &call.path);
                let rec = ToolRunRecord {
                    name: "delete_file".to_string(),
                    target: call.path.clone(),
                    status: "ok".to_string(),
                    status_label: "Deleted".to_string(),
                    output: format!("Deleted {}", call.path),
                    diff: String::new(),
                };
                return (
                    rec,
                    format!(
                        "<mono_result tool=\"delete_file\" path=\"{}\" status=\"ok\">Deleted.</mono_result>",
                        call.path
                    ),
                );
            }

            if call.name == "write_file" {
                let prev = state
                    .active_scope()
                    .files
                    .get(&call.path)
                    .cloned()
                    .unwrap_or_default();
                let next = call.body.clone();
                let diff = compute_unified_diff(&prev, &next);
                let local_dir = state.active_scope().local_dir.clone();
                {
                    let scope = state.active_scope_mut();
                    scope.files.insert(call.path.clone(), next.clone());
                    if call.path.eq_ignore_ascii_case("mono.md") {
                        scope.instructions = next.clone();
                    }
                    scope.updated_at = now_ms();
                }
                sync_file_to_local_dir(&local_dir, &call.path, &next);

                match lint_file(&call.path, &next) {
                    Ok(()) => {
                        let rec = ToolRunRecord {
                            name: "write_file".to_string(),
                            target: call.path.clone(),
                            status: "ok".to_string(),
                            status_label: "Written · Lint OK".to_string(),
                            output: format!("Wrote {} lines.", next.lines().count()),
                            diff,
                        };
                        (
                            rec,
                            format!(
                                "<mono_result tool=\"write_file\" path=\"{}\" status=\"ok\">Saved {} lines. Lint PASSED.</mono_result>",
                                call.path,
                                next.lines().count()
                            ),
                        )
                    }
                    Err(errs) => {
                        let joined = errs.join(" | ");
                        let rec = ToolRunRecord {
                            name: "write_file".to_string(),
                            target: call.path.clone(),
                            status: "err".to_string(),
                            status_label: "Lint Failed".to_string(),
                            output: joined.clone(),
                            diff,
                        };
                        (
                            rec,
                            format!(
                                "<mono_result tool=\"write_file\" path=\"{}\" status=\"lint_error\">[AUTO-VERIFY FAILED] Fix immediately:\n{}</mono_result>",
                                call.path, joined
                            ),
                        )
                    }
                }
            } else {
                // patch_file
                let Some(prev) = state.active_scope().files.get(&call.path).cloned() else {
                    let rec = ToolRunRecord {
                        name: "patch_file".to_string(),
                        target: call.path.clone(),
                        status: "err".to_string(),
                        status_label: "Not found".to_string(),
                        output: "File does not exist.".to_string(),
                        diff: String::new(),
                    };
                    return (
                        rec,
                        format!(
                            "<mono_result tool=\"patch_file\" path=\"{}\" status=\"error\">File not found. Use write_file.</mono_result>",
                            call.path
                        ),
                    );
                };

                match apply_search_replace(&prev, &call.body) {
                    Ok((next, blocks)) => {
                        let diff = compute_unified_diff(&prev, &next);
                        let local_dir = state.active_scope().local_dir.clone();
                        {
                            let scope = state.active_scope_mut();
                            scope.files.insert(call.path.clone(), next.clone());
                            scope.updated_at = now_ms();
                        }
                        sync_file_to_local_dir(&local_dir, &call.path, &next);

                        match lint_file(&call.path, &next) {
                            Ok(()) => {
                                let rec = ToolRunRecord {
                                    name: "patch_file".to_string(),
                                    target: call.path.clone(),
                                    status: "ok".to_string(),
                                    status_label: "Patched · Lint OK".to_string(),
                                    output: format!("Applied {} patch block(s).", blocks),
                                    diff,
                                };
                                (
                                    rec,
                                    format!(
                                        "<mono_result tool=\"patch_file\" path=\"{}\" status=\"ok\">Applied {} patch block(s). Lint PASSED.</mono_result>",
                                        call.path, blocks
                                    ),
                                )
                            }
                            Err(errs) => {
                                let joined = errs.join(" | ");
                                let rec = ToolRunRecord {
                                    name: "patch_file".to_string(),
                                    target: call.path.clone(),
                                    status: "err".to_string(),
                                    status_label: "Lint Failed".to_string(),
                                    output: joined.clone(),
                                    diff,
                                };
                                (
                                    rec,
                                    format!(
                                        "<mono_result tool=\"patch_file\" path=\"{}\" status=\"lint_error\">[AUTO-VERIFY FAILED] Fix immediately:\n{}</mono_result>",
                                        call.path, joined
                                    ),
                                )
                            }
                        }
                    }
                    Err(e) => {
                        let rec = ToolRunRecord {
                            name: "patch_file".to_string(),
                            target: call.path.clone(),
                            status: "err".to_string(),
                            status_label: "Patch mismatch".to_string(),
                            output: e.clone(),
                            diff: String::new(),
                        };
                        (
                            rec,
                            format!(
                                "<mono_result tool=\"patch_file\" path=\"{}\" status=\"error\">{}</mono_result>",
                                call.path, e
                            ),
                        )
                    }
                }
            }
        }
        other => {
            let rec = ToolRunRecord {
                name: other.to_string(),
                target,
                status: "err".to_string(),
                status_label: "Unknown tool".to_string(),
                output: format!("Unknown tool: {}", other),
                diff: String::new(),
            };
            (
                rec,
                format!(
                    "<mono_result tool=\"{}\" status=\"error\">Unknown tool.</mono_result>",
                    other
                ),
            )
        }
    }
}


pub fn build_simple_chat_prompt(state: &AppState) -> String {
    let persona_rule = match state.settings.simple_persona.as_str() {
        "concise" => "Be ultra-concise, direct, and clear. Avoid fluff.",
        "creative" => "Be warm, expressive, imaginative, and engaging.",
        "tutor" => "Act as a patient, clear teacher. Explain concepts step-by-step with intuitive examples.",
        _ => "Be helpful, natural, accurate, and conversational.",
    };
    let mut prompt = format!(
        "You are monoai, a fast, friendly, everyday AI assistant.\n\
        {}\n\
        Reply naturally in the user's language (fluent modern Persian when the user writes in Persian; clear English when English is used). Do not output any <mono_tool> tags.",
        persona_rule
    );
    if state.settings.thinking {
        prompt.push_str("\nIf helpful for a tricky question, you may place brief reasoning inside <think>...</think> before your final answer.");
    }
    prompt
}

pub fn run_simple_chat_turn(state: &mut AppState, user_text: &str) -> Result<ChatMessage, String> {
    let trimmed = user_text.trim();
    if trimmed.is_empty() {
        return Err("Empty message".to_string());
    }

    let chat_id = match state.active_simple_chat_id.clone() {
        Some(id) if state.simple_chats.iter().any(|c| c.id == id) => id,
        _ => {
            let title: String = trimmed.chars().take(48).collect();
            let chat = ChatSession {
                id: crate::models::make_id("schat"),
                project_id: None,
                title: if title.is_empty() { "Simple Chat".to_string() } else { title },
                messages: Vec::new(),
                updated_at: now_ms(),
            };
            let id = chat.id.clone();
            state.simple_chats.insert(0, chat);
            state.active_simple_chat_id = Some(id.clone());
            id
        }
    };

    if let Some(chat) = state.simple_chats.iter_mut().find(|c| c.id == chat_id) {
        chat.messages.push(ChatMessage {
            role: "user".to_string(),
            mode: HarnessMode::Chat,
            content: trimmed.to_string(),
            thought: String::new(),
            tool_runs: Vec::new(),
            checkpoint_id: None,
            ts: now_ms(),
        });
        chat.updated_at = now_ms();
    }

    let history: Vec<(String, String)> = state
        .simple_chats
        .iter()
        .find(|c| c.id == chat_id)
        .map(|c| {
            c.messages
                .iter()
                .map(|m| (m.role.clone(), m.content.clone()))
                .collect()
        })
        .unwrap_or_default();

    let sys_prompt = build_simple_chat_prompt(state);
    let resp = call_llm(&state.settings, &sys_prompt, &history)?;

    if let Some(resolved) = resp.resolved_google_model {
        state.settings.active_google_model = resolved;
    }

    let mut thought = resp.reasoning.trim().to_string();
    let (extracted_think, clean_txt) = extract_plan_and_clean(&resp.content);
    if !extracted_think.is_empty() && !thought.contains(&extracted_think) {
        if !thought.is_empty() {
            thought.push_str("\n\n");
        }
        thought.push_str(&extracted_think);
    }

    let final_content = if clean_txt.is_empty() {
        resp.content.trim().to_string()
    } else {
        clean_txt
    };

    let assistant_msg = ChatMessage {
        role: "assistant".to_string(),
        mode: HarnessMode::Chat,
        content: final_content,
        thought,
        tool_runs: Vec::new(),
        checkpoint_id: None,
        ts: now_ms(),
    };

    if let Some(chat) = state.simple_chats.iter_mut().find(|c| c.id == chat_id) {
        chat.messages.push(assistant_msg.clone());
        chat.updated_at = now_ms();
    }

    Ok(assistant_msg)
}
