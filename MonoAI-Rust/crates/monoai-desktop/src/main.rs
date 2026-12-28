#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod logo;
mod persian;
mod ui_widgets;

use eframe::egui;
use monoai_core::harness::{
    build_repo_map, compute_unified_diff, lint_file, load_local_folder_into_scope,
    run_harness_turn, run_native_shell_command, run_simple_chat_turn, sync_file_to_local_dir,
    HarnessProgress, ToolCall,
};
use monoai_core::models::{
    load_state_from_path, now_ms, save_state_to_path, AppState, EffortLevel, HarnessMode,
    ProviderKind, ToolRunRecord,
};
use monoai_core::providers::{detect_provider_from_key, fetch_models, NVIDIA_POPULAR_MODELS};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use ui_widgets::{
    icon_button, mono_stepper, mono_toggle_switch, paint_ambient_particles,
    paint_thinking_wave, paint_working_star, render_message_body, render_message_body_typing,
    IconKind, Palette,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveView {
    HarnessChat,
    SimpleChat,
    ProjectsGrid,
    Library,
    Plugins,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum IdeTab {
    Files,
    MonoMd,
    Diff,
    Terminal,
}

enum WorkerEvent {
    Step { step: usize, max_steps: usize },
    ToolDone(ToolRunRecord),
    NeedApproval {
        tool_name: String,
        target: String,
        preview: String,
        responder: Sender<bool>,
    },
    TurnFinished {
        new_state: AppState,
        error: Option<String>,
    },
    ModelsFetched(Result<Vec<String>, String>),
    ShellDone(String),
}

struct PendingApproval {
    tool_name: String,
    target: String,
    preview: String,
    responder: Sender<bool>,
}

struct MonoDesktopApp {
    state_path: PathBuf,
    state: AppState,
    view: ActiveView,
    applied_dark: Option<bool>,
    show_sidebar: bool,
    show_workspace: bool,
    ide_tab: IdeTab,
    active_file: String,
    composer_text: String,
    status_toast: Option<(String, u64)>,
    launch_time: Option<f64>,
    typing_msg_ts: u64,
    typing_shown_chars: usize,

    // Worker channels
    is_running: bool,
    running_label: String,
    live_tools: Vec<ToolRunRecord>,
    pending_approval: Option<PendingApproval>,
    worker_tx: Sender<WorkerEvent>,
    worker_rx: Receiver<WorkerEvent>,

    // Modals
    show_settings: bool,
    settings_draft_provider: ProviderKind,
    settings_draft_key: String,
    settings_draft_url: String,
    settings_draft_model: String,
    settings_draft_temp: f32,
    settings_draft_steps: usize,
    fetched_models: Vec<String>,
    models_status: String,
    fetching_models: bool,

    show_search: bool,
    search_query: String,

    show_project_modal: bool,
    editing_project_id: Option<String>,
    proj_name_buf: String,
    proj_desc_buf: String,
    proj_instr_buf: String,

    rename_chat_id: Option<String>,
    rename_chat_buf: String,
    rename_is_simple: bool,

    new_file_modal: bool,
    new_file_buf: String,

    // Terminal & Lint
    term_cmd_buf: String,
    term_output: String,
    lint_status: String,
    lint_is_err: bool,
}

fn default_state_path() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            return dir.join("monoai_rust_state.json");
        }
    }
    PathBuf::from("monoai_rust_state.json")
}

fn load_system_persian_font() -> Option<Vec<u8>> {
    let candidates = [
        r"C:\Windows\Fonts\Vazirmatn-Regular.ttf",
        r"C:\Windows\Fonts\segoeui.ttf",
        r"C:\Windows\Fonts\tahoma.ttf",
        r"C:\Windows\Fonts\arial.ttf",
        "/usr/share/fonts/truetype/noto/NotoSansArabic-Regular.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/System/Library/Fonts/Supplemental/Tahoma.ttf",
    ];
    for p in candidates {
        if let Ok(bytes) = std::fs::read(p) {
            return Some(bytes);
        }
    }
    None
}

fn apply_theme(ctx: &egui::Context, dark: bool) {
    let pal = Palette::from_dark(dark);
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.window_fill = pal.bg_strong;
    visuals.panel_fill = pal.bg_canvas;
    visuals.faint_bg_color = pal.bg_subtle;
    visuals.extreme_bg_color = if dark {
        egui::Color32::from_rgb(7, 7, 9)
    } else {
        egui::Color32::from_rgb(248, 248, 250)
    };

    visuals.widgets.noninteractive.bg_fill = pal.bg_card;
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, pal.border_subtle);
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, pal.text_primary);

    visuals.widgets.inactive.bg_fill = pal.bg_subtle;
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, pal.border_subtle);
    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, pal.text_secondary);
    visuals.widgets.inactive.rounding = egui::Rounding::same(10.0);

    visuals.widgets.hovered.bg_fill = pal.bg_active;
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, pal.border_strong);
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, pal.text_primary);
    visuals.widgets.hovered.rounding = egui::Rounding::same(10.0);

    visuals.widgets.active.bg_fill = pal.accent;
    visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0, pal.accent);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0, pal.accent_fg);
    visuals.widgets.active.rounding = egui::Rounding::same(10.0);

    visuals.selection.bg_fill = pal.bg_active;
    visuals.selection.stroke = egui::Stroke::new(1.0, pal.text_primary);
    visuals.window_rounding = egui::Rounding::same(16.0);
    visuals.window_stroke = egui::Stroke::new(1.0, pal.border_strong);

    ctx.set_visuals(visuals);
}

