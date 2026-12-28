use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn make_id(prefix: &str) -> String {
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    format!("{}_{}_{}", prefix, now_ms(), n)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProviderKind {
    Google,
    Nvidia,
    OpenAi,
    DeepSeek,
    OpenRouter,
    Groq,
    Anthropic,
    Xai,
    Bionic,
    Ollama,
    Custom,
}

impl Default for ProviderKind {
    fn default() -> Self {
        ProviderKind::Nvidia
    }
}

impl ProviderKind {
    pub fn all() -> &'static [ProviderKind] {
        &[
            ProviderKind::Nvidia,
            ProviderKind::Google,
            ProviderKind::OpenAi,
            ProviderKind::DeepSeek,
            ProviderKind::OpenRouter,
            ProviderKind::Groq,
            ProviderKind::Anthropic,
            ProviderKind::Xai,
            ProviderKind::Bionic,
            ProviderKind::Ollama,
            ProviderKind::Custom,
        ]
    }

    pub fn display_name(self) -> &'static str {
        match self {
            ProviderKind::Google => "Google AI",
            ProviderKind::Nvidia => "NVIDIA NIM",
            ProviderKind::OpenAi => "OpenAI",
            ProviderKind::DeepSeek => "DeepSeek",
            ProviderKind::OpenRouter => "OpenRouter",
            ProviderKind::Groq => "Groq",
            ProviderKind::Anthropic => "Anthropic (Claude)",
            ProviderKind::Xai => "xAI (Grok)",
            ProviderKind::Bionic => "Bionic (LM Studio)",
            ProviderKind::Ollama => "Ollama (Local)",
            ProviderKind::Custom => "Custom OpenAI-Compatible",
        }
    }

    pub fn key_name(self) -> &'static str {
        match self {
            ProviderKind::Google => "google",
            ProviderKind::Nvidia => "nvidia",
            ProviderKind::OpenAi => "openai",
            ProviderKind::DeepSeek => "deepseek",
            ProviderKind::OpenRouter => "openrouter",
            ProviderKind::Groq => "groq",
            ProviderKind::Anthropic => "anthropic",
            ProviderKind::Xai => "xai",
            ProviderKind::Bionic => "bionic",
            ProviderKind::Ollama => "ollama",
            ProviderKind::Custom => "custom",
        }
    }

    pub fn from_key_name(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "google" => ProviderKind::Google,
            "nvidia" => ProviderKind::Nvidia,
            "openai" => ProviderKind::OpenAi,
            "deepseek" => ProviderKind::DeepSeek,
            "openrouter" => ProviderKind::OpenRouter,
            "groq" => ProviderKind::Groq,
            "anthropic" => ProviderKind::Anthropic,
            "xai" => ProviderKind::Xai,
            "bionic" => ProviderKind::Bionic,
            "ollama" => ProviderKind::Ollama,
            "custom" => ProviderKind::Custom,
            _ => ProviderKind::Nvidia,
        }
    }

    pub fn default_base_url(self) -> &'static str {
        match self {
            ProviderKind::Google => "https://generativelanguage.googleapis.com/v1beta",
            ProviderKind::Nvidia => "https://integrate.api.nvidia.com/v1",
            ProviderKind::OpenAi => "https://api.openai.com/v1",
            ProviderKind::DeepSeek => "https://api.deepseek.com/v1",
            ProviderKind::OpenRouter => "https://openrouter.ai/api/v1",
            ProviderKind::Groq => "https://api.groq.com/openai/v1",
            ProviderKind::Anthropic => "https://api.anthropic.com/v1",
            ProviderKind::Xai => "https://api.x.ai/v1",
            ProviderKind::Bionic => "http://127.0.0.1:1234/v1",
            ProviderKind::Ollama => "http://127.0.0.1:11434/v1",
            ProviderKind::Custom => "https://api.openai.com/v1",
        }
    }

    pub fn default_model(self) -> &'static str {
        match self {
            ProviderKind::Google => "gemini-2.5-flash",
            ProviderKind::Nvidia => "qwen/qwen2.5-coder-32b-instruct",
            ProviderKind::OpenAi => "gpt-4o-mini",
            ProviderKind::DeepSeek => "deepseek-chat",
            ProviderKind::OpenRouter => "openai/gpt-4o-mini",
            ProviderKind::Groq => "llama-3.3-70b-versatile",
            ProviderKind::Anthropic => "claude-3-5-sonnet-latest",
            ProviderKind::Xai => "grok-2-latest",
            ProviderKind::Bionic => "",
            ProviderKind::Ollama => "qwen2.5-coder",
            ProviderKind::Custom => "",
        }
    }

    pub fn needs_api_key(self) -> bool {
        !matches!(self, ProviderKind::Bionic | ProviderKind::Ollama)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HarnessMode {
    Agent,
    Plan,
    Review,
    Chat,
}

impl Default for HarnessMode {
    fn default() -> Self {
        HarnessMode::Agent
    }
}

impl HarnessMode {
    pub fn label(self) -> &'static str {
        match self {
            HarnessMode::Agent => "Agent",
            HarnessMode::Plan => "Plan",
            HarnessMode::Review => "Review",
            HarnessMode::Chat => "Chat",
        }
    }

    pub fn from_str_name(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "plan" => HarnessMode::Plan,
            "review" => HarnessMode::Review,
            "chat" => HarnessMode::Chat,
            _ => HarnessMode::Agent,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EffortLevel {
    Low,
    Medium,
    High,
    Max,
}

impl Default for EffortLevel {
    fn default() -> Self {
        EffortLevel::Max
    }
}

impl EffortLevel {
    pub fn all() -> &'static [EffortLevel] {
        &[
            EffortLevel::Low,
            EffortLevel::Medium,
            EffortLevel::High,
            EffortLevel::Max,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            EffortLevel::Low => "Low",
            EffortLevel::Medium => "Medium",
            EffortLevel::High => "High",
            EffortLevel::Max => "Max",
        }
    }

    pub fn from_str_name(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "low" => EffortLevel::Low,
            "medium" => EffortLevel::Medium,
            "high" => EffortLevel::High,
            _ => EffortLevel::Max,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub provider: ProviderKind,
    pub api_key: String,
    pub base_url: String,
    pub custom_model: String,
    pub active_google_model: String,
    pub mono_tier: String,
    pub effort: EffortLevel,
    pub harness_mode: HarnessMode,
    pub auto_run: bool,
    pub thinking: bool,
    pub temperature: f32,
    pub max_steps: usize,
    pub strict_arch_plugin: bool,
    pub security_plugin: bool,
    pub bilingual_plugin: bool,
    pub math_plugin: bool,
    pub dark_mode: bool,
    pub effects: bool,
    pub ui_rtl: bool,
    pub simple_persona: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            provider: ProviderKind::Nvidia,
            api_key: String::new(),
            base_url: ProviderKind::Nvidia.default_base_url().to_string(),
            custom_model: String::new(),
            active_google_model: String::new(),
            mono_tier: "Mono 3 Pro".to_string(),
            effort: EffortLevel::Max,
            harness_mode: HarnessMode::Agent,
            auto_run: true,
            thinking: true,
            temperature: 0.3,
            max_steps: 8,
            strict_arch_plugin: true,
            security_plugin: true,
            bilingual_plugin: true,
            math_plugin: false,
            dark_mode: true,
            effects: true,
            ui_rtl: false,
            simple_persona: "general".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Checkpoint {
    pub id: String,
    pub label: String,
    pub ts: u64,
    pub files: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub desc: String,
    pub instructions: String,
    pub notes: String,
    pub local_dir: String,
    pub files: BTreeMap<String, String>,
    pub checkpoints: Vec<Checkpoint>,
    pub starred: bool,
    pub updated_at: u64,
}

impl Default for Project {
    fn default() -> Self {
        Self {
            id: make_id("proj"),
            name: "Mono Studio Project".to_string(),
            desc: "Dedicated project with isolated files, MONO.md rules, checkpoints, and chats.".to_string(),
            instructions: "Write clean, modular, production-ready code. Always read files before patching and verify with lint.".to_string(),
            notes: String::new(),
            local_dir: String::new(),
            files: starter_workspace_files(),
            checkpoints: Vec::new(),
            starred: false,
            updated_at: now_ms(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ToolRunRecord {
    pub name: String,
    pub target: String,
    pub status: String, // "ok" | "err" | "denied"
    pub status_label: String,
    pub output: String,
    pub diff: String,
}

impl Default for ToolRunRecord {
    fn default() -> Self {
        Self {
            name: String::new(),
            target: String::new(),
            status: "ok".to_string(),
            status_label: String::new(),
            output: String::new(),
            diff: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ChatMessage {
    pub role: String, // "user" | "assistant"
    pub mode: HarnessMode,
    pub content: String,
    pub thought: String,
    pub tool_runs: Vec<ToolRunRecord>,
    pub checkpoint_id: Option<String>,
    pub ts: u64,
}

impl Default for ChatMessage {
    fn default() -> Self {
        Self {
            role: "user".to_string(),
            mode: HarnessMode::Agent,
            content: String::new(),
            thought: String::new(),
            tool_runs: Vec::new(),
            checkpoint_id: None,
            ts: now_ms(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ChatSession {
    pub id: String,
    pub project_id: Option<String>,
    pub title: String,
    pub messages: Vec<ChatMessage>,
    pub updated_at: u64,
}

impl Default for ChatSession {
    fn default() -> Self {
        Self {
            id: make_id("chat"),
            project_id: None,
            title: "New Chat".to_string(),
            messages: Vec::new(),
            updated_at: now_ms(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LibraryItem {
    pub id: String,
    pub title: String,
    pub content: String,
    pub ts: u64,
}

impl Default for LibraryItem {
    fn default() -> Self {
        Self {
            id: make_id("lib"),
            title: "Saved note".to_string(),
            content: String::new(),
            ts: now_ms(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppState {
    pub settings: Settings,
    pub scratchpad: Project,
    pub projects: Vec<Project>,
    pub chats: Vec<ChatSession>,
    pub active_project_id: Option<String>,
    pub active_chat_id: Option<String>,
    pub simple_chats: Vec<ChatSession>,
    pub active_simple_chat_id: Option<String>,
    pub library: Vec<LibraryItem>,
}

impl Default for AppState {
    fn default() -> Self {
        let mut starter = Project::default();
        starter.id = "proj_alpha".to_string();
        starter.starred = true;

        let mut scratch = Project::default();
        scratch.id = "scratchpad".to_string();
        scratch.name = "Scratchpad".to_string();

        Self {
            settings: Settings::default(),
            scratchpad: scratch,
            projects: vec![starter],
            chats: Vec::new(),
            active_project_id: None,
            active_chat_id: None,
            simple_chats: Vec::new(),
            active_simple_chat_id: None,
            library: Vec::new(),
        }
    }
}

impl AppState {
    pub fn active_scope(&self) -> &Project {
        if let Some(ref pid) = self.active_project_id {
            if let Some(p) = self.projects.iter().find(|x| &x.id == pid) {
                return p;
            }
        }
        &self.scratchpad
    }

    pub fn active_scope_mut(&mut self) -> &mut Project {
        if let Some(pid) = self.active_project_id.clone() {
            if let Some(idx) = self.projects.iter().position(|x| x.id == pid) {
                return &mut self.projects[idx];
            }
        }
        &mut self.scratchpad
    }

    pub fn save_checkpoint(&mut self, label: &str) -> String {
        let scope = self.active_scope_mut();
        let cp = Checkpoint {
            id: make_id("cp"),
            label: label.to_string(),
            ts: now_ms(),
            files: scope.files.clone(),
        };
        let id = cp.id.clone();
        scope.checkpoints.push(cp);
        if scope.checkpoints.len() > 25 {
            let overflow = scope.checkpoints.len() - 25;
            scope.checkpoints.drain(0..overflow);
        }
        id
    }

    pub fn restore_checkpoint(&mut self, cp_id: &str) -> Result<String, String> {
        let scope = self.active_scope_mut();
        let cp = scope
            .checkpoints
            .iter()
            .find(|c| c.id == cp_id)
            .cloned()
            .ok_or_else(|| "Checkpoint not found".to_string())?;
        scope.files = cp.files;
        Ok(cp.label)
    }

    pub fn create_project(&mut self, name: String, desc: String, instructions: String) -> String {
        let mut p = Project::default();
        p.id = make_id("proj");
        p.name = if name.trim().is_empty() {
            "Untitled Project".to_string()
        } else {
            name.trim().to_string()
        };
        p.desc = desc.trim().to_string();
        if !instructions.trim().is_empty() {
            p.instructions = instructions.trim().to_string();
        }
        p.updated_at = now_ms();
        let id = p.id.clone();
        self.projects.insert(0, p);
        self.active_project_id = Some(id.clone());
        self.active_chat_id = None;
        id
    }

    pub fn update_project(&mut self, id: &str, name: String, desc: String, instructions: String) -> bool {
        if let Some(p) = self.projects.iter_mut().find(|x| x.id == id) {
            if !name.trim().is_empty() {
                p.name = name.trim().to_string();
            }
            p.desc = desc.trim().to_string();
            p.instructions = instructions.trim().to_string();
            p.updated_at = now_ms();
            return true;
        }
        false
    }

    pub fn delete_project(&mut self, id: &str) {
        self.projects.retain(|p| p.id != id);
        self.chats.retain(|c| c.project_id.as_deref() != Some(id));
        if self.active_project_id.as_deref() == Some(id) {
            self.active_project_id = None;
            self.active_chat_id = None;
        }
    }

    pub fn delete_chat(&mut self, id: &str) {
        self.chats.retain(|c| c.id != id);
        if self.active_chat_id.as_deref() == Some(id) {
            self.active_chat_id = None;
        }
    }

    pub fn rename_chat(&mut self, id: &str, title: String) {
        if let Some(c) = self.chats.iter_mut().find(|x| x.id == id) {
            if !title.trim().is_empty() {
                c.title = title.trim().to_string();
            }
        }
    }

    pub fn delete_simple_chat(&mut self, id: &str) {
        self.simple_chats.retain(|c| c.id != id);
        if self.active_simple_chat_id.as_deref() == Some(id) {
            self.active_simple_chat_id = None;
        }
    }

    pub fn rename_simple_chat(&mut self, id: &str, title: String) {
        if let Some(c) = self.simple_chats.iter_mut().find(|x| x.id == id) {
            if !title.trim().is_empty() {
                c.title = title.trim().to_string();
            }
        }
    }

    pub fn save_to_library(&mut self, title: String, content: String) {
        let clean_title = if title.trim().is_empty() {
            content
                .lines()
                .next()
                .unwrap_or("Saved note")
                .trim_matches(|c: char| c == '#' || c == '*' || c == '`' || c.is_whitespace())
                .chars()
                .take(60)
                .collect()
        } else {
            title.trim().to_string()
        };
        self.library.insert(
            0,
            LibraryItem {
                id: make_id("lib"),
                title: if clean_title.is_empty() {
                    "Saved note".to_string()
                } else {
                    clean_title
                },
                content,
                ts: now_ms(),
            },
        );
    }

    pub fn delete_library_item(&mut self, id: &str) {
        self.library.retain(|item| item.id != id);
    }
}

pub fn starter_workspace_files() -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    map.insert(
        "main.rs".to_string(),
        "fn main() {\n    println!(\"Hello from MonoAI Rust Harness!\");\n}\n".to_string(),
    );
    map.insert(
        "MONO.md".to_string(),
        "# Project Rules\n- Keep code modular, clean, and well-tested.\n- Always read existing files before patching.\n- Never leave TODO stubs.\n".to_string(),
    );
    map
}

pub fn load_state_from_path(path: &Path) -> AppState {
    match fs::read_to_string(path) {
        Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
        Err(_) => AppState::default(),
    }
}

pub fn save_state_to_path(path: &Path, state: &AppState) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let json = serde_json::to_string_pretty(state).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())
}