impl MonoDesktopApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        if let Some(font_bytes) = load_system_persian_font() {
            let mut fonts = egui::FontDefinitions::default();
            fonts.font_data.insert(
                "system_persian".to_owned(),
                egui::FontData::from_owned(font_bytes),
            );
            if let Some(fam) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
                fam.push("system_persian".to_owned());
            }
            if let Some(fam) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
                fam.push("system_persian".to_owned());
            }
            cc.egui_ctx.set_fonts(fonts);
        }

        let state_path = default_state_path();
        let state = load_state_from_path(&state_path);
        apply_theme(&cc.egui_ctx, state.settings.dark_mode);

        let active_file = state
            .active_scope()
            .files
            .keys()
            .next()
            .cloned()
            .unwrap_or_default();

        let (worker_tx, worker_rx) = mpsc::channel();

        Self {
            state_path,
            view: ActiveView::HarnessChat,
            applied_dark: Some(state.settings.dark_mode),
            settings_draft_provider: state.settings.provider,
            settings_draft_key: state.settings.api_key.clone(),
            settings_draft_url: state.settings.base_url.clone(),
            settings_draft_model: state.settings.custom_model.clone(),
            settings_draft_temp: state.settings.temperature,
            settings_draft_steps: state.settings.max_steps,
            state,
            show_sidebar: true,
            show_workspace: true,
            ide_tab: IdeTab::Files,
            active_file,
            composer_text: String::new(),
            status_toast: None,
            launch_time: None,
            typing_msg_ts: 0,
            typing_shown_chars: 0,
            is_running: false,
            running_label: String::new(),
            live_tools: Vec::new(),
            pending_approval: None,
            worker_tx,
            worker_rx,
            show_settings: false,
            fetched_models: Vec::new(),
            models_status: String::new(),
            fetching_models: false,
            show_search: false,
            search_query: String::new(),
            show_project_modal: false,
            editing_project_id: None,
            proj_name_buf: String::new(),
            proj_desc_buf: String::new(),
            proj_instr_buf: String::new(),
            rename_chat_id: None,
            rename_chat_buf: String::new(),
            rename_is_simple: false,
            new_file_modal: false,
            new_file_buf: String::new(),
            term_cmd_buf: String::new(),
            term_output: "MonoAI Terminal ready (native OS shell).\n".to_string(),
            lint_status: "Ready".to_string(),
            lint_is_err: false,
        }
    }

    fn pal(&self) -> Palette {
        Palette::from_dark(self.state.settings.dark_mode)
    }

    fn t(&self, en: &str, fa: &str) -> String {
        if self.state.settings.ui_rtl {
            persian::format_display_text(fa)
        } else {
            en.to_string()
        }
    }

    fn save(&self) {
        let _ = save_state_to_path(&self.state_path, &self.state);
    }

    fn toast(&mut self, msg: impl Into<String>) {
        self.status_toast = Some((msg.into(), now_ms() + 2600));
    }

    fn ensure_active_file(&mut self) {
        let scope = self.state.active_scope();
        if !scope.files.contains_key(&self.active_file) {
            self.active_file = scope.files.keys().next().cloned().unwrap_or_default();
        }
    }

    fn estimate_context_label(&self) -> String {
        let scope = self.state.active_scope();
        let mut chars = scope.instructions.len() + build_repo_map(&scope.files).len();
        if let Some(ref cid) = self.state.active_chat_id {
            if let Some(c) = self.state.chats.iter().find(|x| &x.id == cid) {
                for m in &c.messages {
                    chars += m.content.len() + m.thought.len();
                }
            }
        }
        let tok = chars / 4;
        let pct = ((tok as f32 / 32000.0) * 100.0).round().min(100.0) as u32;
        if tok >= 1000 {
            format!("~{:.1}k tok · {}%", tok as f32 / 1000.0, pct)
        } else {
            format!("~{} tok · {}%", tok, pct)
        }
    }

    fn open_settings(&mut self) {
        self.settings_draft_provider = self.state.settings.provider;
        self.settings_draft_key = self.state.settings.api_key.clone();
        self.settings_draft_url = self.state.settings.base_url.clone();
        self.settings_draft_model = self.state.settings.custom_model.clone();
        self.settings_draft_temp = self.state.settings.temperature;
        self.settings_draft_steps = self.state.settings.max_steps;
        self.models_status.clear();
        self.show_settings = true;
    }

    fn open_project_editor(&mut self, proj_id: Option<String>) {
        self.editing_project_id = proj_id.clone();
        if let Some(ref id) = proj_id {
            if let Some(p) = self.state.projects.iter().find(|x| &x.id == id) {
                self.proj_name_buf = p.name.clone();
                self.proj_desc_buf = p.desc.clone();
                self.proj_instr_buf = p.instructions.clone();
            }
        } else {
            self.proj_name_buf.clear();
            self.proj_desc_buf.clear();
            self.proj_instr_buf =
                "Keep code modular, clean, and verified with zero TODO stubs.".to_string();
        }
        self.show_project_modal = true;
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::K)) {
            self.show_search = true;
            self.search_query.clear();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if self.show_search {
                self.show_search = false;
            } else if self.show_settings {
                self.show_settings = false;
            } else if self.show_project_modal {
                self.show_project_modal = false;
            } else if self.rename_chat_id.is_some() {
                self.rename_chat_id = None;
            } else if self.new_file_modal {
                self.new_file_modal = false;
            }
        }
    }

    fn navigate_back(&mut self) {
        match self.view {
            ActiveView::SimpleChat => {
                if self.state.active_simple_chat_id.is_some() {
                    self.state.active_simple_chat_id = None;
                    self.save();
                } else {
                    self.view = ActiveView::HarnessChat;
                }
            }
            ActiveView::ProjectsGrid | ActiveView::Library | ActiveView::Plugins => {
                self.view = ActiveView::HarnessChat;
            }
            ActiveView::HarnessChat => {
                if self.state.active_chat_id.is_some() {
                    self.state.active_chat_id = None;
                    self.save();
                } else if self.state.active_project_id.is_some() {
                    self.state.active_project_id = None;
                    self.ensure_active_file();
                    self.save();
                }
            }
        }
    }

    fn poll_worker(&mut self) {
        while let Ok(ev) = self.worker_rx.try_recv() {
            match ev {
                WorkerEvent::Step { step, max_steps } => {
                    self.running_label = format!("Agent step {}/{} — verifying...", step, max_steps);
                }
                WorkerEvent::ToolDone(rec) => {
                    self.live_tools.push(rec);
                }
                WorkerEvent::NeedApproval {
                    tool_name,
                    target,
                    preview,
                    responder,
                } => {
                    self.pending_approval = Some(PendingApproval {
                        tool_name,
                        target,
                        preview,
                        responder,
                    });
                }
                WorkerEvent::TurnFinished { new_state, error } => {
                    self.state = new_state;
                    self.is_running = false;
                    self.running_label.clear();
                    self.live_tools.clear();
                    self.pending_approval = None;
                    // Start smooth typewriter animation on the newest assistant reply
                    let newest_ts = if self.view == ActiveView::SimpleChat {
                        self.state
                            .active_simple_chat_id
                            .as_ref()
                            .and_then(|id| self.state.simple_chats.iter().find(|c| &c.id == id))
                            .and_then(|c| c.messages.last())
                            .filter(|m| m.role == "assistant")
                            .map(|m| m.ts)
                            .unwrap_or(0)
                    } else {
                        self.state
                            .active_chat_id
                            .as_ref()
                            .and_then(|id| self.state.chats.iter().find(|c| &c.id == id))
                            .and_then(|c| c.messages.last())
                            .filter(|m| m.role == "assistant")
                            .map(|m| m.ts)
                            .unwrap_or(0)
                    };
                    if newest_ts != 0 {
                        self.typing_msg_ts = newest_ts;
                        self.typing_shown_chars = 0;
                    }
                    self.ensure_active_file();
                    self.save();
                    if let Some(err) = error {
                        self.toast(format!("API Error: {}", err));
                    }
                }
                WorkerEvent::ModelsFetched(res) => {
                    self.fetching_models = false;
                    match res {
                        Ok(list) => {
                            self.models_status =
                                format!("Connected! Found {} model(s).", list.len());
                            self.fetched_models = list;
                        }
                        Err(e) => {
                            self.models_status = format!("Connection failed: {}", e);
                            if self.settings_draft_provider == ProviderKind::Nvidia {
                                self.fetched_models = NVIDIA_POPULAR_MODELS
                                    .iter()
                                    .map(|s| (*s).to_string())
                                    .collect();
                            }
                        }
                    }
                }
                WorkerEvent::ShellDone(out) => {
                    self.term_output.push_str(&out);
                    self.term_output.push('\n');
                }
            }
        }
    }

    fn start_send(&mut self, prompt: String, ctx: &egui::Context) {
        let trimmed = prompt.trim().to_string();
        if trimmed.is_empty() || self.is_running {
            return;
        }

        let mut actual_prompt = trimmed.clone();
        if trimmed == "/clear" {
            self.state.active_chat_id = None;
            self.save();
            return;
        } else if trimmed == "/diff" {
            self.ide_tab = IdeTab::Diff;
            self.show_workspace = true;
            return;
        } else if let Some(rest) = trimmed.strip_prefix("/plan") {
            self.state.settings.harness_mode = HarnessMode::Plan;
            actual_prompt = if rest.trim().is_empty() {
                "Inspect the workspace and produce a crisp implementation plan.".to_string()
            } else {
                rest.trim().to_string()
            };
        } else if let Some(rest) = trimmed.strip_prefix("/review") {
            self.state.settings.harness_mode = HarnessMode::Review;
            actual_prompt = if rest.trim().is_empty() {
                "Audit all workspace files for bugs, edge cases, and architectural improvements."
                    .to_string()
            } else {
                rest.trim().to_string()
            };
        } else if let Some(rest) = trimmed.strip_prefix("/init") {
            self.state.settings.harness_mode = HarnessMode::Agent;
            actual_prompt = format!(
                "Inspect the workspace files and write a clear MONO.md rulebook. {}",
                rest.trim()
            );
        } else if let Some(rest) = trimmed.strip_prefix("/fix") {
            self.state.settings.harness_mode = HarnessMode::Agent;
            actual_prompt = format!(
                "Inspect workspace files, find any syntax or logic errors, and patch them cleanly. {}",
                rest.trim()
            );
        }

        self.view = ActiveView::HarnessChat;
        self.is_running = true;
        self.running_label = "Planning & inspecting repo...".to_string();
        self.live_tools.clear();
        self.pending_approval = None;

        let mut state_clone = self.state.clone();
        let tx = self.worker_tx.clone();
        let repaint_ctx = ctx.clone();

        std::thread::spawn(move || {
            let tx_approve = tx.clone();
            let ctx_approve = repaint_ctx.clone();
            let tx_prog = tx.clone();
            let ctx_prog = repaint_ctx.clone();

            let result = run_harness_turn(
                &mut state_clone,
                &actual_prompt,
                true,
                move |call: &ToolCall| {
                    let (resp_tx, resp_rx) = mpsc::channel::<bool>();
                    let target = if !call.path.is_empty() {
                        call.path.clone()
                    } else if !call.cmd.is_empty() {
                        call.cmd.clone()
                    } else {
                        "workspace".to_string()
                    };
                    let preview: String = if !call.cmd.is_empty() {
                        call.cmd.clone()
                    } else {
                        call.body.chars().take(600).collect()
                    };
                    let _ = tx_approve.send(WorkerEvent::NeedApproval {
                        tool_name: call.name.clone(),
                        target,
                        preview,
                        responder: resp_tx,
                    });
                    ctx_approve.request_repaint();
                    resp_rx.recv().unwrap_or(false)
                },
                move |prog| {
                    match prog {
                        HarnessProgress::StepStarted { step, max_steps } => {
                            let _ = tx_prog.send(WorkerEvent::Step { step, max_steps });
                        }
                        HarnessProgress::ToolExecuted(rec) => {
                            let _ = tx_prog.send(WorkerEvent::ToolDone(rec));
                        }
                        HarnessProgress::Completed(_) => {}
                    }
                    ctx_prog.request_repaint();
                },
            );

            let error = match result {
                Ok(_) => None,
                Err(e) => {
                    if let Some(ref cid) = state_clone.active_chat_id.clone() {
                        if let Some(chat) = state_clone.chats.iter_mut().find(|c| &c.id == cid) {
                            chat.messages.push(monoai_core::models::ChatMessage {
                                role: "assistant".to_string(),
                                mode: state_clone.settings.harness_mode,
                                content: format!(
                                    "API Error: {}\n\nClick Mono Core · API Key at the top to configure your provider or test connection.",
                                    e
                                ),
                                thought: String::new(),
                                tool_runs: Vec::new(),
                                checkpoint_id: None,
                                ts: now_ms(),
                            });
                        }
                    }
                    Some(e)
                }
            };

            let _ = tx.send(WorkerEvent::TurnFinished {
                new_state: state_clone,
                error,
            });
            repaint_ctx.request_repaint();
        });
    }

    fn start_simple_send(&mut self, prompt: String, ctx: &egui::Context) {
        let trimmed = prompt.trim().to_string();
        if trimmed.is_empty() || self.is_running {
            return;
        }
        if trimmed == "/clear" {
            self.state.active_simple_chat_id = None;
            self.save();
            return;
        }

        self.view = ActiveView::SimpleChat;
        self.is_running = true;
        self.running_label = self.t("Mono is composing...", "مونو در حال نوشتن...");
        self.live_tools.clear();
        self.pending_approval = None;

        let mut state_clone = self.state.clone();
        let tx = self.worker_tx.clone();
        let repaint_ctx = ctx.clone();

        std::thread::spawn(move || {
            let result = run_simple_chat_turn(&mut state_clone, &trimmed);
            let error = match result {
                Ok(_) => None,
                Err(e) => {
                    if let Some(ref cid) = state_clone.active_simple_chat_id.clone() {
                        if let Some(chat) =
                            state_clone.simple_chats.iter_mut().find(|c| &c.id == cid)
                        {
                            chat.messages.push(monoai_core::models::ChatMessage {
                                role: "assistant".to_string(),
                                mode: HarnessMode::Chat,
                                content: format!(
                                    "API Error: {}\n\nClick Mono Core · API Key at the top to verify your settings.",
                                    e
                                ),
                                thought: String::new(),
                                tool_runs: Vec::new(),
                                checkpoint_id: None,
                                ts: now_ms(),
                            });
                        }
                    }
                    Some(e)
                }
            };
            let _ = tx.send(WorkerEvent::TurnFinished {
                new_state: state_clone,
                error,
            });
            repaint_ctx.request_repaint();
        });
    }

    fn trigger_fetch_models(&mut self, ctx: &egui::Context) {
        if self.fetching_models {
            return;
        }
        self.fetching_models = true;
        self.models_status = format!(
            "Connecting to {} (Native Rust TLS)...",
            self.settings_draft_provider.display_name()
        );
        self.fetched_models.clear();

        let mut temp = self.state.settings.clone();
        temp.provider = self.settings_draft_provider;
        temp.api_key = self.settings_draft_key.trim().to_string();
        temp.base_url = self.settings_draft_url.trim().to_string();

        let tx = self.worker_tx.clone();
        let repaint_ctx = ctx.clone();
        std::thread::spawn(move || {
            let res = fetch_models(&temp);
            let _ = tx.send(WorkerEvent::ModelsFetched(res));
            repaint_ctx.request_repaint();
        });
    }

    // =========================================================================
    // LEFT SIDEBAR — exact structure of monoai_4.html
    // =========================================================================
    fn render_sidebar(&mut self, ctx: &egui::Context) {
        let pal = self.pal();
        let mut new_chat_click = false;
        let mut open_search_click = false;
        let mut switch_view_to: Option<ActiveView> = None;
        let mut enter_proj: Option<String> = None;
        let mut edit_proj: Option<String> = None;
        let mut del_proj: Option<String> = None;
        let mut star_proj: Option<String> = None;
        let mut new_proj_click = false;
        let mut open_chat: Option<(String, bool)> = None;
        let mut rename_chat: Option<(String, String, bool)> = None;
        let mut del_chat: Option<(String, bool)> = None;
        let mut open_settings_click = false;
        let mut collapse_click = false;

        let in_simple = self.view == ActiveView::SimpleChat;
        let prov_name = self.state.settings.provider.display_name();

        egui::SidePanel::left("left_sidebar")
            .resizable(true)
            .default_width(266.0)
            .min_width(220.0)
            .max_width(340.0)
            .frame(
                egui::Frame::none()
                    .fill(pal.bg_sidebar)
                    .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                    .inner_margin(egui::Margin::symmetric(11.0, 12.0)),
            )
            .show(ctx, |ui| {
                // Brand row: 8-ray star + serif MonoAI + HARNESS badge + toggle
                ui.horizontal(|ui| {
                    logo::paint_mono_logo(ui, 22.0, pal.accent, None);
                    ui.label(
                        egui::RichText::new("MonoAI")
                            .size(18.5)
                            .strong()
                            .family(egui::FontFamily::Proportional)
                            .color(pal.text_primary),
                    );
                    egui::Frame::none()
                        .fill(pal.bg_subtle)
                        .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                        .rounding(egui::Rounding::same(6.0))
                        .inner_margin(egui::Margin::symmetric(5.0, 1.5))
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new("HARNESS")
                                    .size(9.0)
                                    .color(pal.text_secondary),
                            );
                        });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if icon_button(
                            ui,
                            IconKind::Workspace,
                            26.0,
                            pal.text_secondary,
                            egui::Color32::TRANSPARENT,
                            egui::Color32::TRANSPARENT,
                            "Toggle Sidebar",
                        )
                        .clicked()
                        {
                            collapse_click = true;
                        }
                    });
                });

                ui.add_space(10.0);

                // Full-width subtle glassy "+ New Chat" button
                let new_label = if in_simple {
                    self.t("+  New Simple Chat", "+  چت ساده جدید")
                } else {
                    self.t("+  New Chat", "+  چت جدید")
                };
                if ui
                    .add_sized(
                        [ui.available_width(), 34.0],
                        egui::Button::new(
                            egui::RichText::new(new_label)
                                .size(13.0)
                                .color(pal.text_primary),
                        )
                        .fill(egui::Color32::from_rgb(24, 24, 28))
                        .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                        .rounding(egui::Rounding::same(11.0)),
                    )
                    .clicked()
                {
                    new_chat_click = true;
                }

                ui.add_space(8.0);

                // Primary Nav Items matching monoai_4.html (+ Simple Chat)
                if sidebar_nav_row(ui, IconKind::Search, &self.t("Search", "جستجو"), false, Some("Ctrl+K"), pal) {
                    open_search_click = true;
                }
                if sidebar_nav_row(ui, IconKind::Code, &self.t("Harness", "هارنس کد"), self.view == ActiveView::HarnessChat, None, pal) {
                    switch_view_to = Some(ActiveView::HarnessChat);
                }
                if sidebar_nav_row(ui, IconKind::Chat, &self.t("Simple Chat", "چت ساده"), self.view == ActiveView::SimpleChat, None, pal) {
                    switch_view_to = Some(ActiveView::SimpleChat);
                }
                if sidebar_nav_row(ui, IconKind::Folder, &self.t("Projects", "پروژه‌ها"), self.view == ActiveView::ProjectsGrid, None, pal) {
                    switch_view_to = Some(ActiveView::ProjectsGrid);
                }
                if sidebar_nav_row(
                    ui,
                    IconKind::Book,
                    &self.t("Library", "کتابخانه"),
                    self.view == ActiveView::Library,
                    if self.state.library.is_empty() { None } else { Some("saved") },
                    pal,
                ) {
                    switch_view_to = Some(ActiveView::Library);
                }
                if sidebar_nav_row(ui, IconKind::Plugins, &self.t("Plugins", "افزونه‌ها"), self.view == ActiveView::Plugins, None, pal) {
                    switch_view_to = Some(ActiveView::Plugins);
                }

                ui.add_space(6.0);
                ui.separator();
                ui.add_space(4.0);

                // SEPARATED PROJECTS BAR & CHATS BAR
                if in_simple {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(self.t("SIMPLE CHATS", "چت‌های ساده"))
                                .size(10.5)
                                .strong()
                                .color(pal.text_muted),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("+ New").clicked() {
                                new_chat_click = true;
                            }
                        });
                    });
                    ui.add_space(4.0);
                    let list_h = (ui.available_height() - 56.0).max(80.0);
                    egui::ScrollArea::vertical()
                        .id_salt("sb_simple_chats")
                        .max_height(list_h)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let mut idx_list: Vec<usize> = (0..self.state.simple_chats.len()).collect();
                            idx_list.sort_by(|&a, &b| {
                                self.state.simple_chats[b].updated_at.cmp(&self.state.simple_chats[a].updated_at)
                            });
                            if idx_list.is_empty() {
                                ui.label(egui::RichText::new("No simple chats yet").size(11.5).color(pal.text_muted));
                            }
                            for idx in idx_list {
                                let c = &self.state.simple_chats[idx];
                                let active = self.state.active_simple_chat_id.as_deref() == Some(c.id.as_str());
                                let fill = if active { pal.bg_active } else { egui::Color32::TRANSPARENT };
                                egui::Frame::none()
                                    .fill(fill)
                                    .rounding(egui::Rounding::same(9.0))
                                    .inner_margin(egui::Margin::symmetric(8.0, 5.0))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            let disp = persian::format_display_text(&c.title);
                                            let col = if active { pal.text_primary } else { pal.text_secondary };
                                            if ui.selectable_label(false, egui::RichText::new(disp).size(12.4).color(col)).clicked() {
                                                open_chat = Some((c.id.clone(), true));
                                            }
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                if icon_button(ui, IconKind::Trash, 18.0, pal.accent_err, egui::Color32::TRANSPARENT, egui::Color32::TRANSPARENT, "Delete").clicked() {
                                                    del_chat = Some((c.id.clone(), true));
                                                }
                                                if icon_button(ui, IconKind::Edit, 18.0, pal.text_muted, egui::Color32::TRANSPARENT, egui::Color32::TRANSPARENT, "Rename").clicked() {
                                                    rename_chat = Some((c.id.clone(), c.title.clone(), true));
                                                }
                                            });
                                        });
                                    });
                            }
                        });
                } else {
                    // 1. PROJECTS BAR
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(self.t("PROJECTS", "پروژه‌ها"))
                                .size(10.5)
                                .strong()
                                .color(pal.text_muted),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("+ New").clicked() {
                                new_proj_click = true;
                            }
                        });
                    });
                    ui.add_space(3.0);

                    egui::ScrollArea::vertical()
                        .id_salt("sb_projects_list")
                        .max_height(155.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let mut sorted_idx: Vec<usize> = (0..self.state.projects.len()).collect();
                            sorted_idx.sort_by(|&a, &b| {
                                self.state.projects[b]
                                    .starred
                                    .cmp(&self.state.projects[a].starred)
                                    .then(self.state.projects[b].updated_at.cmp(&self.state.projects[a].updated_at))
                            });
                            if sorted_idx.is_empty() {
                                ui.label(egui::RichText::new("No projects yet").size(11.5).color(pal.text_muted));
                            }
                            for idx in sorted_idx {
                                let p = &self.state.projects[idx];
                                let active = self.state.active_project_id.as_deref() == Some(p.id.as_str())
                                    && self.view == ActiveView::HarnessChat;
                                let c_count = self.state.chats.iter().filter(|c| c.project_id.as_deref() == Some(p.id.as_str())).count();
                                let f_count = p.files.len();
                                let fill = if active { pal.bg_active } else { egui::Color32::TRANSPARENT };
                                egui::Frame::none()
                                    .fill(fill)
                                    .rounding(egui::Rounding::same(9.0))
                                    .inner_margin(egui::Margin::symmetric(6.0, 4.5))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            if icon_button(
                                                ui,
                                                if p.starred { IconKind::StarFilled } else { IconKind::Star },
                                                18.0,
                                                if p.starred { pal.accent } else { pal.text_muted },
                                                egui::Color32::TRANSPARENT,
                                                egui::Color32::TRANSPARENT,
                                                "Star",
                                            ).clicked() {
                                                star_proj = Some(p.id.clone());
                                            }
                                            let disp = persian::format_display_text(&p.name);
                                            let col = if active { pal.text_primary } else { pal.text_secondary };
                                            if ui.selectable_label(false, egui::RichText::new(disp).size(12.3).color(col)).clicked() {
                                                enter_proj = Some(p.id.clone());
                                            }
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                if icon_button(ui, IconKind::Trash, 17.0, pal.accent_err, egui::Color32::TRANSPARENT, egui::Color32::TRANSPARENT, "Delete").clicked() {
                                                    del_proj = Some(p.id.clone());
                                                }
                                                if icon_button(ui, IconKind::Edit, 17.0, pal.text_muted, egui::Color32::TRANSPARENT, egui::Color32::TRANSPARENT, "Edit").clicked() {
                                                    edit_proj = Some(p.id.clone());
                                                }
                                                ui.label(egui::RichText::new(format!("{}f·{}c", f_count, c_count)).size(9.8).color(pal.text_muted));
                                            });
                                        });
                                    });
                            }
                        });

                    ui.add_space(5.0);
                    ui.separator();
                    ui.add_space(4.0);

                    // 2. GENERAL CHATS BAR
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(self.t("CHATS", "گفتگوها"))
                                .size(10.5)
                                .strong()
                                .color(pal.text_muted),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("+ Chat").clicked() {
                                new_chat_click = true;
                            }
                        });
                    });
                    ui.add_space(3.0);

                    let list_h = (ui.available_height() - 56.0).max(80.0);
                    egui::ScrollArea::vertical()
                        .id_salt("sb_general_chats")
                        .max_height(list_h)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let mut general: Vec<usize> = self
                                .state
                                .chats
                                .iter()
                                .enumerate()
                                .filter(|(_, c)| c.project_id.is_none())
                                .map(|(i, _)| i)
                                .collect();
                            general.sort_by(|&a, &b| {
                                self.state.chats[b].updated_at.cmp(&self.state.chats[a].updated_at)
                            });
                            if general.is_empty() {
                                ui.label(egui::RichText::new("No chats yet").size(11.5).color(pal.text_muted));
                            }
                            for idx in general {
                                let c = &self.state.chats[idx];
                                let active = self.state.active_chat_id.as_deref() == Some(c.id.as_str())
                                    && self.view == ActiveView::HarnessChat;
                                let fill = if active { pal.bg_active } else { egui::Color32::TRANSPARENT };
                                egui::Frame::none()
                                    .fill(fill)
                                    .rounding(egui::Rounding::same(9.0))
                                    .inner_margin(egui::Margin::symmetric(8.0, 4.5))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            let disp = persian::format_display_text(&c.title);
                                            let col = if active { pal.text_primary } else { pal.text_secondary };
                                            if ui.selectable_label(false, egui::RichText::new(disp).size(12.3).color(col)).clicked() {
                                                open_chat = Some((c.id.clone(), false));
                                            }
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                if icon_button(ui, IconKind::Trash, 17.0, pal.accent_err, egui::Color32::TRANSPARENT, egui::Color32::TRANSPARENT, "Delete").clicked() {
                                                    del_chat = Some((c.id.clone(), false));
                                                }
                                                if icon_button(ui, IconKind::Edit, 17.0, pal.text_muted, egui::Color32::TRANSPARENT, egui::Color32::TRANSPARENT, "Rename").clicked() {
                                                    rename_chat = Some((c.id.clone(), c.title.clone(), false));
                                                }
                                            });
                                        });
                                    });
                            }
                        });
                }

                // Footer Profile + Settings gear (matching .sidebar-footer in monoai_4.html)
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.horizontal(|ui| {
                        let (av_rect, av_resp) = ui.allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::click());
                        ui.painter().circle_filled(av_rect.center(), 13.5, egui::Color32::from_rgb(46, 46, 54));
                        ui.painter().circle_stroke(av_rect.center(), 13.5, egui::Stroke::new(1.0, pal.border_strong));
                        ui.painter().text(
                            av_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "M",
                            egui::FontId::proportional(12.0),
                            pal.text_primary,
                        );
                        if av_resp.clicked() {
                            open_settings_click = true;
                        }
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.label(egui::RichText::new("Mono User").size(12.0).color(pal.text_primary));
                            ui.label(
                                egui::RichText::new(format!("Harness · {}", prov_name))
                                    .size(10.0)
                                    .color(pal.text_muted),
                            );
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if icon_button(
                                ui,
                                IconKind::Gear,
                                28.0,
                                pal.text_secondary,
                                egui::Color32::TRANSPARENT,
                                egui::Color32::TRANSPARENT,
                                "API & Harness Settings",
                            )
                            .clicked()
                            {
                                open_settings_click = true;
                            }
                        });
                    });
                    ui.separator();
                });
            });

        if collapse_click {
            self.show_sidebar = false;
        }
        if open_search_click {
            self.show_search = true;
            self.search_query.clear();
        }
        if let Some(v) = switch_view_to {
            self.view = v;
        }
        if new_chat_click {
            if in_simple {
                self.state.active_simple_chat_id = None;
            } else {
                self.state.active_project_id = None;
                self.state.active_chat_id = None;
                self.view = ActiveView::HarnessChat;
                self.ensure_active_file();
            }
            self.save();
        }
        if new_proj_click {
            self.open_project_editor(None);
        }
        if let Some(id) = star_proj {
            if let Some(p) = self.state.projects.iter_mut().find(|x| x.id == id) {
                p.starred = !p.starred;
            }
            self.save();
        }
        if let Some(id) = enter_proj {
            self.state.active_project_id = Some(id);
            self.state.active_chat_id = None;
            self.view = ActiveView::HarnessChat;
            self.ensure_active_file();
            self.save();
        }
        if let Some(id) = edit_proj {
            self.open_project_editor(Some(id));
        }
        if let Some(id) = del_proj {
            self.state.delete_project(&id);
            self.ensure_active_file();
            self.save();
            self.toast("Project deleted");
        }
        if let Some((cid, is_simple)) = open_chat {
            if is_simple {
                self.state.active_simple_chat_id = Some(cid);
                self.view = ActiveView::SimpleChat;
            } else if let Some(c) = self.state.chats.iter().find(|x| x.id == cid) {
                self.state.active_project_id = c.project_id.clone();
                self.state.active_chat_id = Some(cid);
                self.view = ActiveView::HarnessChat;
                self.ensure_active_file();
            }
            self.save();
        }
        if let Some((id, title, is_simple)) = rename_chat {
            self.rename_chat_id = Some(id);
            self.rename_chat_buf = title;
            self.rename_is_simple = is_simple;
        }
        if let Some((id, is_simple)) = del_chat {
            if is_simple {
                self.state.delete_simple_chat(&id);
            } else {
                self.state.delete_chat(&id);
            }
            self.save();
            self.toast("Chat deleted");
        }
        if open_settings_click {
            self.open_settings();
        }
    }

    // =========================================================================
    // TOP BAR — exact centered "Mono Core · <Provider>" pill from monoai_4.html
    // =========================================================================
    fn render_top_bar(&mut self, ctx: &egui::Context) {
        let pal = self.pal();
        let can_back = match self.view {
            ActiveView::SimpleChat => self.state.active_simple_chat_id.is_some(),
            ActiveView::ProjectsGrid | ActiveView::Library | ActiveView::Plugins => true,
            ActiveView::HarnessChat => {
                self.state.active_chat_id.is_some() || self.state.active_project_id.is_some()
            }
        };
        let mut back_clicked = false;
        let mut open_settings_click = false;
        let ctx_label = self.estimate_context_label();

        egui::TopBottomPanel::top("top_bar")
            .frame(
                egui::Frame::none()
                    .fill(if pal.dark {
                        egui::Color32::from_rgb(8, 8, 10)
                    } else {
                        pal.bg_canvas
                    })
                    .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                    .inner_margin(egui::Margin::symmetric(12.0, 8.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if icon_button(
                        ui,
                        IconKind::Menu,
                        30.0,
                        pal.text_secondary,
                        egui::Color32::TRANSPARENT,
                        egui::Color32::TRANSPARENT,
                        "Toggle Sidebar",
                    )
                    .clicked()
                    {
                        self.show_sidebar = !self.show_sidebar;
                    }

                    if can_back
                        && icon_button(
                            ui,
                            IconKind::Back,
                            30.0,
                            pal.text_secondary,
                            egui::Color32::TRANSPARENT,
                            egui::Color32::TRANSPARENT,
                            "Back",
                        )
                        .clicked()
                    {
                        back_clicked = true;
                    }

                    let prov_hint = if !self.state.settings.api_key.is_empty()
                        || !self.state.settings.provider.needs_api_key()
                    {
                        self.state.settings.provider.display_name().to_string()
                    } else {
                        "API Key".to_string()
                    };

                    // Centered Mono Core · API Key pill
                    let avail = ui.available_width();
                    let pill_w = 210.0;
                    let right_reserve = 230.0;
                    let pad_left = ((avail - pill_w - right_reserve) * 0.5).max(8.0);
                    ui.add_space(pad_left);

                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new(format!("Mono Core  ·  {}", prov_hint))
                                    .size(12.2)
                                    .color(pal.text_primary),
                            )
                            .fill(pal.bg_card)
                            .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                            .rounding(egui::Rounding::same(18.0))
                            .min_size(egui::vec2(pill_w.min(avail * 0.6), 29.0)),
                        )
                        .clicked()
                    {
                        open_settings_click = true;
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if self.view == ActiveView::HarnessChat {
                            let ws_fill = if self.show_workspace {
                                pal.bg_active
                            } else {
                                pal.bg_card
                            };
                            let ws_col = if self.show_workspace {
                                pal.text_primary
                            } else {
                                pal.text_secondary
                            };
                            if ui
                                .add(
                                    egui::Button::new(
                                        egui::RichText::new("Workspace")
                                            .size(11.4)
                                            .color(ws_col),
                                    )
                                    .fill(ws_fill)
                                    .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                                    .rounding(egui::Rounding::same(8.0)),
                                )
                                .clicked()
                            {
                                self.show_workspace = !self.show_workspace;
                            }
                        }

                        if icon_button(
                            ui,
                            if self.state.settings.dark_mode {
                                IconKind::Sun
                            } else {
                                IconKind::Moon
                            },
                            28.0,
                            pal.text_secondary,
                            egui::Color32::TRANSPARENT,
                            egui::Color32::TRANSPARENT,
                            "Toggle Theme",
                        )
                        .clicked()
                        {
                            self.state.settings.dark_mode = !self.state.settings.dark_mode;
                            self.save();
                        }

                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new(if self.state.settings.ui_rtl {
                                        "FA"
                                    } else {
                                        "EN"
                                    })
                                    .size(10.8)
                                    .strong()
                                    .color(pal.text_secondary),
                                )
                                .fill(pal.bg_card)
                                .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                                .rounding(egui::Rounding::same(8.0)),
                            )
                            .on_hover_text("Toggle Persian RTL UI")
                            .clicked()
                        {
                            self.state.settings.ui_rtl = !self.state.settings.ui_rtl;
                            self.save();
                        }

                        if self.view == ActiveView::HarnessChat {
                            egui::Frame::none()
                                .fill(pal.bg_card)
                                .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                                .rounding(egui::Rounding::same(8.0))
                                .inner_margin(egui::Margin::symmetric(8.0, 4.0))
                                .show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new(&ctx_label)
                                            .monospace()
                                            .size(10.5)
                                            .color(pal.text_muted),
                                    );
                                });
                        }

                        if let Some((ref msg, until)) = self.status_toast {
                            if now_ms() < until {
                                ui.label(egui::RichText::new(msg).size(11.5).color(pal.accent_ok));
                            }
                        }
                    });
                });
            });

        if back_clicked {
            self.navigate_back();
        }
        if open_settings_click {
            self.open_settings();
        }
    }

    // Claude-style Project Top Bar right under the header (matching #projectTopBar in monoai_4.html)
    fn render_project_top_bar(&mut self, ctx: &egui::Context) {
        if self.view != ActiveView::HarnessChat {
            return;
        }
        let Some(active_pid) = self.state.active_project_id.clone() else {
            return;
        };
        let Some((proj_name, is_starred, file_count)) = self
            .state
            .projects
            .iter()
            .find(|p| p.id == active_pid)
            .map(|p| (p.name.clone(), p.starred, p.files.len()))
        else {
            return;
        };

        let pal = self.pal();
        let mut exit_proj = false;
        let mut switch_to_proj: Option<String> = None;
        let mut toggle_star = false;
        let mut edit_proj = false;
        let mut new_proj_chat = false;
        let mut open_monomd = false;

        egui::TopBottomPanel::top("project_top_bar")
            .frame(
                egui::Frame::none()
                    .fill(if pal.dark {
                        egui::Color32::from_rgb(14, 14, 18)
                    } else {
                        pal.bg_card
                    })
                    .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                    .inner_margin(egui::Margin::symmetric(14.0, 6.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.small_button("← Projects").clicked() {
                        exit_proj = true;
                    }
                    let proj_list: Vec<(String, String)> = self
                        .state
                        .projects
                        .iter()
                        .map(|p| (p.id.clone(), p.name.clone()))
                        .collect();
                    egui::ComboBox::from_id_salt("ptb_project_switcher")
                        .selected_text(persian::format_display_text(&proj_name))
                        .show_ui(ui, |ui| {
                            for (pid, pname) in proj_list {
                                let sel = pid == active_pid;
                                if ui
                                    .selectable_label(sel, persian::format_display_text(&pname))
                                    .clicked()
                                {
                                    switch_to_proj = Some(pid);
                                }
                            }
                        });
                    if icon_button(
                        ui,
                        if is_starred { IconKind::StarFilled } else { IconKind::Star },
                        24.0,
                        if is_starred { pal.accent } else { pal.text_muted },
                        egui::Color32::TRANSPARENT,
                        egui::Color32::TRANSPARENT,
                        "Star project",
                    )
                    .clicked()
                    {
                        toggle_star = true;
                    }
                    if icon_button(
                        ui,
                        IconKind::Edit,
                        24.0,
                        pal.text_secondary,
                        egui::Color32::TRANSPARENT,
                        egui::Color32::TRANSPARENT,
                        "Edit project",
                    )
                    .clicked()
                    {
                        edit_proj = true;
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button(format!("MONO.md ({})", file_count)).clicked() {
                            open_monomd = true;
                        }
                        if ui.small_button("+ New chat").clicked() {
                            new_proj_chat = true;
                        }
                    });
                });
            });

        if exit_proj {
            self.state.active_project_id = None;
            self.state.active_chat_id = None;
            self.view = ActiveView::ProjectsGrid;
            self.save();
        }
        if let Some(pid) = switch_to_proj {
            self.state.active_project_id = Some(pid);
            self.state.active_chat_id = None;
            self.ensure_active_file();
            self.save();
        }
        if toggle_star {
            if let Some(p) = self.state.projects.iter_mut().find(|x| x.id == active_pid) {
                p.starred = !p.starred;
            }
            self.save();
        }
        if edit_proj {
            self.open_project_editor(Some(active_pid));
        }
        if new_proj_chat {
            self.state.active_chat_id = None;
            self.save();
        }
        if open_monomd {
            self.ide_tab = IdeTab::MonoMd;
            self.show_workspace = true;
        }
    }

    // =========================================================================
    // RIGHT WORKSPACE IDE PANEL (Files & Editor | MONO.md | Diff | Terminal)
    // =========================================================================
    fn render_workspace_panel(&mut self, ctx: &egui::Context) {
        if !self.show_workspace || self.view != ActiveView::HarnessChat {
            return;
        }
        let pal = self.pal();
        egui::SidePanel::right("right_workspace")
            .resizable(true)
            .default_width(470.0)
            .min_width(320.0)
            .max_width(760.0)
            .frame(
                egui::Frame::none()
                    .fill(pal.bg_sidebar)
                    .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                    .inner_margin(egui::Margin::symmetric(10.0, 10.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    for (tab, label) in [
                        (IdeTab::Files, "Files & Editor"),
                        (IdeTab::MonoMd, "MONO.md"),
                        (IdeTab::Diff, "Diff"),
                        (IdeTab::Terminal, "Terminal"),
                    ] {
                        let active = self.ide_tab == tab;
                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new(label).size(11.8).color(if active {
                                        pal.text_primary
                                    } else {
                                        pal.text_muted
                                    }),
                                )
                                .fill(if active {
                                    pal.bg_active
                                } else {
                                    egui::Color32::TRANSPARENT
                                })
                                .stroke(egui::Stroke::new(
                                    1.0,
                                    if active {
                                        pal.border_subtle
                                    } else {
                                        egui::Color32::TRANSPARENT
                                    },
                                ))
                                .rounding(egui::Rounding::same(8.0)),
                            )
                            .clicked()
                        {
                            self.ide_tab = tab;
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("×").clicked() {
                            self.show_workspace = false;
                        }
                    });
                });
                ui.add_space(6.0);
                ui.separator();
                ui.add_space(6.0);

                match self.ide_tab {
                    IdeTab::Files => self.render_ide_files_tab(ui),
                    IdeTab::MonoMd => self.render_ide_monomd_tab(ui),
                    IdeTab::Diff => self.render_ide_diff_tab(ui),
                    IdeTab::Terminal => self.render_ide_terminal_tab(ui, ctx),
                }
            });
    }

    fn render_ide_files_tab(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal();
        let mut open_folder_click = false;
        let mut run_lint_click = false;
        let mut copy_click = false;

        ui.horizontal_wrapped(|ui| {
            if ui.small_button("+ File").clicked() {
                self.new_file_buf = "module.rs".to_string();
                self.new_file_modal = true;
            }
            if ui.small_button("Open Folder").clicked() {
                open_folder_click = true;
            }
            if ui.small_button("Diff").clicked() {
                self.ide_tab = IdeTab::Diff;
            }
            if ui.small_button("Lint").clicked() {
                run_lint_click = true;
            }
            if ui.small_button("Copy").clicked() {
                copy_click = true;
            }
        });

        if open_folder_click {
            if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                match load_local_folder_into_scope(&mut self.state, &folder) {
                    Ok(n) => {
                        self.ensure_active_file();
                        self.save();
                        self.toast(format!("Mounted {} ({} files)", folder.display(), n));
                    }
                    Err(e) => self.toast(format!("Folder error: {}", e)),
                }
            }
        }

        let local_dir = self.state.active_scope().local_dir.clone();
        if !local_dir.is_empty() {
            ui.label(
                egui::RichText::new(format!("Disk: {}", local_dir))
                    .size(10.5)
                    .monospace()
                    .color(pal.accent_ok),
            );
        }
        ui.add_space(4.0);

        let mut select_file: Option<String> = None;
        let mut del_file: Option<String> = None;
        egui::Frame::none()
            .fill(if pal.dark {
                egui::Color32::from_rgb(8, 8, 10)
            } else {
                pal.bg_card
            })
            .stroke(egui::Stroke::new(1.0, pal.border_subtle))
            .rounding(egui::Rounding::same(10.0))
            .inner_margin(egui::Margin::symmetric(6.0, 5.0))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("ws_file_list")
                    .max_height(124.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let paths: Vec<String> =
                            self.state.active_scope().files.keys().cloned().collect();
                        for p in paths {
                            let is_sel = p == self.active_file;
                            let line_cnt = self
                                .state
                                .active_scope()
                                .files
                                .get(&p)
                                .map(|s| s.lines().count())
                                .unwrap_or(0);
                            egui::Frame::none()
                                .fill(if is_sel {
                                    pal.bg_active
                                } else {
                                    egui::Color32::TRANSPARENT
                                })
                                .rounding(egui::Rounding::same(7.0))
                                .inner_margin(egui::Margin::symmetric(6.0, 3.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let txt = egui::RichText::new(&p)
                                            .monospace()
                                            .size(11.6)
                                            .color(if is_sel {
                                                pal.text_primary
                                            } else {
                                                pal.text_secondary
                                            });
                                        if ui.selectable_label(false, txt).clicked() {
                                            select_file = Some(p.clone());
                                        }
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if icon_button(
                                                    ui,
                                                    IconKind::Trash,
                                                    17.0,
                                                    pal.accent_err,
                                                    egui::Color32::TRANSPARENT,
                                                    egui::Color32::TRANSPARENT,
                                                    "Delete file",
                                                )
                                                .clicked()
                                                {
                                                    del_file = Some(p.clone());
                                                }
                                                ui.label(
                                                    egui::RichText::new(format!("{}L", line_cnt))
                                                        .monospace()
                                                        .size(10.0)
                                                        .color(pal.text_muted),
                                                );
                                            },
                                        );
                                    });
                                });
                        }
                    });
            });

        if let Some(f) = select_file {
            self.active_file = f;
        }
        if let Some(f) = del_file {
            let ld = self.state.active_scope().local_dir.clone();
            self.state.active_scope_mut().files.remove(&f);
            monoai_core::harness::delete_file_from_local_dir(&ld, &f);
            self.ensure_active_file();
            self.save();
        }

        ui.add_space(6.0);

        if !self.active_file.is_empty() {
            let path = self.active_file.clone();
            let ld = self.state.active_scope().local_dir.clone();
            let mut edited_content = self
                .state
                .active_scope()
                .files
                .get(&path)
                .cloned()
                .unwrap_or_default();

            let editor_h = (ui.available_height() - 28.0).max(120.0);
            let mut changed = false;
            egui::Frame::none()
                .fill(if pal.dark {
                    egui::Color32::from_rgb(7, 7, 9)
                } else {
                    pal.bg_card
                })
                .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                .rounding(egui::Rounding::same(10.0))
                .inner_margin(egui::Margin::symmetric(6.0, 6.0))
                .show(ui, |ui| {
                    egui::ScrollArea::both()
                        .id_salt("code_editor_scroll")
                        .max_height(editor_h)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let resp = ui.add(
                                egui::TextEdit::multiline(&mut edited_content)
                                    .code_editor()
                                    .frame(false)
                                    .desired_width(f32::INFINITY)
                                    .desired_rows(22),
                            );
                            changed = resp.changed();
                        });
                });

            if changed {
                self.state
                    .active_scope_mut()
                    .files
                    .insert(path.clone(), edited_content.clone());
                sync_file_to_local_dir(&ld, &path, &edited_content);
                self.save();
            }
            if run_lint_click {
                match lint_file(&path, &edited_content) {
                    Ok(()) => {
                        self.lint_status = format!("Lint OK ({})", path);
                        self.lint_is_err = false;
                    }
                    Err(errs) => {
                        self.lint_status = errs.join(" | ");
                        self.lint_is_err = true;
                    }
                }
            }
            if copy_click {
                ui.ctx().copy_text(edited_content);
                self.toast("File copied");
            }
        } else {
            ui.label(egui::RichText::new("No file selected.").color(pal.text_muted));
        }

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(if self.active_file.is_empty() {
                    "No file"
                } else {
                    &self.active_file
                })
                .monospace()
                .size(10.8)
                .color(pal.text_muted),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(&self.lint_status)
                        .size(10.8)
                        .monospace()
                        .color(if self.lint_is_err {
                            pal.accent_err
                        } else {
                            pal.accent_ok
                        }),
                );
            });
        });
    }

    fn render_ide_monomd_tab(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal();
        ui.label(
            egui::RichText::new("MONO.md — Project Rules & Instructions")
                .strong()
                .size(12.5)
                .color(pal.text_primary),
        );
        ui.add_space(4.0);
        let mut instr = self.state.active_scope().instructions.clone();
        if ui
            .add(
                egui::TextEdit::multiline(&mut instr)
                    .desired_rows(10)
                    .desired_width(f32::INFINITY),
            )
            .changed()
        {
            self.state.active_scope_mut().instructions = instr;
            self.save();
        }
        ui.add_space(12.0);
        ui.label(
            egui::RichText::new("Architecture Memory & Notes")
                .strong()
                .size(12.5)
                .color(pal.text_primary),
        );
        ui.add_space(4.0);
        let mut notes = self.state.active_scope().notes.clone();
        if ui
            .add(
                egui::TextEdit::multiline(&mut notes)
                    .desired_rows(6)
                    .desired_width(f32::INFINITY),
            )
            .changed()
        {
            self.state.active_scope_mut().notes = notes;
            self.save();
        }
    }

    fn render_ide_diff_tab(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal();
        let mut restore_latest = false;
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("Changes since last checkpoint")
                    .strong()
                    .color(pal.text_primary),
            );
            if ui.small_button("↺ Restore Checkpoint").clicked() {
                restore_latest = true;
            }
        });
        ui.add_space(6.0);

        if restore_latest {
            if let Some(cp_id) = self
                .state
                .active_scope()
                .checkpoints
                .last()
                .map(|c| c.id.clone())
            {
                if let Ok(lbl) = self.state.restore_checkpoint(&cp_id) {
                    self.ensure_active_file();
                    self.save();
                    self.toast(format!("Restored checkpoint: {}", lbl));
                }
            }
        }

        let scope = self.state.active_scope();
        let Some(cp) = scope.checkpoints.last() else {
            ui.label(egui::RichText::new("No checkpoints recorded yet.").color(pal.text_muted));
            return;
        };

        let mut all_paths: Vec<String> = cp
            .files
            .keys()
            .chain(scope.files.keys())
            .cloned()
            .collect();
        all_paths.sort();
        all_paths.dedup();

        egui::ScrollArea::vertical()
            .id_salt("diff_tab_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let mut any = false;
                for p in all_paths {
                    let a = cp.files.get(&p).map(|s| s.as_str()).unwrap_or("");
                    let b = scope.files.get(&p).map(|s| s.as_str()).unwrap_or("");
                    if a != b {
                        any = true;
                        egui::Frame::none()
                            .fill(pal.bg_code)
                            .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                            .rounding(egui::Rounding::same(10.0))
                            .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new(&p)
                                        .monospace()
                                        .strong()
                                        .color(pal.text_primary),
                                );
                                let diff = compute_unified_diff(a, b);
                                render_diff_lines(ui, &diff, pal);
                            });
                        ui.add_space(6.0);
                    }
                }
                if !any {
                    ui.label(
                        egui::RichText::new("Workspace matches latest checkpoint.")
                            .color(pal.text_muted),
                    );
                }
            });
    }

    fn render_ide_terminal_tab(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let pal = self.pal();
        ui.label(
            egui::RichText::new("Native OS Shell (Windows CMD / Linux sh)")
                .strong()
                .size(12.2)
                .color(pal.text_primary),
        );
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let enter = ui
                .add(
                    egui::TextEdit::singleline(&mut self.term_cmd_buf)
                        .hint_text("e.g., cargo check, python --version, git status")
                        .desired_width(ui.available_width() - 60.0),
                )
                .lost_focus()
                && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if ui.button("Run").clicked() || enter {
                let cmd = self.term_cmd_buf.trim().to_string();
                if !cmd.is_empty() {
                    self.term_cmd_buf.clear();
                    self.term_output.push_str(&format!("\n$ {}\n", cmd));
                    let cwd = self.state.active_scope().local_dir.clone();
                    let tx = self.worker_tx.clone();
                    let rctx = ctx.clone();
                    std::thread::spawn(move || {
                        let (_ok, out) = run_native_shell_command(&cwd, &cmd);
                        let _ = tx.send(WorkerEvent::ShellDone(out));
                        rctx.request_repaint();
                    });
                }
            }
        });
        ui.add_space(6.0);
        egui::Frame::none()
            .fill(if pal.dark {
                egui::Color32::from_rgb(7, 7, 9)
            } else {
                pal.bg_card
            })
            .stroke(egui::Stroke::new(1.0, pal.border_subtle))
            .rounding(egui::Rounding::same(10.0))
            .inner_margin(egui::Margin::symmetric(8.0, 8.0))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("term_out_scroll")
                    .stick_to_bottom(true)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let mut term_view = self.term_output.clone();
                        ui.add(
                            egui::TextEdit::multiline(&mut term_view)
                                .code_editor()
                                .frame(false)
                                .desired_width(f32::INFINITY)
                                .desired_rows(22),
                        );
                    });
            });
    }

    // =========================================================================
    // COMPOSER — exact glassy pill box from monoai_4.html
    // =========================================================================
    fn render_composer(&mut self, ctx: &egui::Context) {
        let pal = self.pal();
        let mut send_now = false;
        let hint = self.t(
            "Ask MonoAI Harness to plan, build, patch, or type / for commands...",
            "از MonoAI بخواه برنامه‌ریزی کنه، کد بزنه یا /plan و /fix تایپ کن...",
        );

        egui::TopBottomPanel::bottom("composer_bar")
            .frame(
                egui::Frame::none()
                    .fill(pal.bg_canvas)
                    .inner_margin(egui::Margin::symmetric(20.0, 10.0)),
            )
            .show(ctx, |ui| {
                egui::Frame::none()
                    .fill(pal.bg_strong)
                    .stroke(egui::Stroke::new(1.0, pal.border_strong))
                    .rounding(egui::Rounding::same(20.0))
                    .inner_margin(egui::Margin::symmetric(13.0, 10.0))
                    .show(ui, |ui| {
                        let resp = ui.add(
                            egui::TextEdit::multiline(&mut self.composer_text)
                                .hint_text(hint)
                                .frame(false)
                                .desired_rows(2)
                                .desired_width(f32::INFINITY),
                        );
                        if resp.has_focus()
                            && ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift)
                        {
                            send_now = true;
                        }

                        ui.add_space(7.0);
                        ui.horizontal_wrapped(|ui| {
                            // Segmented mode switch (Agent | Plan | Review | Chat)
                            egui::Frame::none()
                                .fill(egui::Color32::from_rgb(18, 18, 22))
                                .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                                .rounding(egui::Rounding::same(10.0))
                                .inner_margin(egui::Margin::same(2.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        for m in [
                                            HarnessMode::Agent,
                                            HarnessMode::Plan,
                                            HarnessMode::Review,
                                            HarnessMode::Chat,
                                        ] {
                                            let active = self.state.settings.harness_mode == m;
                                            if ui
                                                .add(
                                                    egui::Button::new(
                                                        egui::RichText::new(m.label())
                                                            .size(11.4)
                                                            .color(if active {
                                                                pal.text_primary
                                                            } else {
                                                                pal.text_muted
                                                            }),
                                                    )
                                                    .fill(if active {
                                                        pal.bg_active
                                                    } else {
                                                        egui::Color32::TRANSPARENT
                                                    })
                                                    .stroke(egui::Stroke::NONE)
                                                    .rounding(egui::Rounding::same(7.5)),
                                                )
                                                .clicked()
                                            {
                                                self.state.settings.harness_mode = m;
                                                self.save();
                                            }
                                        }
                                    });
                                });

                            // Toggle pills (Auto-Run, Thinking, Effects) matching monoai_4.html
                            for (idx, lbl) in [(0, "Auto-Run"), (1, "Thinking"), (2, "Effects")] {
                                let is_on = match idx {
                                    0 => self.state.settings.auto_run,
                                    1 => self.state.settings.thinking,
                                    _ => self.state.settings.effects,
                                };
                                if ui
                                    .add(
                                        egui::Button::new(
                                            egui::RichText::new(lbl).size(11.4).color(if is_on {
                                                pal.text_primary
                                            } else {
                                                pal.text_secondary
                                            }),
                                        )
                                        .fill(if is_on {
                                            pal.bg_active
                                        } else {
                                            pal.bg_subtle
                                        })
                                        .stroke(egui::Stroke::new(
                                            1.0,
                                            if is_on {
                                                pal.border_strong
                                            } else {
                                                pal.border_subtle
                                            },
                                        ))
                                        .rounding(egui::Rounding::same(9.0)),
                                    )
                                    .clicked()
                                {
                                    match idx {
                                        0 => self.state.settings.auto_run = !is_on,
                                        1 => self.state.settings.thinking = !is_on,
                                        _ => self.state.settings.effects = !is_on,
                                    }
                                    self.save();
                                }
                            }

                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if !self.is_running {
                                    // Monochrome #e4e4e7 Send button with dark arrow
                                    if icon_button(
                                        ui,
                                        IconKind::Send,
                                        33.0,
                                        pal.accent_fg,
                                        pal.accent,
                                        egui::Color32::TRANSPARENT,
                                        "Send (Enter)",
                                    )
                                    .clicked()
                                    {
                                        send_now = true;
                                    }
                                } else {
                                    paint_working_star(ui, 22.0, pal);
                                }

                                let mut effort_changed = false;
                                egui::ComboBox::from_id_salt("effort_combo")
                                    .width(120.0)
                                    .selected_text(format!(
                                        "{} · {}",
                                        self.state.settings.mono_tier,
                                        self.state.settings.effort.label()
                                    ))
                                    .show_ui(ui, |ui| {
                                        for eff in EffortLevel::all() {
                                            if ui
                                                .selectable_value(
                                                    &mut self.state.settings.effort,
                                                    *eff,
                                                    format!("Effort: {}", eff.label()),
                                                )
                                                .clicked()
                                            {
                                                effort_changed = true;
                                            }
                                        }
                                    });
                                if effort_changed {
                                    self.save();
                                }
                            });
                        });
                    });
            });

        if send_now && !self.is_running {
            let prompt = std::mem::take(&mut self.composer_text);
            self.start_send(prompt, ctx);
        }
    }

    fn render_simple_composer(&mut self, ctx: &egui::Context) {
        let pal = self.pal();
        let mut send_now = false;
        let hint = self.t("Message MonoAI...", "پیام خود را برای مونو بنویسید...");

        egui::TopBottomPanel::bottom("composer_bar")
            .frame(
                egui::Frame::none()
                    .fill(pal.bg_canvas)
                    .inner_margin(egui::Margin::symmetric(36.0, 12.0)),
            )
            .show(ctx, |ui| {
                egui::Frame::none()
                    .fill(pal.bg_strong)
                    .stroke(egui::Stroke::new(1.0, pal.border_strong))
                    .rounding(egui::Rounding::same(20.0))
                    .inner_margin(egui::Margin::symmetric(14.0, 10.0))
                    .show(ui, |ui| {
                        let resp = ui.add(
                            egui::TextEdit::multiline(&mut self.composer_text)
                                .hint_text(hint)
                                .frame(false)
                                .desired_rows(2)
                                .desired_width(f32::INFINITY),
                        );
                        if resp.has_focus()
                            && ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift)
                        {
                            send_now = true;
                        }
                        ui.add_space(7.0);
                        ui.horizontal(|ui| {
                            for (key, en, fa) in [
                                ("general", "General", "عمومی"),
                                ("concise", "Concise", "کوتاه"),
                                ("creative", "Creative", "خلاق"),
                                ("tutor", "Tutor", "معلم"),
                            ] {
                                let active = self.state.settings.simple_persona == key;
                                if ui
                                    .add(
                                        egui::Button::new(
                                            egui::RichText::new(self.t(en, fa))
                                                .size(11.4)
                                                .color(if active {
                                                    pal.text_primary
                                                } else {
                                                    pal.text_secondary
                                                }),
                                        )
                                        .fill(if active {
                                            pal.bg_active
                                        } else {
                                            pal.bg_subtle
                                        })
                                        .stroke(egui::Stroke::new(
                                            1.0,
                                            if active {
                                                pal.border_strong
                                            } else {
                                                pal.border_subtle
                                            },
                                        ))
                                        .rounding(egui::Rounding::same(9.0)),
                                    )
                                    .clicked()
                                {
                                    self.state.settings.simple_persona = key.to_string();
                                    self.save();
                                }
                            }
                            ui.add_space(6.0);
                            if ui
                                .add(
                                    egui::Button::new(
                                        egui::RichText::new("Thinking").size(11.4).color(
                                            if self.state.settings.thinking {
                                                pal.text_primary
                                            } else {
                                                pal.text_secondary
                                            },
                                        ),
                                    )
                                    .fill(if self.state.settings.thinking {
                                        pal.bg_active
                                    } else {
                                        pal.bg_subtle
                                    })
                                    .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                                    .rounding(egui::Rounding::same(9.0)),
                                )
                                .clicked()
                            {
                                self.state.settings.thinking = !self.state.settings.thinking;
                                self.save();
                            }

                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if !self.is_running {
                                    if icon_button(
                                        ui,
                                        IconKind::Send,
                                        33.0,
                                        pal.accent_fg,
                                        pal.accent,
                                        egui::Color32::TRANSPARENT,
                                        "Send (Enter)",
                                    )
                                    .clicked()
                                    {
                                        send_now = true;
                                    }
                                } else {
                                    paint_working_star(ui, 22.0, pal);
                                }
                            });
                        });
                    });
            });

        if send_now && !self.is_running {
            let prompt = std::mem::take(&mut self.composer_text);
            self.start_simple_send(prompt, ctx);
        }
    }

    // =========================================================================
    // CENTER HARNESS CHAT VIEW (exact monoai_4.html Welcome + Open Monochrome Feed)
    // =========================================================================
    fn render_center_chat(&mut self, ctx: &egui::Context) {
        let pal = self.pal();
        let mut quick_prompt: Option<String> = None;
        let mut restore_cp: Option<String> = None;
        let mut open_proj_chat: Option<String> = None;
        let mut del_proj_chat: Option<String> = None;
        let mut copy_msg: Option<String> = None;
        let mut save_lib_msg: Option<String> = None;
        let mut execute_plan_txt: Option<String> = None;
        let mut autofix_review_txt: Option<String> = None;
        let mut approval_choice: Option<bool> = None;

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(pal.bg_canvas)
                    .inner_margin(egui::Margin::symmetric(24.0, 14.0)),
            )
            .show(ctx, |ui| {
                let messages = self
                    .state
                    .active_chat_id
                    .as_ref()
                    .and_then(|id| self.state.chats.iter().find(|c| &c.id == id))
                    .map(|c| c.messages.clone())
                    .unwrap_or_default();

                if messages.is_empty() && !self.is_running {
                    // Perfectly centered & gently floating MonoAI Harness hero!
                    let t = ctx.input(|i| i.time) as f32;
                    let float_y = (t * 2.0).sin() * 4.0;
                    let glow = 0.45 + 0.35 * ((t * 1.6).sin() * 0.5 + 0.5);
                    ctx.request_repaint_after(std::time::Duration::from_millis(33));

                    let heading = if let Some(ref pid) = self.state.active_project_id {
                        self.state
                            .projects
                            .iter()
                            .find(|p| &p.id == pid)
                            .map(|p| persian::format_display_text(&p.name))
                            .unwrap_or_else(|| "MonoAI Harness".to_string())
                    } else {
                        "MonoAI Harness".to_string()
                    };

                    ui.vertical_centered(|ui| {
                        let top_pad = ((ui.available_height() - 250.0) * 0.45).clamp(24.0, 180.0);
                        ui.add_space((top_pad + float_y).max(12.0));
                        logo::paint_mono_logo_traced(
                            ui,
                            56.0,
                            pal.accent,
                            Some(egui::Color32::from_rgb(14, 14, 18)),
                            1.0,
                            glow,
                        );
                        ui.add_space(12.0);
                        ui.label(
                            egui::RichText::new(heading)
                                .size(34.0)
                                .strong()
                                .color(pal.text_primary),
                        );
                        ui.add_space(8.0);
                        let sub = if let Some(ref pid) = self.state.active_project_id {
                            self.state
                                .projects
                                .iter()
                                .find(|p| &p.id == pid)
                                .and_then(|p| {
                                    if p.desc.trim().is_empty() {
                                        None
                                    } else {
                                        Some(persian::format_display_text(&p.desc))
                                    }
                                })
                                .unwrap_or_else(|| {
                                    "Project instructions and MONO.md files are active for every message here.".to_string()
                                })
                        } else {
                            "Autonomous multi-file coding harness — Repo Map, surgical diffs, auto-lint, and checkpoints.".to_string()
                        };
                        ui.label(egui::RichText::new(sub).size(13.2).color(pal.text_secondary));
                        ui.add_space(18.0);

                        // 5 Suggestion Chips matching monoai_4.html
                        ui.horizontal_wrapped(|ui| {
                            let chips = [
                                ("Build multi-file app", "Create a clean, modular multi-file architecture with complete error handling and unit tests."),
                                ("/plan Architect first", "/plan Design a clean architecture for our project before writing code."),
                                ("/review Audit workspace", "/review Audit all files in the workspace for bugs, edge cases, and UX flaws."),
                                ("/init MONO.md", "/init Create a strict MONO.md coding standard for this project."),
                                ("/fix Auto-heal bugs", "/fix Check syntax issues and edge cases in workspace files and patch them."),
                            ];
                            ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
                            for (lbl, pr) in chips {
                                if ui
                                    .add(
                                        egui::Button::new(
                                            egui::RichText::new(lbl)
                                                .size(12.2)
                                                .color(pal.text_secondary),
                                        )
                                        .fill(pal.bg_card)
                                        .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                                        .rounding(egui::Rounding::same(11.0)),
                                    )
                                    .clicked()
                                {
                                    quick_prompt = Some(pr.to_string());
                                }
                            }
                        });
                    });

                    // Project chats list below welcome when inside a project
                    if let Some(ref pid) = self.state.active_project_id {
                        let p_chats: Vec<(String, String, usize)> = self
                            .state
                            .chats
                            .iter()
                            .filter(|c| c.project_id.as_deref() == Some(pid.as_str()))
                            .map(|c| (c.id.clone(), c.title.clone(), c.messages.len()))
                            .collect();
                        if !p_chats.is_empty() {
                            ui.add_space(28.0);
                            ui.label(
                                egui::RichText::new("CHATS IN THIS PROJECT")
                                    .size(10.8)
                                    .strong()
                                    .color(pal.text_muted),
                            );
                            ui.add_space(6.0);
                            for (cid, title, cnt) in p_chats {
                                egui::Frame::none()
                                    .fill(pal.bg_card)
                                    .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                                    .rounding(egui::Rounding::same(12.0))
                                    .inner_margin(egui::Margin::symmetric(13.0, 9.0))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            if ui
                                                .selectable_label(
                                                    false,
                                                    persian::format_display_text(&title),
                                                )
                                                .clicked()
                                            {
                                                open_proj_chat = Some(cid.clone());
                                            }
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    if icon_button(
                                                        ui,
                                                        IconKind::Trash,
                                                        18.0,
                                                        pal.accent_err,
                                                        egui::Color32::TRANSPARENT,
                                                        egui::Color32::TRANSPARENT,
                                                        "Delete chat",
                                                    )
                                                    .clicked()
                                                    {
                                                        del_proj_chat = Some(cid.clone());
                                                    }
                                                    ui.label(
                                                        egui::RichText::new(format!(
                                                            "{} msgs",
                                                            cnt
                                                        ))
                                                        .size(11.0)
                                                        .color(pal.text_muted),
                                                    );
                                                },
                                            );
                                        });
                                    });
                                ui.add_space(6.0);
                            }
                        }
                    }
                    return;
                }

                // Active Chat Feed — open monochrome layout matching monoai_4.html!
                egui::ScrollArea::vertical()
                    .id_salt("chat_feed_scroll")
                    .auto_shrink([false, false])
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        for (idx, msg) in messages.iter().enumerate() {
                            if msg.role == "user" {
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::TOP),
                                    |ui| {
                                        egui::Frame::none()
                                            .fill(pal.bg_user_bubble)
                                            .stroke(egui::Stroke::new(1.0, pal.border_strong))
                                            .rounding(egui::Rounding {
                                                nw: 20.0,
                                                ne: 20.0,
                                                sw: 20.0,
                                                se: 6.0,
                                            })
                                            .inner_margin(egui::Margin::symmetric(15.0, 10.0))
                                            .show(ui, |ui| {
                                                ui.set_max_width(
                                                    (ui.available_width() * 0.84).max(200.0),
                                                );
                                                let disp =
                                                    persian::format_display_text(&msg.content);
                                                ui.label(
                                                    egui::RichText::new(disp)
                                                        .size(14.0)
                                                        .color(pal.text_user_bubble),
                                                );
                                            });
                                    },
                                );
                            } else {
                                // Open monochrome assistant message (no boxy outer card!)
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new("MonoAI")
                                            .strong()
                                            .size(13.8)
                                            .color(pal.text_primary),
                                    );
                                    egui::Frame::none()
                                        .fill(pal.bg_subtle)
                                        .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                                        .rounding(egui::Rounding::same(5.0))
                                        .inner_margin(egui::Margin::symmetric(5.0, 1.5))
                                        .show(ui, |ui| {
                                            ui.label(
                                                egui::RichText::new(
                                                    msg.mode.label().to_uppercase(),
                                                )
                                                .monospace()
                                                .size(9.5)
                                                .color(pal.text_muted),
                                            );
                                        });
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if ui.small_button("Save").clicked() {
                                                save_lib_msg = Some(msg.content.clone());
                                            }
                                            if ui.small_button("Copy").clicked() {
                                                copy_msg = Some(msg.content.clone());
                                            }
                                            if let Some(ref cp_id) = msg.checkpoint_id {
                                                if ui
                                                    .small_button("↺ Restore Checkpoint")
                                                    .clicked()
                                                {
                                                    restore_cp = Some(cp_id.clone());
                                                }
                                            }
                                        },
                                    );
                                });

                                if !msg.thought.trim().is_empty() {
                                    ui.add_space(4.0);
                                    egui::Frame::none()
                                        .fill(egui::Color32::from_rgb(13, 13, 16))
                                        .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                                        .rounding(egui::Rounding::same(11.0))
                                        .inner_margin(egui::Margin::symmetric(10.0, 6.0))
                                        .show(ui, |ui| {
                                            egui::CollapsingHeader::new(
                                                egui::RichText::new(
                                                    if msg.mode == HarnessMode::Plan {
                                                        "Architecture Plan"
                                                    } else {
                                                        "Reasoning & Plan"
                                                    },
                                                )
                                                .size(11.8)
                                                .color(pal.text_secondary),
                                            )
                                            .id_salt(format!("thought_{}", idx))
                                            .default_open(msg.mode == HarnessMode::Plan)
                                            .show(ui, |ui| {
                                                let disp =
                                                    persian::format_display_text(&msg.thought);
                                                ui.label(
                                                    egui::RichText::new(disp)
                                                        .size(12.2)
                                                        .color(pal.text_secondary),
                                                );
                                            });
                                        });
                                    ui.add_space(5.0);
                                }

                                for (ti, tr) in msg.tool_runs.iter().enumerate() {
                                    render_tool_card(ui, tr, format!("tool_{}_{}", idx, ti), pal);
                                }

                                ui.add_space(4.0);
                                if msg.ts == self.typing_msg_ts && msg.ts != 0 {
                                    let total_chars = msg.content.chars().count();
                                    let step = (total_chars / 55).clamp(3, 18);
                                    if self.typing_shown_chars < total_chars {
                                        self.typing_shown_chars = (self.typing_shown_chars + step).min(total_chars);
                                        ctx.request_repaint_after(std::time::Duration::from_millis(16));
                                    } else {
                                        self.typing_msg_ts = 0;
                                    }
                                    render_message_body_typing(ui, &msg.content, self.typing_shown_chars, pal, &mut copy_msg);
                                } else {
                                    render_message_body(ui, &msg.content, pal, &mut copy_msg);
                                }

                                if msg.mode == HarnessMode::Plan && !msg.content.is_empty() {
                                    ui.add_space(5.0);
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                egui::RichText::new("Approve & Execute Plan")
                                                    .strong()
                                                    .color(pal.accent_fg),
                                            )
                                            .fill(pal.accent)
                                            .rounding(egui::Rounding::same(9.0)),
                                        )
                                        .clicked()
                                    {
                                        execute_plan_txt =
                                            Some(format!("{}\n{}", msg.thought, msg.content));
                                    }
                                } else if msg.mode == HarnessMode::Review && !msg.content.is_empty()
                                {
                                    ui.add_space(5.0);
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                egui::RichText::new("Auto-Fix Findings")
                                                    .strong()
                                                    .color(pal.accent_fg),
                                            )
                                            .fill(pal.accent)
                                            .rounding(egui::Rounding::same(9.0)),
                                        )
                                        .clicked()
                                    {
                                        autofix_review_txt = Some(msg.content.clone());
                                    }
                                }
                            }
                            ui.add_space(16.0);
                        }

                        if self.is_running {
                            paint_thinking_wave(ui, &self.running_label, pal);
                            for (ti, tr) in self.live_tools.iter().enumerate() {
                                render_tool_card(ui, tr, format!("live_tool_{}", ti), pal);
                            }
                            if let Some(ref pend) = self.pending_approval {
                                ui.add_space(6.0);
                                egui::Frame::none()
                                    .fill(pal.bg_card)
                                    .stroke(egui::Stroke::new(1.0, pal.accent_warn))
                                    .rounding(egui::Rounding::same(12.0))
                                    .inner_margin(egui::Margin::symmetric(12.0, 10.0))
                                    .show(ui, |ui| {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "Allow {} on {}?",
                                                pend.tool_name, pend.target
                                            ))
                                            .strong()
                                            .color(pal.accent_warn),
                                        );
                                        ui.label(
                                            egui::RichText::new(&pend.preview)
                                                .monospace()
                                                .size(11.4)
                                                .color(pal.text_secondary),
                                        );
                                        ui.horizontal(|ui| {
                                            if ui.small_button("Approve").clicked() {
                                                approval_choice = Some(true);
                                            }
                                            if ui.small_button("Deny").clicked() {
                                                approval_choice = Some(false);
                                            }
                                        });
                                    });
                            }
                        }
                    });
            });

        // Consume every Option EXACTLY ONCE outside `.show(...)` (zero E0382!)
        if let Some(choice) = approval_choice {
            if let Some(pend) = self.pending_approval.take() {
                let _ = pend.responder.send(choice);
            }
        }
        if let Some(p) = quick_prompt {
            self.start_send(p, ctx);
        }
        if let Some(cp_id) = restore_cp {
            if let Ok(lbl) = self.state.restore_checkpoint(&cp_id) {
                self.ensure_active_file();
                self.save();
                self.toast(format!("Restored checkpoint: {}", lbl));
            }
        }
        if let Some(cid) = open_proj_chat {
            self.state.active_chat_id = Some(cid);
            self.save();
        }
        if let Some(cid) = del_proj_chat {
            self.state.delete_chat(&cid);
            self.save();
        }
        if let Some(txt) = copy_msg {
            ctx.copy_text(txt);
            self.toast("Copied");
        }
        if let Some(txt) = save_lib_msg {
            self.state.save_to_library(String::new(), txt);
            self.save();
            self.toast("Saved to Library");
        }
        if let Some(plan) = execute_plan_txt {
            self.state.settings.harness_mode = HarnessMode::Agent;
            self.start_send(
                format!("Execute the approved plan step-by-step:\n\n{}", plan),
                ctx,
            );
        }
        if let Some(rev) = autofix_review_txt {
            self.state.settings.harness_mode = HarnessMode::Agent;
            self.start_send(
                format!("Fix all findings from this code review:\n\n{}", rev),
                ctx,
            );
        }
    }

    fn render_simple_center(&mut self, ctx: &egui::Context) {
        let pal = self.pal();
        let mut quick_prompt: Option<String> = None;
        let mut copy_msg: Option<String> = None;
        let mut save_lib_msg: Option<String> = None;

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(pal.bg_canvas)
                    .inner_margin(egui::Margin::symmetric(36.0, 16.0)),
            )
            .show(ctx, |ui| {
                let messages = self
                    .state
                    .active_simple_chat_id
                    .as_ref()
                    .and_then(|id| self.state.simple_chats.iter().find(|c| &c.id == id))
                    .map(|c| c.messages.clone())
                    .unwrap_or_default();

                if messages.is_empty() && !self.is_running {
                    let t = ctx.input(|i| i.time) as f32;
                    let float_y = (t * 2.0).sin() * 4.0;
                    let glow = 0.40 + 0.35 * ((t * 1.6).sin() * 0.5 + 0.5);
                    ctx.request_repaint_after(std::time::Duration::from_millis(33));

                    ui.vertical_centered(|ui| {
                        let top_pad = ((ui.available_height() - 240.0) * 0.45).clamp(24.0, 175.0);
                        ui.add_space((top_pad + float_y).max(12.0));
                        logo::paint_mono_logo_traced(
                            ui,
                            54.0,
                            pal.accent,
                            Some(egui::Color32::from_rgb(14, 14, 18)),
                            1.0,
                            glow,
                        );
                        ui.add_space(12.0);
                        ui.label(
                            egui::RichText::new(self.t("You’re here!", "اینجا هستی!"))
                                .size(32.0)
                                .strong()
                                .color(pal.text_primary),
                        );
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new(self.t(
                                "Clean, fast everyday chatbot — zero coding clutter.",
                                "چت‌بات ساده، سریع و خلوت برای گفتگوهای روزمره.",
                            ))
                            .size(13.2)
                            .color(pal.text_secondary),
                        );
                        ui.add_space(18.0);
                        ui.horizontal_wrapped(|ui| {
                            let est_w = 430.0;
                            let off = ((ui.available_width() - est_w) * 0.5).max(0.0);
                            ui.add_space(off);
                            for (lbl, pr) in [
                                ("Write", "Write a refined, concise executive brief about minimalist AI workspaces."),
                                ("Learn", "Explain metric spaces and accumulation points clearly with an intuitive example."),
                                ("Summarize", "I will share text next — summarize the 5 key takeaways clearly."),
                                ("Brainstorm", "Give me 5 fresh, practical ideas I can build this weekend."),
                            ] {
                                if ui
                                    .add(
                                        egui::Button::new(
                                            egui::RichText::new(lbl)
                                                .size(12.2)
                                                .color(pal.text_secondary),
                                        )
                                        .fill(pal.bg_card)
                                        .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                                        .rounding(egui::Rounding::same(11.0)),
                                    )
                                    .clicked()
                                {
                                    quick_prompt = Some(pr.to_string());
                                }
                            }
                        });
                    });
                    return;
                }

                egui::ScrollArea::vertical()
                    .id_salt("simple_chat_feed_scroll")
                    .auto_shrink([false, false])
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        for (idx, msg) in messages.iter().enumerate() {
                            if msg.role == "user" {
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::TOP),
                                    |ui| {
                                        egui::Frame::none()
                                            .fill(pal.bg_user_bubble)
                                            .stroke(egui::Stroke::new(1.0, pal.border_strong))
                                            .rounding(egui::Rounding {
                                                nw: 20.0,
                                                ne: 20.0,
                                                sw: 20.0,
                                                se: 6.0,
                                            })
                                            .inner_margin(egui::Margin::symmetric(15.0, 10.0))
                                            .show(ui, |ui| {
                                                ui.set_max_width(
                                                    (ui.available_width() * 0.80).max(200.0),
                                                );
                                                let disp =
                                                    persian::format_display_text(&msg.content);
                                                ui.label(
                                                    egui::RichText::new(disp)
                                                        .size(14.2)
                                                        .color(pal.text_user_bubble),
                                                );
                                            });
                                    },
                                );
                            } else {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new("MonoAI")
                                            .strong()
                                            .size(13.8)
                                            .color(pal.text_primary),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if ui.small_button("Save").clicked() {
                                                save_lib_msg = Some(msg.content.clone());
                                            }
                                            if ui.small_button("Copy").clicked() {
                                                copy_msg = Some(msg.content.clone());
                                            }
                                        },
                                    );
                                });
                                if !msg.thought.trim().is_empty() {
                                    egui::CollapsingHeader::new("Thought process")
                                        .id_salt(format!("simple_thought_{}", idx))
                                        .show(ui, |ui| {
                                            let disp = persian::format_display_text(&msg.thought);
                                            ui.label(
                                                egui::RichText::new(disp)
                                                    .size(12.2)
                                                    .color(pal.text_secondary),
                                            );
                                        });
                                }
                                ui.add_space(4.0);
                                if msg.ts == self.typing_msg_ts && msg.ts != 0 {
                                    let total_chars = msg.content.chars().count();
                                    let step = (total_chars / 55).clamp(3, 18);
                                    if self.typing_shown_chars < total_chars {
                                        self.typing_shown_chars = (self.typing_shown_chars + step).min(total_chars);
                                        ctx.request_repaint_after(std::time::Duration::from_millis(16));
                                    } else {
                                        self.typing_msg_ts = 0;
                                    }
                                    render_message_body_typing(ui, &msg.content, self.typing_shown_chars, pal, &mut copy_msg);
                                } else {
                                    render_message_body(ui, &msg.content, pal, &mut copy_msg);
                                }
                            }
                            ui.add_space(16.0);
                        }

                        if self.is_running {
                            paint_thinking_wave(ui, &self.running_label, pal);
                        }
                    });
            });

        if let Some(p) = quick_prompt {
            self.start_simple_send(p, ctx);
        }
        if let Some(txt) = copy_msg {
            ctx.copy_text(txt);
            self.toast("Copied");
        }
        if let Some(txt) = save_lib_msg {
            self.state.save_to_library(String::new(), txt);
            self.save();
            self.toast("Saved to Library");
        }
    }

    // =========================================================================
    // FULL-PAGE VIEWS: PROJECTS GRID, LIBRARY, PLUGINS (from monoai_4.html)
    // =========================================================================
    fn render_projects_grid_view(&mut self, ctx: &egui::Context) {
        let pal = self.pal();
        let mut new_proj = false;
        let mut enter_proj: Option<String> = None;
        let mut edit_proj: Option<String> = None;
        let mut del_proj: Option<String> = None;

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(pal.bg_canvas).inner_margin(egui::Margin::symmetric(28.0, 22.0)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Projects").size(26.0).strong().color(pal.text_primary));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::new(egui::RichText::new("+ New Project").strong().color(pal.accent_fg))
                                    .fill(pal.accent)
                                    .rounding(egui::Rounding::same(10.0)),
                            )
                            .clicked()
                        {
                            new_proj = true;
                        }
                    });
                });
                ui.add_space(16.0);
                egui::ScrollArea::vertical().id_salt("proj_grid_scroll").show(ui, |ui| {
                    if self.state.projects.is_empty() {
                        ui.label(egui::RichText::new("No projects yet. Create one to isolate workspace files and MONO.md rules.").color(pal.text_muted));
                        return;
                    }
                    let proj_snap: Vec<(String, String, String, bool, usize, usize)> = self
                        .state
                        .projects
                        .iter()
                        .map(|p| {
                            let cc = self.state.chats.iter().filter(|c| c.project_id.as_deref() == Some(p.id.as_str())).count();
                            (p.id.clone(), p.name.clone(), p.desc.clone(), p.starred, p.files.len(), cc)
                        })
                        .collect();
                    egui::Grid::new("projects_page_grid")
                        .num_columns(3)
                        .spacing([12.0, 12.0])
                        .show(ui, |ui| {
                            for (idx, (pid, pname, pdesc, starred, fc, cc)) in proj_snap.iter().enumerate() {
                                egui::Frame::none()
                                    .fill(pal.bg_card)
                                    .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                                    .rounding(egui::Rounding::same(15.0))
                                    .inner_margin(egui::Margin::symmetric(15.0, 13.0))
                                    .show(ui, |ui| {
                                        ui.set_min_width(220.0);
                                        ui.horizontal(|ui| {
                                            let prefix = if *starred { "★ " } else { "" };
                                            if ui.selectable_label(false, egui::RichText::new(format!("{}{}", prefix, persian::format_display_text(pname))).strong().size(14.0).color(pal.text_primary)).clicked() {
                                                enter_proj = Some(pid.clone());
                                            }
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                if icon_button(ui, IconKind::Trash, 20.0, pal.accent_err, egui::Color32::TRANSPARENT, egui::Color32::TRANSPARENT, "Delete").clicked() {
                                                    del_proj = Some(pid.clone());
                                                }
                                                if icon_button(ui, IconKind::Edit, 20.0, pal.text_muted, egui::Color32::TRANSPARENT, egui::Color32::TRANSPARENT, "Edit").clicked() {
                                                    edit_proj = Some(pid.clone());
                                                }
                                            });
                                        });
                                        ui.add_space(4.0);
                                        ui.label(egui::RichText::new(if pdesc.is_empty() { "No description".to_string() } else { persian::format_display_text(pdesc) }).size(12.2).color(pal.text_secondary));
                                        ui.add_space(8.0);
                                        ui.label(egui::RichText::new(format!("{} files · {} chats", fc, cc)).size(11.0).color(pal.text_muted));
                                    });
                                if idx % 3 == 2 {
                                    ui.end_row();
                                }
                            }
                        });
                });
            });

        if new_proj {
            self.open_project_editor(None);
        }
        if let Some(pid) = enter_proj {
            self.state.active_project_id = Some(pid);
            self.state.active_chat_id = None;
            self.view = ActiveView::HarnessChat;
            self.ensure_active_file();
            self.save();
        }
        if let Some(pid) = edit_proj {
            self.open_project_editor(Some(pid));
        }
        if let Some(pid) = del_proj {
            self.state.delete_project(&pid);
            self.ensure_active_file();
            self.save();
            self.toast("Project deleted");
        }
    }

    fn render_library_view(&mut self, ctx: &egui::Context) {
        let pal = self.pal();
        let mut del_id: Option<String> = None;
        let mut copy_txt: Option<String> = None;

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(pal.bg_canvas).inner_margin(egui::Margin::symmetric(28.0, 22.0)))
            .show(ctx, |ui| {
                ui.label(egui::RichText::new("Library").size(26.0).strong().color(pal.text_primary));
                ui.add_space(14.0);
                egui::ScrollArea::vertical().id_salt("lib_scroll").show(ui, |ui| {
                    if self.state.library.is_empty() {
                        ui.label(egui::RichText::new("No saved outputs yet. Click Save on any MonoAI response.").color(pal.text_muted));
                        return;
                    }
                    let items: Vec<(String, String, String)> = self
                        .state
                        .library
                        .iter()
                        .map(|x| (x.id.clone(), x.title.clone(), x.content.clone()))
                        .collect();
                    for (id, title, content) in items {
                        egui::Frame::none()
                            .fill(pal.bg_card)
                            .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                            .rounding(egui::Rounding::same(14.0))
                            .inner_margin(egui::Margin::symmetric(15.0, 12.0))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(persian::format_display_text(&title)).strong().size(13.8).color(pal.text_primary));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if icon_button(ui, IconKind::Trash, 20.0, pal.accent_err, egui::Color32::TRANSPARENT, egui::Color32::TRANSPARENT, "Delete").clicked() {
                                            del_id = Some(id.clone());
                                        }
                                        if ui.small_button("Copy").clicked() {
                                            copy_txt = Some(content.clone());
                                        }
                                    });
                                });
                                ui.add_space(4.0);
                                let preview: String = content.chars().take(280).collect();
                                ui.label(egui::RichText::new(persian::format_display_text(&preview)).size(12.3).color(pal.text_secondary));
                            });
                        ui.add_space(8.0);
                    }
                });
            });

        if let Some(id) = del_id {
            self.state.delete_library_item(&id);
            self.save();
        }
        if let Some(txt) = copy_txt {
            ctx.copy_text(txt);
            self.toast("Copied");
        }
    }

    fn render_plugins_view(&mut self, ctx: &egui::Context) {
        let pal = self.pal();
        let mut changed = false;

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(pal.bg_canvas).inner_margin(egui::Margin::symmetric(28.0, 22.0)))
            .show(ctx, |ui| {
                ui.label(egui::RichText::new("Harness Plugins").size(26.0).strong().color(pal.text_primary));
                ui.add_space(16.0);

                let rows = [
                    ("Clean Architecture Enforcer", "Forces modular file separation, small pure functions, explicit edge-case handling, and zero TODO placeholders.", "plug_arch"),
                    ("Security & Bug Guard", "Actively checks for XSS, injection, race conditions, broken state updates, and edge-case bugs.", "plug_sec"),
                    ("Persian / English Bilingual", "Responds naturally in fluent Persian or English matching your language while keeping code crisp English.", "plug_bi"),
                    ("Math & Algorithm Rigor", "Derives mathematical invariants, complexity bounds, and clear derivations before coding.", "plug_math"),
                ];
                for (idx, (title, desc, id_s)) in rows.iter().enumerate() {
                    egui::Frame::none()
                        .fill(pal.bg_card)
                        .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                        .rounding(egui::Rounding::same(15.0))
                        .inner_margin(egui::Margin::symmetric(16.0, 14.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(*title).strong().size(14.2).color(pal.text_primary));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    let target = match idx {
                                        0 => &mut self.state.settings.strict_arch_plugin,
                                        1 => &mut self.state.settings.security_plugin,
                                        2 => &mut self.state.settings.bilingual_plugin,
                                        _ => &mut self.state.settings.math_plugin,
                                    };
                                    if mono_toggle_switch(ui, id_s, target, pal) {
                                        changed = true;
                                    }
                                });
                            });
                            ui.add_space(4.0);
                            ui.label(egui::RichText::new(*desc).size(12.5).color(pal.text_secondary));
                        });
                    ui.add_space(10.0);
                }
            });

        if changed {
            self.save();
        }
    }

    // =========================================================================
    // MODALS: SETTINGS, SEARCH (Ctrl+K), PROJECT, RENAME, NEW FILE
    // =========================================================================

    fn render_launch_splash(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        let start = *self.launch_time.get_or_insert(now);
        let elapsed = (now - start) as f32;
        if elapsed >= 1.45 {
            return;
        }
        ctx.request_repaint();

        let screen = ctx.screen_rect();
        let fade_out = if elapsed > 1.05 {
            (1.0 - (elapsed - 1.05) / 0.40).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let trace = (elapsed / 0.78).clamp(0.0, 1.0);
        // Smooth ease-out cubic
        let eased_trace = 1.0 - (1.0 - trace).powi(3);
        let title_alpha = ((elapsed - 0.35) / 0.35).clamp(0.0, 1.0) * fade_out;

        egui::Area::new(egui::Id::new("mono_launch_splash"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                ui.set_min_size(screen.size());
                let bg = egui::Color32::from_rgba_unmultiplied(5, 5, 6, (fade_out * 255.0) as u8);
                ui.painter().rect_filled(screen, 0.0, bg);

                ui.vertical_centered(|ui| {
                    let top_pad = (screen.height() * 0.5 - 88.0).max(40.0);
                    ui.add_space(top_pad);
                    let stroke_col = egui::Color32::from_rgba_unmultiplied(
                        236,
                        236,
                        239,
                        (fade_out * 255.0) as u8,
                    );
                    let badge_bg = egui::Color32::from_rgba_unmultiplied(
                        16,
                        16,
                        20,
                        (fade_out * 255.0) as u8,
                    );
                    logo::paint_mono_logo_traced(
                        ui,
                        92.0,
                        stroke_col,
                        Some(badge_bg),
                        eased_trace,
                        eased_trace * fade_out * 0.85,
                    );
                    ui.add_space(16.0);
                    ui.label(
                        egui::RichText::new("MonoAI")
                            .size(30.0)
                            .strong()
                            .color(egui::Color32::from_rgba_unmultiplied(
                                236,
                                236,
                                239,
                                (title_alpha * 255.0) as u8,
                            )),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new("HARNESS")
                            .monospace()
                            .size(11.5)
                            .color(egui::Color32::from_rgba_unmultiplied(
                                161,
                                161,
                                170,
                                (title_alpha * 255.0) as u8,
                            )),
                    );
                });
            });
    }

    fn render_modals(&mut self, ctx: &egui::Context) {
        let pal = self.pal();

        // 1. Settings Modal
        if self.show_settings {
            let mut close_win = false;
            let mut save_win = false;
            let mut fetch_click = false;

            egui::Window::new("Mono Core · Universal API Engine")
                .collapsible(false)
                .resizable(true)
                .default_width(530.0)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("settings_modal_scroll")
                        .max_height(540.0)
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new("Provider (Native Rust TLS — Zero CORS)").strong().size(12.5).color(pal.text_primary));
                            egui::ComboBox::from_id_salt("settings_provider_combo")
                                .width(ui.available_width())
                                .selected_text(self.settings_draft_provider.display_name())
                                .show_ui(ui, |ui| {
                                    for p in ProviderKind::all() {
                                        if ui.selectable_value(&mut self.settings_draft_provider, *p, p.display_name()).clicked() {
                                            self.settings_draft_url = p.default_base_url().to_string();
                                        }
                                    }
                                });

                            ui.add_space(6.0);
                            ui.label("API Key (auto-detects nvapi-, AIza, sk-or-, gsk_, sk-ant-, xai-):");
                            if ui.add(egui::TextEdit::singleline(&mut self.settings_draft_key).password(true).desired_width(f32::INFINITY)).changed() {
                                if let Some(det) = detect_provider_from_key(&self.settings_draft_key) {
                                    if det != self.settings_draft_provider {
                                        self.settings_draft_provider = det;
                                        self.settings_draft_url = det.default_base_url().to_string();
                                    }
                                }
                            }

                            if self.settings_draft_provider != ProviderKind::Google {
                                ui.add_space(6.0);
                                ui.label("Base URL:");
                                ui.add(egui::TextEdit::singleline(&mut self.settings_draft_url).desired_width(f32::INFINITY));
                            }

                            ui.add_space(6.0);
                            ui.label("Active Backend Model ID (optional override):");
                            ui.add(egui::TextEdit::singleline(&mut self.settings_draft_model).hint_text(self.settings_draft_provider.default_model()).desired_width(f32::INFINITY));

                            ui.add_space(8.0);
                            if ui
                                .add_enabled(
                                    !self.fetching_models,
                                    egui::Button::new("Fetch Available Models & Test Connection")
                                        .fill(pal.bg_active)
                                        .stroke(egui::Stroke::new(1.0, pal.border_strong))
                                        .rounding(egui::Rounding::same(10.0)),
                                )
                                .clicked()
                            {
                                fetch_click = true;
                            }

                            if !self.models_status.is_empty() {
                                let col = if self.models_status.starts_with("Connected") {
                                    pal.accent_ok
                                } else if self.models_status.starts_with("Connection failed") {
                                    pal.accent_err
                                } else {
                                    pal.text_secondary
                                };
                                ui.label(egui::RichText::new(&self.models_status).size(12.0).color(col));
                            }

                            if !self.fetched_models.is_empty() {
                                egui::ScrollArea::vertical()
                                    .id_salt("fetched_models_scroll")
                                    .max_height(110.0)
                                    .show(ui, |ui| {
                                        ui.horizontal_wrapped(|ui| {
                                            for m in self.fetched_models.iter().take(28) {
                                                let sel = self.settings_draft_model == *m;
                                                if ui.selectable_label(sel, egui::RichText::new(m).monospace().size(11.0)).clicked() {
                                                    self.settings_draft_model = m.clone();
                                                }
                                            }
                                        });
                                    });
                            }

                            ui.add_space(10.0);
                            ui.separator();
                            ui.add_space(8.0);

                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new("Temperature").strong().color(pal.text_primary));
                                ui.add(egui::Slider::new(&mut self.settings_draft_temp, 0.0..=1.2).step_by(0.1));
                            });
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new("Max Agent Steps").strong().color(pal.text_primary));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    mono_stepper(ui, &mut self.settings_draft_steps, 1, 15, " steps", pal);
                                });
                            });
                        });

                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() {
                            close_win = true;
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(
                                    egui::Button::new(egui::RichText::new("Save").strong().color(pal.accent_fg))
                                        .fill(pal.accent)
                                        .rounding(egui::Rounding::same(10.0)),
                                )
                                .clicked()
                            {
                                save_win = true;
                            }
                        });
                    });
                });

            if fetch_click {
                self.trigger_fetch_models(ctx);
            }
            if save_win {
                self.state.settings.provider = self.settings_draft_provider;
                self.state.settings.api_key = self.settings_draft_key.trim().to_string();
                self.state.settings.base_url = if self.settings_draft_url.trim().is_empty() {
                    self.settings_draft_provider.default_base_url().to_string()
                } else {
                    self.settings_draft_url.trim().to_string()
                };
                self.state.settings.custom_model = self.settings_draft_model.trim().to_string();
                self.state.settings.temperature = self.settings_draft_temp;
                self.state.settings.max_steps = self.settings_draft_steps;
                self.state.settings.active_google_model.clear();
                self.save();
                self.show_settings = false;
                self.toast("Settings saved");
            }
            if close_win {
                self.show_settings = false;
            }
        }

        // 2. Search Modal (Ctrl+K)
        if self.show_search {
            let mut close_s = false;
            let mut pick_proj: Option<String> = None;
            let mut pick_chat: Option<(String, bool)> = None;
            let mut pick_file: Option<String> = None;

            egui::Window::new("Search Chats, Projects & Files")
                .collapsible(false)
                .resizable(false)
                .default_width(500.0)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.search_query).hint_text("Type to search...").desired_width(f32::INFINITY));
                    ui.add_space(6.0);
                    let q = self.search_query.trim().to_lowercase();
                    egui::ScrollArea::vertical().id_salt("search_results_scroll").max_height(300.0).show(ui, |ui| {
                        let mut any = false;
                        for p in &self.state.projects {
                            if q.is_empty() || p.name.to_lowercase().contains(&q) || p.desc.to_lowercase().contains(&q) {
                                any = true;
                                if ui.selectable_label(false, format!("[Project]  {}", persian::format_display_text(&p.name))).clicked() {
                                    pick_proj = Some(p.id.clone());
                                }
                            }
                        }
                        for c in &self.state.chats {
                            if q.is_empty() || c.title.to_lowercase().contains(&q) {
                                any = true;
                                let tag = if c.project_id.is_some() { "[Proj Chat]" } else { "[Chat]" };
                                if ui.selectable_label(false, format!("{}  {}", tag, persian::format_display_text(&c.title))).clicked() {
                                    pick_chat = Some((c.id.clone(), false));
                                }
                            }
                        }
                        for c in &self.state.simple_chats {
                            if q.is_empty() || c.title.to_lowercase().contains(&q) {
                                any = true;
                                if ui.selectable_label(false, format!("[Simple Chat]  {}", persian::format_display_text(&c.title))).clicked() {
                                    pick_chat = Some((c.id.clone(), true));
                                }
                            }
                        }
                        for f in self.state.active_scope().files.keys() {
                            if q.is_empty() || f.to_lowercase().contains(&q) {
                                any = true;
                                if ui.selectable_label(false, format!("[File]  {}", f)).clicked() {
                                    pick_file = Some(f.clone());
                                }
                            }
                        }
                        if !any {
                            ui.label(egui::RichText::new("No matching results.").color(pal.text_muted));
                        }
                    });
                    ui.separator();
                    if ui.button("Close").clicked() {
                        close_s = true;
                    }
                });

            if let Some(pid) = pick_proj {
                self.state.active_project_id = Some(pid);
                self.state.active_chat_id = None;
                self.view = ActiveView::HarnessChat;
                self.ensure_active_file();
                self.show_search = false;
                self.save();
            }
            if let Some((cid, is_simple)) = pick_chat {
                if is_simple {
                    self.state.active_simple_chat_id = Some(cid);
                    self.view = ActiveView::SimpleChat;
                } else if let Some(c) = self.state.chats.iter().find(|x| x.id == cid) {
                    self.state.active_project_id = c.project_id.clone();
                    self.state.active_chat_id = Some(cid);
                    self.view = ActiveView::HarnessChat;
                    self.ensure_active_file();
                }
                self.show_search = false;
                self.save();
            }
            if let Some(fp) = pick_file {
                self.active_file = fp;
                self.view = ActiveView::HarnessChat;
                self.ide_tab = IdeTab::Files;
                self.show_workspace = true;
                self.show_search = false;
            }
            if close_s {
                self.show_search = false;
            }
        }

        // 3. Project Create / Edit Modal
        if self.show_project_modal {
            let mut close = false;
            let mut save = false;
            let title = if self.editing_project_id.is_some() {
                "Edit Project"
            } else {
                "New Project"
            };
            egui::Window::new(title)
                .collapsible(false)
                .resizable(false)
                .default_width(420.0)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label("Project Name:");
                    ui.add(egui::TextEdit::singleline(&mut self.proj_name_buf).desired_width(f32::INFINITY));
                    ui.label("Description:");
                    ui.add(egui::TextEdit::singleline(&mut self.proj_desc_buf).desired_width(f32::INFINITY));
                    ui.label("MONO.md Rules:");
                    ui.add(egui::TextEdit::multiline(&mut self.proj_instr_buf).desired_rows(4).desired_width(f32::INFINITY));
                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() {
                            close = true;
                        }
                        if ui.button("Save").clicked() {
                            save = true;
                        }
                    });
                });
            if save {
                if let Some(id) = self.editing_project_id.clone() {
                    self.state.update_project(&id, self.proj_name_buf.clone(), self.proj_desc_buf.clone(), self.proj_instr_buf.clone());
                } else {
                    self.state.create_project(self.proj_name_buf.clone(), self.proj_desc_buf.clone(), self.proj_instr_buf.clone());
                }
                self.view = ActiveView::HarnessChat;
                self.ensure_active_file();
                self.save();
                self.show_project_modal = false;
                self.toast("Project saved");
            }
            if close {
                self.show_project_modal = false;
            }
        }

        // 4. Rename Chat Modal
        if let Some(cid) = self.rename_chat_id.clone() {
            let mut close = false;
            let mut save = false;
            egui::Window::new("Rename Chat")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.rename_chat_buf).desired_width(300.0));
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() {
                            close = true;
                        }
                        if ui.button("Rename").clicked() {
                            save = true;
                        }
                    });
                });
            if save {
                if self.rename_is_simple {
                    self.state.rename_simple_chat(&cid, self.rename_chat_buf.clone());
                } else {
                    self.state.rename_chat(&cid, self.rename_chat_buf.clone());
                }
                self.save();
                self.rename_chat_id = None;
            }
            if close {
                self.rename_chat_id = None;
            }
        }

        // 5. New Workspace File Modal
        if self.new_file_modal {
            let mut close = false;
            let mut create = false;
            egui::Window::new("New Workspace File")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.new_file_buf).desired_width(300.0));
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() {
                            close = true;
                        }
                        if ui.button("Create").clicked() {
                            create = true;
                        }
                    });
                });
            if create {
                let p = self.new_file_buf.trim().trim_start_matches('/').to_string();
                if !p.is_empty() {
                    let ld = self.state.active_scope().local_dir.clone();
                    self.state.active_scope_mut().files.entry(p.clone()).or_default();
                    sync_file_to_local_dir(&ld, &p, "");
                    self.active_file = p;
                    self.save();
                }
                self.new_file_modal = false;
            }
            if close {
                self.new_file_modal = false;
            }
        }
    }
}

fn sidebar_nav_row(
    ui: &mut egui::Ui,
    icon: IconKind,
    label: &str,
    active: bool,
    badge: Option<&str>,
    pal: Palette,
) -> bool {
    let desired = egui::vec2(ui.available_width(), 29.0);
    let (rect, resp) = ui.allocate_exact_size(desired, egui::Sense::click());
    if active {
        ui.painter().rect_filled(rect, egui::Rounding::same(9.0), pal.bg_active);
    } else if resp.hovered() {
        ui.painter().rect_filled(
            rect,
            egui::Rounding::same(9.0),
            egui::Color32::from_rgba_unmultiplied(255, 255, 255, 14),
        );
    }
    let fg = if active || resp.hovered() {
        pal.text_primary
    } else {
        pal.text_secondary
    };
    let icon_rect = egui::Rect::from_center_size(
        egui::pos2(rect.min.x + 16.0, rect.center().y),
        egui::vec2(14.5, 14.5),
    );
    ui_widgets::paint_icon_at(ui.painter(), icon_rect, icon, fg);
    ui.painter().text(
        egui::pos2(rect.min.x + 31.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(12.8),
        fg,
    );
    if let Some(b) = badge {
        let b_rect = egui::Rect::from_min_max(
            egui::pos2(rect.max.x - 46.0, rect.center().y - 8.5),
            egui::pos2(rect.max.x - 6.0, rect.center().y + 8.5),
        );
        ui.painter().rect_filled(b_rect, egui::Rounding::same(5.0), pal.bg_subtle);
        ui.painter().rect_stroke(b_rect, egui::Rounding::same(5.0), egui::Stroke::new(1.0, pal.border_subtle));
        ui.painter().text(
            b_rect.center(),
            egui::Align2::CENTER_CENTER,
            b,
            egui::FontId::proportional(9.5),
            pal.text_muted,
        );
    }
    resp.clicked()
}

fn render_tool_card(ui: &mut egui::Ui, tr: &ToolRunRecord, id_salt: String, pal: Palette) {
    let border = match tr.status.as_str() {
        "ok" => egui::Color32::from_rgb(36, 78, 52),
        "err" | "denied" => egui::Color32::from_rgb(108, 42, 42),
        _ => pal.border_subtle,
    };
    egui::Frame::none()
        .fill(egui::Color32::from_rgb(14, 14, 18))
        .stroke(egui::Stroke::new(1.0, border))
        .rounding(egui::Rounding::same(11.0))
        .inner_margin(egui::Margin::symmetric(10.0, 6.5))
        .show(ui, |ui| {
            let header = format!(
                "[{}]  {}  —  {}",
                tr.name.to_uppercase(),
                tr.target,
                tr.status_label
            );
            egui::CollapsingHeader::new(
                egui::RichText::new(header)
                    .monospace()
                    .size(11.4)
                    .color(if tr.status == "ok" {
                        pal.accent_ok
                    } else if tr.status == "err" || tr.status == "denied" {
                        pal.accent_err
                    } else {
                        pal.text_primary
                    }),
            )
            .id_salt(id_salt)
            .default_open(tr.status == "err")
            .show(ui, |ui| {
                if !tr.diff.is_empty() {
                    render_diff_lines(ui, &tr.diff, pal);
                } else if !tr.output.is_empty() {
                    ui.label(
                        egui::RichText::new(&tr.output)
                            .monospace()
                            .size(11.2)
                            .color(pal.text_secondary),
                    );
                }
            });
        });
    ui.add_space(5.0);
}

fn render_diff_lines(ui: &mut egui::Ui, diff: &str, pal: Palette) {
    for line in diff.lines() {
        let color = if line.starts_with("+ ") {
            pal.accent_ok
        } else if line.starts_with("- ") {
            pal.accent_err
        } else {
            pal.text_muted
        };
        ui.label(egui::RichText::new(line).monospace().size(11.2).color(color));
    }
}

impl eframe::App for MonoDesktopApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_worker();
        self.handle_shortcuts(ctx);
        if self.applied_dark != Some(self.state.settings.dark_mode) {
            apply_theme(ctx, self.state.settings.dark_mode);
            self.applied_dark = Some(self.state.settings.dark_mode);
        }
        paint_ambient_particles(ctx, self.state.settings.effects, self.state.settings.dark_mode);

        self.render_top_bar(ctx);
        if self.show_sidebar {
            self.render_sidebar(ctx);
        }
        match self.view {
            ActiveView::HarnessChat => {
                self.render_project_top_bar(ctx);
                self.render_workspace_panel(ctx);
                self.render_composer(ctx);
                self.render_center_chat(ctx);
            }
            ActiveView::SimpleChat => {
                self.render_simple_composer(ctx);
                self.render_simple_center(ctx);
            }
            ActiveView::ProjectsGrid => self.render_projects_grid_view(ctx),
            ActiveView::Library => self.render_library_view(ctx),
            ActiveView::Plugins => self.render_plugins_view(ctx),
        }
        self.render_modals(ctx);
        self.render_launch_splash(ctx);
    }
}

fn main() -> eframe::Result<()> {
    let icon = logo::build_window_icon();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1380.0, 860.0])
            .with_min_inner_size([860.0, 560.0])
            .with_icon(std::sync::Arc::new(icon))
            .with_title("MonoAI Harness"),
        ..Default::default()
    };
    eframe::run_native(
        "MonoAI Harness",
        options,
        Box::new(|cc| Ok(Box::new(MonoDesktopApp::new(cc)))),
    )
}
