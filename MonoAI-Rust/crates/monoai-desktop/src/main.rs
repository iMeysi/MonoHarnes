#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod persian;

use eframe::egui;
use monoai_core::harness::{
    compute_unified_diff, lint_file, load_local_folder_into_scope, run_harness_turn,
    run_native_shell_command, sync_file_to_local_dir, HarnessProgress, ToolCall,
};
use monoai_core::models::{
    load_state_from_path, now_ms, save_state_to_path, AppState, EffortLevel, HarnessMode,
    ProviderKind, ToolRunRecord,
};
use monoai_core::providers::{detect_provider_from_key, fetch_models, NVIDIA_POPULAR_MODELS};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};

// Burnt-Black & Titanium-Gray Palette
const BG_BASE: egui::Color32 = egui::Color32::from_rgb(5, 5, 6);
const BG_SIDEBAR: egui::Color32 = egui::Color32::from_rgb(10, 10, 13);
const BG_SURFACE: egui::Color32 = egui::Color32::from_rgb(18, 18, 22);
const BG_BUBBLE_USER: egui::Color32 = egui::Color32::from_rgb(32, 32, 39);
const BG_CODE: egui::Color32 = egui::Color32::from_rgb(8, 8, 11);
const BORDER_SUBTLE: egui::Color32 = egui::Color32::from_rgb(36, 36, 44);
const BORDER_STRONG: egui::Color32 = egui::Color32::from_rgb(62, 62, 74);
const TEXT_PRIMARY: egui::Color32 = egui::Color32::from_rgb(236, 236, 240);
const TEXT_SECONDARY: egui::Color32 = egui::Color32::from_rgb(161, 161, 170);
const TEXT_MUTED: egui::Color32 = egui::Color32::from_rgb(113, 113, 122);
const ACCENT_OK: egui::Color32 = egui::Color32::from_rgb(74, 222, 128);
const ACCENT_WARN: egui::Color32 = egui::Color32::from_rgb(251, 191, 36);
const ACCENT_ERR: egui::Color32 = egui::Color32::from_rgb(248, 113, 113);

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
    show_sidebar: bool,
    show_workspace: bool,
    ide_tab: IdeTab,
    active_file: String,
    sidebar_search: String,
    composer_text: String,
    status_toast: Option<(String, u64)>,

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

    show_project_modal: bool,
    editing_project_id: Option<String>,
    proj_name_buf: String,
    proj_desc_buf: String,
    proj_instr_buf: String,

    rename_chat_id: Option<String>,
    rename_chat_buf: String,

    new_file_modal: bool,
    new_file_buf: String,

    // Terminal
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
        r"C:\Windows\Fonts\tahoma.ttf",
        r"C:\Windows\Fonts\segoeui.ttf",
        r"C:\Windows\Fonts\arial.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/noto/NotoSansArabic-Regular.ttf",
        "/System/Library/Fonts/Supplemental/Tahoma.ttf",
    ];
    for p in candidates {
        if let Ok(bytes) = std::fs::read(p) {
            return Some(bytes);
        }
    }
    None
}

fn apply_burnt_black_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = BG_SURFACE;
    visuals.panel_fill = BG_BASE;
    visuals.faint_bg_color = BG_SURFACE;
    visuals.extreme_bg_color = BG_CODE;
    visuals.widgets.noninteractive.bg_fill = BG_SURFACE;
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, BORDER_SUBTLE);
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(24, 24, 30);
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, BORDER_SUBTLE);
    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, TEXT_SECONDARY);
    visuals.widgets.inactive.rounding = egui::Rounding::same(8.0);
    visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(36, 36, 44);
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, BORDER_STRONG);
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.hovered.rounding = egui::Rounding::same(8.0);
    visuals.widgets.active.bg_fill = egui::Color32::from_rgb(48, 48, 58);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.active.rounding = egui::Rounding::same(8.0);
    visuals.selection.bg_fill = egui::Color32::from_rgb(68, 68, 82);
    visuals.window_rounding = egui::Rounding::same(14.0);
    visuals.window_stroke = egui::Stroke::new(1.0, BORDER_STRONG);
    ctx.set_visuals(visuals);
}

impl MonoDesktopApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        apply_burnt_black_theme(&cc.egui_ctx);

        if let Some(font_bytes) = load_system_persian_font() {
            let mut fonts = egui::FontDefinitions::default();
            fonts
                .font_data
                .insert("system_persian".to_owned(), egui::FontData::from_owned(font_bytes));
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
            sidebar_search: String::new(),
            composer_text: String::new(),
            status_toast: None,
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
            show_project_modal: false,
            editing_project_id: None,
            proj_name_buf: String::new(),
            proj_desc_buf: String::new(),
            proj_instr_buf: String::new(),
            rename_chat_id: None,
            rename_chat_buf: String::new(),
            new_file_modal: false,
            new_file_buf: String::new(),
            term_cmd_buf: String::new(),
            term_output: "MonoAI Native Rust Terminal ready (zero bridge required).\n".to_string(),
            lint_status: "Ready".to_string(),
            lint_is_err: false,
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
            self.proj_instr_buf = "Keep code modular, clean, and verified with zero TODO stubs.".to_string();
        }
        self.show_project_modal = true;
    }

    fn poll_worker(&mut self) {
        while let Ok(ev) = self.worker_rx.try_recv() {
            match ev {
                WorkerEvent::Step { step, max_steps } => {
                    self.running_label = format!("Harness step {}/{}...", step, max_steps);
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
                            self.models_status = format!("Connected! Found {} model(s).", list.len());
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

        // Handle local slash commands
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
                "Audit all workspace files for bugs, edge cases, and architectural improvements.".to_string()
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

        self.is_running = true;
        self.running_label = "MonoAI Harness thinking...".to_string();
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
                                content: format!("API Error: {}\n\nClick Mono Core · API Key at the top to check your key or model.", e),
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
            "Connecting to {} (Native Rust TLS — Zero CORS)...",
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

    fn render_sidebar(&mut self, ctx: &egui::Context) {
        let mut enter_proj: Option<String> = None;
        let mut edit_proj: Option<String> = None;
        let mut del_proj: Option<String> = None;
        let mut star_proj: Option<String> = None;
        let mut open_chat: Option<String> = None;
        let mut rename_chat: Option<(String, String)> = None;
        let mut del_chat: Option<String> = None;
        let mut new_general_chat = false;
        let mut new_project_click = false;
        let mut open_settings_click = false;

        egui::SidePanel::left("left_sidebar")
            .resizable(true)
            .default_width(256.0)
            .min_width(205.0)
            .max_width(340.0)
            .frame(
                egui::Frame::none()
                    .fill(BG_SIDEBAR)
                    .stroke(egui::Stroke::new(1.0, BORDER_SUBTLE))
                    .inner_margin(egui::Margin::symmetric(10.0, 10.0)),
            )
            .show(ctx, |ui| {
                // Header
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("MonoAI").size(19.0).strong().color(TEXT_PRIMARY));
                    ui.label(
                        egui::RichText::new("RUST")
                            .size(10.0)
                            .monospace()
                            .color(TEXT_SECONDARY),
                    );
                });
                ui.add_space(8.0);

                if ui
                    .add_sized(
                        [ui.available_width(), 32.0],
                        egui::Button::new(egui::RichText::new("+ New Chat").color(TEXT_PRIMARY))
                            .fill(BG_SURFACE)
                            .stroke(egui::Stroke::new(1.0, BORDER_STRONG))
                            .rounding(egui::Rounding::same(10.0)),
                    )
                    .clicked()
                {
                    new_general_chat = true;
                }

                ui.add_space(6.0);
                ui.add(
                    egui::TextEdit::singleline(&mut self.sidebar_search)
                        .hint_text("Search projects & chats...")
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(8.0);

                let q = self.sidebar_search.trim().to_lowercase();

                // 1. SEPARATED PROJECTS BAR
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("PROJECTS")
                            .size(11.0)
                            .strong()
                            .color(TEXT_MUTED),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("+ New").clicked() {
                            new_project_click = true;
                        }
                    });
                });
                ui.add_space(3.0);

                egui::ScrollArea::vertical()
                    .id_salt("projects_scroll")
                    .max_height(190.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let mut sorted_idx: Vec<usize> = (0..self.state.projects.len()).collect();
                        sorted_idx.sort_by(|&a, &b| {
                            self.state.projects[b]
                                .starred
                                .cmp(&self.state.projects[a].starred)
                                .then(
                                    self.state.projects[b]
                                        .updated_at
                                        .cmp(&self.state.projects[a].updated_at),
                                )
                        });

                        let mut shown = 0;
                        for idx in sorted_idx {
                            let p = &self.state.projects[idx];
                            if !q.is_empty() && !p.name.to_lowercase().contains(&q) {
                                continue;
                            }
                            shown += 1;
                            let is_active =
                                self.state.active_project_id.as_deref() == Some(p.id.as_str());
                            let fill = if is_active {
                                egui::Color32::from_rgb(30, 30, 38)
                            } else {
                                egui::Color32::TRANSPARENT
                            };
                            egui::Frame::none()
                                .fill(fill)
                                .rounding(egui::Rounding::same(8.0))
                                .inner_margin(egui::Margin::symmetric(6.0, 4.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let star_icon = if p.starred { "*" } else { "-" };
                                        if ui.small_button(star_icon).clicked() {
                                            star_proj = Some(p.id.clone());
                                        }
                                        let disp = persian::format_display_text(&p.name);
                                        if ui
                                            .selectable_label(is_active, disp)
                                            .clicked()
                                        {
                                            enter_proj = Some(p.id.clone());
                                        }
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if ui
                                                    .small_button(
                                                        egui::RichText::new("x").color(ACCENT_ERR),
                                                    )
                                                    .on_hover_text("Delete Project")
                                                    .clicked()
                                                {
                                                    del_proj = Some(p.id.clone());
                                                }
                                                if ui
                                                    .small_button("e")
                                                    .on_hover_text("Edit Project")
                                                    .clicked()
                                                {
                                                    edit_proj = Some(p.id.clone());
                                                }
                                            },
                                        );
                                    });
                                });
                        }
                        if shown == 0 {
                            ui.label(egui::RichText::new("No projects").size(11.5).color(TEXT_MUTED));
                        }
                    });

                ui.add_space(6.0);
                ui.separator();
                ui.add_space(4.0);

                // 2. SEPARATED GENERAL CHATS BAR
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("CHATS")
                            .size(11.0)
                            .strong()
                            .color(TEXT_MUTED),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("+ Chat").clicked() {
                            new_general_chat = true;
                        }
                    });
                });
                ui.add_space(3.0);

                let footer_h = 46.0;
                let chats_h = (ui.available_height() - footer_h).max(80.0);
                egui::ScrollArea::vertical()
                    .id_salt("chats_scroll")
                    .max_height(chats_h)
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
                            self.state.chats[b]
                                .updated_at
                                .cmp(&self.state.chats[a].updated_at)
                        });

                        let mut shown = 0;
                        for idx in general {
                            let c = &self.state.chats[idx];
                            if !q.is_empty() && !c.title.to_lowercase().contains(&q) {
                                continue;
                            }
                            shown += 1;
                            let is_active =
                                self.state.active_chat_id.as_deref() == Some(c.id.as_str());
                            let fill = if is_active {
                                egui::Color32::from_rgb(30, 30, 38)
                            } else {
                                egui::Color32::TRANSPARENT
                            };
                            egui::Frame::none()
                                .fill(fill)
                                .rounding(egui::Rounding::same(8.0))
                                .inner_margin(egui::Margin::symmetric(6.0, 4.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let disp = persian::format_display_text(&c.title);
                                        if ui.selectable_label(is_active, disp).clicked() {
                                            open_chat = Some(c.id.clone());
                                        }
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if ui
                                                    .small_button(
                                                        egui::RichText::new("x").color(ACCENT_ERR),
                                                    )
                                                    .on_hover_text("Delete Chat")
                                                    .clicked()
                                                {
                                                    del_chat = Some(c.id.clone());
                                                }
                                                if ui
                                                    .small_button("r")
                                                    .on_hover_text("Rename Chat")
                                                    .clicked()
                                                {
                                                    rename_chat =
                                                        Some((c.id.clone(), c.title.clone()));
                                                }
                                            },
                                        );
                                    });
                                });
                        }
                        if shown == 0 {
                            ui.label(egui::RichText::new("No chats yet").size(11.5).color(TEXT_MUTED));
                        }
                    });

                // Footer
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.horizontal(|ui| {
                        if ui
                            .add_sized(
                                [ui.available_width(), 32.0],
                                egui::Button::new(format!(
                                    "Settings · {}",
                                    self.state.settings.provider.display_name()
                                )),
                            )
                            .clicked()
                        {
                            open_settings_click = true;
                        }
                    });
                });
            });

        if new_general_chat {
            self.state.active_project_id = None;
            self.state.active_chat_id = None;
            self.ensure_active_file();
            self.save();
        }
        if new_project_click {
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
        if let Some(id) = open_chat {
            if let Some(c) = self.state.chats.iter().find(|x| x.id == id) {
                self.state.active_project_id = c.project_id.clone();
                self.state.active_chat_id = Some(id);
                self.ensure_active_file();
                self.save();
            }
        }
        if let Some((id, cur_title)) = rename_chat {
            self.rename_chat_id = Some(id);
            self.rename_chat_buf = cur_title;
        }
        if let Some(id) = del_chat {
            self.state.delete_chat(&id);
            self.save();
            self.toast("Chat deleted");
        }
        if open_settings_click {
            self.open_settings();
        }
    }

    fn render_top_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("top_bar")
            .frame(
                egui::Frame::none()
                    .fill(egui::Color32::from_rgb(9, 9, 12))
                    .stroke(egui::Stroke::new(1.0, BORDER_SUBTLE))
                    .inner_margin(egui::Margin::symmetric(12.0, 8.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.button(if self.show_sidebar { "<|" } else { "|>" }).clicked() {
                        self.show_sidebar = !self.show_sidebar;
                    }

                    let prov_label = if !self.state.settings.api_key.is_empty()
                        || !self.state.settings.provider.needs_api_key()
                    {
                        format!("Mono Core · {}", self.state.settings.provider.display_name())
                    } else {
                        "Mono Core · Set API Key".to_string()
                    };
                    if ui
                        .add(
                            egui::Button::new(egui::RichText::new(prov_label).color(TEXT_PRIMARY))
                                .fill(BG_SURFACE)
                                .stroke(egui::Stroke::new(1.0, BORDER_STRONG))
                                .rounding(egui::Rounding::same(16.0)),
                        )
                        .clicked()
                    {
                        self.open_settings();
                    }

                    let active_proj_name: Option<String> = self
                        .state
                        .active_project_id
                        .as_ref()
                        .and_then(|pid| self.state.projects.iter().find(|p| &p.id == pid))
                        .map(|proj| persian::format_display_text(&proj.name));

                    if let Some(pname) = active_proj_name {
                        ui.separator();
                        ui.label(
                            egui::RichText::new(format!("Project: {}", pname))
                                .strong()
                                .color(TEXT_PRIMARY),
                        );
                        if ui.small_button("+ Project Chat").clicked() {
                            self.state.active_chat_id = None;
                            self.save();
                        }
                        if ui.small_button("Exit Project").clicked() {
                            self.state.active_project_id = None;
                            self.state.active_chat_id = None;
                            self.ensure_active_file();
                            self.save();
                        }
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let ws_lbl = if self.show_workspace {
                            "Workspace [ON]"
                        } else {
                            "Workspace [OFF]"
                        };
                        if ui.button(ws_lbl).clicked() {
                            self.show_workspace = !self.show_workspace;
                        }
                        if let Some((ref msg, until)) = self.status_toast {
                            if now_ms() < until {
                                ui.label(egui::RichText::new(msg).size(11.5).color(ACCENT_OK));
                            }
                        }
                    });
                });
            });
    }

    fn render_workspace_panel(&mut self, ctx: &egui::Context) {
        if !self.show_workspace {
            return;
        }
        egui::SidePanel::right("right_workspace")
            .resizable(true)
            .default_width(470.0)
            .min_width(300.0)
            .max_width(760.0)
            .frame(
                egui::Frame::none()
                    .fill(BG_SIDEBAR)
                    .stroke(egui::Stroke::new(1.0, BORDER_SUBTLE))
                    .inner_margin(egui::Margin::symmetric(10.0, 10.0)),
            )
            .show(ctx, |ui| {
                // IDE Tabs
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.ide_tab, IdeTab::Files, "Files & Editor");
                    ui.selectable_value(&mut self.ide_tab, IdeTab::MonoMd, "MONO.md");
                    ui.selectable_value(&mut self.ide_tab, IdeTab::Diff, "Diff");
                    ui.selectable_value(&mut self.ide_tab, IdeTab::Terminal, "Terminal");
                });
                ui.separator();

                match self.ide_tab {
                    IdeTab::Files => self.render_ide_files_tab(ui),
                    IdeTab::MonoMd => self.render_ide_monomd_tab(ui),
                    IdeTab::Diff => self.render_ide_diff_tab(ui),
                    IdeTab::Terminal => self.render_ide_terminal_tab(ui, ctx),
                }
            });
    }

    fn render_ide_files_tab(&mut self, ui: &mut egui::Ui) {
        let mut open_folder_click = false;
        let mut run_lint_click = false;
        let mut copy_click = false;

        ui.horizontal_wrapped(|ui| {
            if ui.small_button("+ New File").clicked() {
                self.new_file_buf = "module.rs".to_string();
                self.new_file_modal = true;
            }
            if ui.small_button("Open Folder").clicked() {
                open_folder_click = true;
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
                    .color(ACCENT_OK),
            );
        }

        // File list
        let mut select_file: Option<String> = None;
        let mut del_file: Option<String> = None;
        egui::ScrollArea::vertical()
            .id_salt("ws_file_list")
            .max_height(125.0)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let paths: Vec<String> = self.state.active_scope().files.keys().cloned().collect();
                for p in paths {
                    let is_sel = p == self.active_file;
                    ui.horizontal(|ui| {
                        if ui
                            .selectable_label(is_sel, egui::RichText::new(&p).monospace().size(12.0))
                            .clicked()
                        {
                            select_file = Some(p.clone());
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .small_button(egui::RichText::new("x").color(ACCENT_ERR))
                                .clicked()
                            {
                                del_file = Some(p.clone());
                            }
                        });
                    });
                }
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

        ui.separator();

        // Editor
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
            egui::ScrollArea::both()
                .id_salt("code_editor_scroll")
                .max_height(editor_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let resp = ui.add(
                        egui::TextEdit::multiline(&mut edited_content)
                            .code_editor()
                            .desired_width(f32::INFINITY)
                            .desired_rows(22),
                    );
                    changed = resp.changed();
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
            ui.label(egui::RichText::new("No file selected.").color(TEXT_MUTED));
        }

        ui.label(
            egui::RichText::new(&self.lint_status)
                .size(11.0)
                .monospace()
                .color(if self.lint_is_err { ACCENT_ERR } else { ACCENT_OK }),
        );
    }

    fn render_ide_monomd_tab(&mut self, ui: &mut egui::Ui) {
        ui.label(
            egui::RichText::new("MONO.md — Project Rules & System Instructions")
                .strong()
                .color(TEXT_PRIMARY),
        );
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
        ui.add_space(10.0);
        ui.label(
            egui::RichText::new("Architecture Memory & Notes")
                .strong()
                .color(TEXT_PRIMARY),
        );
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
        let mut restore_latest = false;
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Changes since last checkpoint").strong());
            if ui.small_button("Restore Last Checkpoint").clicked() {
                restore_latest = true;
            }
        });
        ui.separator();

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
            ui.label(egui::RichText::new("No checkpoints recorded yet.").color(TEXT_MUTED));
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
                        ui.label(egui::RichText::new(&p).monospace().strong().color(TEXT_PRIMARY));
                        let diff = compute_unified_diff(a, b);
                        render_diff_lines(ui, &diff);
                        ui.add_space(8.0);
                    }
                }
                if !any {
                    ui.label(egui::RichText::new("Workspace matches latest checkpoint.").color(TEXT_MUTED));
                }
            });
    }

    fn render_ide_terminal_tab(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.label(
            egui::RichText::new("Native OS Shell (Windows CMD / Linux sh)")
                .strong()
                .color(TEXT_PRIMARY),
        );
        ui.horizontal(|ui| {
            let enter = ui
                .add(
                    egui::TextEdit::singleline(&mut self.term_cmd_buf)
                        .hint_text("e.g., cargo check, python --version, git status")
                        .desired_width(ui.available_width() - 64.0),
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
        egui::ScrollArea::vertical()
            .id_salt("term_out_scroll")
            .stick_to_bottom(true)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let mut term_view = self.term_output.clone();
                ui.add(
                    egui::TextEdit::multiline(&mut term_view)
                        .code_editor()
                        .desired_width(f32::INFINITY)
                        .desired_rows(22),
                );
            });
    }

    fn render_composer(&mut self, ctx: &egui::Context) {
        let mut send_now = false;
        egui::TopBottomPanel::bottom("composer_bar")
            .frame(
                egui::Frame::none()
                    .fill(BG_BASE)
                    .inner_margin(egui::Margin::symmetric(16.0, 10.0)),
            )
            .show(ctx, |ui| {
                egui::Frame::none()
                    .fill(BG_SURFACE)
                    .stroke(egui::Stroke::new(1.0, BORDER_STRONG))
                    .rounding(egui::Rounding::same(16.0))
                    .inner_margin(egui::Margin::symmetric(12.0, 10.0))
                    .show(ui, |ui| {
                        let resp = ui.add(
                            egui::TextEdit::multiline(&mut self.composer_text)
                                .hint_text("Ask MonoAI Rust Harness to plan, build, patch, or type /plan, /review, /fix, /init...")
                                .desired_rows(2)
                                .desired_width(f32::INFINITY),
                        );
                        if resp.has_focus()
                            && ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift)
                        {
                            send_now = true;
                        }

                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            // Harness mode selector
                            for m in [
                                HarnessMode::Agent,
                                HarnessMode::Plan,
                                HarnessMode::Review,
                                HarnessMode::Chat,
                            ] {
                                if ui
                                    .selectable_label(self.state.settings.harness_mode == m, m.label())
                                    .clicked()
                                {
                                    self.state.settings.harness_mode = m;
                                    self.save();
                                }
                            }
                            ui.separator();

                            if ui
                                .selectable_label(self.state.settings.auto_run, "Auto-Run")
                                .on_hover_text("Auto-approve file edits (shell commands always ask)")
                                .clicked()
                            {
                                self.state.settings.auto_run = !self.state.settings.auto_run;
                                self.save();
                            }
                            if ui
                                .selectable_label(self.state.settings.thinking, "Thinking")
                                .clicked()
                            {
                                self.state.settings.thinking = !self.state.settings.thinking;
                                self.save();
                            }

                            let mut effort_changed = false;
                            egui::ComboBox::from_id_salt("effort_combo")
                                .width(85.0)
                                .selected_text(format!(
                                    "Effort: {}",
                                    self.state.settings.effort.label()
                                ))
                                .show_ui(ui, |ui| {
                                    for eff in EffortLevel::all() {
                                        if ui
                                            .selectable_value(
                                                &mut self.state.settings.effort,
                                                *eff,
                                                eff.label(),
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

                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let btn_text = if self.is_running { "Working..." } else { "Send" };
                                if ui
                                    .add_enabled(
                                        !self.is_running,
                                        egui::Button::new(
                                            egui::RichText::new(btn_text)
                                                .strong()
                                                .color(egui::Color32::from_rgb(10, 10, 12)),
                                        )
                                        .fill(TEXT_PRIMARY)
                                        .rounding(egui::Rounding::same(10.0)),
                                    )
                                    .clicked()
                                {
                                    send_now = true;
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

    fn render_center_chat(&mut self, ctx: &egui::Context) {
        let mut quick_prompt: Option<String> = None;
        let mut restore_cp: Option<String> = None;
        let mut open_proj_chat: Option<String> = None;
        let mut del_proj_chat: Option<String> = None;
        let mut copy_msg: Option<String> = None;
        let mut execute_plan_txt: Option<String> = None;
        let mut autofix_review_txt: Option<String> = None;
        let mut approval_choice: Option<bool> = None;

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(BG_BASE)
                    .inner_margin(egui::Margin::symmetric(18.0, 14.0)),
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
                    ui.vertical_centered(|ui| {
                        ui.add_space(44.0);
                        let heading = if let Some(ref pid) = self.state.active_project_id {
                            self.state
                                .projects
                                .iter()
                                .find(|p| &p.id == pid)
                                .map(|p| persian::format_display_text(&p.name))
                                .unwrap_or_else(|| "MonoAI Harness".to_string())
                        } else {
                            "MonoAI Rust Harness".to_string()
                        };
                        ui.label(egui::RichText::new(heading).size(30.0).strong().color(TEXT_PRIMARY));
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new("100% Native Rust Engine — Zero CORS (NVIDIA NIM ready), Zero Lag, Repo Map, Surgical Diffs & Checkpoints.")
                                .size(13.0)
                                .color(TEXT_SECONDARY),
                        );
                        ui.add_space(18.0);
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("Build modular Rust CLI").clicked() {
                                quick_prompt = Some("Create a clean, well-structured Rust utility in main.rs with full error handling and unit tests.".to_string());
                            }
                            if ui.button("/plan Architect first").clicked() {
                                quick_prompt = Some("/plan Analyze the current workspace and design a clean architecture.".to_string());
                            }
                            if ui.button("/review Audit code").clicked() {
                                quick_prompt = Some("/review Audit all workspace files for bugs and improvements.".to_string());
                            }
                            if ui.button("/init MONO.md").clicked() {
                                quick_prompt = Some("/init".to_string());
                            }
                        });
                    });

                    // Show project chats when inside a project
                    if let Some(ref pid) = self.state.active_project_id {
                        let p_chats: Vec<(String, String, usize)> = self
                            .state
                            .chats
                            .iter()
                            .filter(|c| c.project_id.as_deref() == Some(pid.as_str()))
                            .map(|c| (c.id.clone(), c.title.clone(), c.messages.len()))
                            .collect();
                        if !p_chats.is_empty() {
                            ui.add_space(24.0);
                            ui.label(egui::RichText::new("CHATS IN THIS PROJECT").size(11.0).color(TEXT_MUTED));
                            ui.add_space(4.0);
                            for (cid, title, cnt) in p_chats {
                                egui::Frame::none()
                                    .fill(BG_SURFACE)
                                    .stroke(egui::Stroke::new(1.0, BORDER_SUBTLE))
                                    .rounding(egui::Rounding::same(10.0))
                                    .inner_margin(egui::Margin::symmetric(10.0, 7.0))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            if ui.selectable_label(false, persian::format_display_text(&title)).clicked() {
                                                open_proj_chat = Some(cid.clone());
                                            }
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                if ui.small_button(egui::RichText::new("x").color(ACCENT_ERR)).clicked() {
                                                    del_proj_chat = Some(cid.clone());
                                                }
                                                ui.label(egui::RichText::new(format!("{} msgs", cnt)).size(11.0).color(TEXT_MUTED));
                                            });
                                        });
                                    });
                                ui.add_space(4.0);
                            }
                        }
                    }
                    return;
                }

                egui::ScrollArea::vertical()
                    .id_salt("chat_feed_scroll")
                    .auto_shrink([false, false])
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        for (idx, msg) in messages.iter().enumerate() {
                            if msg.role == "user" {
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                                    egui::Frame::none()
                                        .fill(BG_BUBBLE_USER)
                                        .stroke(egui::Stroke::new(1.0, BORDER_STRONG))
                                        .rounding(egui::Rounding::same(16.0))
                                        .inner_margin(egui::Margin::symmetric(14.0, 10.0))
                                        .show(ui, |ui| {
                                            ui.set_max_width((ui.available_width() * 0.82).max(200.0));
                                            let disp = persian::format_display_text(&msg.content);
                                            ui.label(egui::RichText::new(disp).size(14.0).color(TEXT_PRIMARY));
                                        });
                                });
                            } else {
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new("MonoAI").strong().size(13.5).color(TEXT_PRIMARY));
                                    ui.label(egui::RichText::new(msg.mode.label()).monospace().size(10.5).color(TEXT_MUTED));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui.small_button("Copy").clicked() {
                                            copy_msg = Some(msg.content.clone());
                                        }
                                        if let Some(ref cp_id) = msg.checkpoint_id {
                                            if ui.small_button("Restore Checkpoint").clicked() {
                                                restore_cp = Some(cp_id.clone());
                                            }
                                        }
                                    });
                                });

                                if !msg.thought.trim().is_empty() {
                                    egui::CollapsingHeader::new("Reasoning & Plan")
                                        .id_salt(format!("thought_{}", idx))
                                        .default_open(msg.mode == HarnessMode::Plan)
                                        .show(ui, |ui| {
                                            let disp = persian::format_display_text(&msg.thought);
                                            ui.label(egui::RichText::new(disp).size(12.2).color(TEXT_SECONDARY));
                                        });
                                }

                                for (ti, tr) in msg.tool_runs.iter().enumerate() {
                                    render_tool_card(ui, tr, format!("tool_{}_{}", idx, ti));
                                }

                                let disp_body = persian::format_display_text(&msg.content);
                                ui.label(egui::RichText::new(disp_body).size(14.0).color(TEXT_PRIMARY));

                                if msg.mode == HarnessMode::Plan && !msg.content.is_empty() {
                                    ui.add_space(4.0);
                                    if ui.button("Approve & Execute Plan").clicked() {
                                        execute_plan_txt = Some(format!("{}\n{}", msg.thought, msg.content));
                                    }
                                } else if msg.mode == HarnessMode::Review && !msg.content.is_empty() {
                                    ui.add_space(4.0);
                                    if ui.button("Auto-Fix Review Findings").clicked() {
                                        autofix_review_txt = Some(msg.content.clone());
                                    }
                                }
                            }
                            ui.add_space(12.0);
                        }

                        // Live in-progress state & permission gate
                        if self.is_running {
                            ui.label(egui::RichText::new(&self.running_label).color(ACCENT_WARN).strong());
                            for (ti, tr) in self.live_tools.iter().enumerate() {
                                render_tool_card(ui, tr, format!("live_tool_{}", ti));
                            }
                            if let Some(ref pend) = self.pending_approval {
                                egui::Frame::none()
                                    .fill(egui::Color32::from_rgb(38, 30, 16))
                                    .stroke(egui::Stroke::new(1.0, ACCENT_WARN))
                                    .rounding(egui::Rounding::same(10.0))
                                    .inner_margin(egui::Margin::symmetric(12.0, 10.0))
                                    .show(ui, |ui| {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "Permission required: {} on {}",
                                                pend.tool_name, pend.target
                                            ))
                                            .strong()
                                            .color(ACCENT_WARN),
                                        );
                                        ui.label(egui::RichText::new(&pend.preview).monospace().size(11.5));
                                        ui.horizontal(|ui| {
                                            if ui.button("Approve").clicked() {
                                                approval_choice = Some(true);
                                            }
                                            if ui.button("Deny").clicked() {
                                                approval_choice = Some(false);
                                            }
                                        });
                                    });
                            }
                        }
                    });
            });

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
        if let Some(plan) = execute_plan_txt {
            self.state.settings.harness_mode = HarnessMode::Agent;
            self.start_send(format!("Execute the approved plan step-by-step:\n\n{}", plan), ctx);
        }
        if let Some(rev) = autofix_review_txt {
            self.state.settings.harness_mode = HarnessMode::Agent;
            self.start_send(format!("Fix all findings from this code review:\n\n{}", rev), ctx);
        }
    }

    fn render_modals(&mut self, ctx: &egui::Context) {
        // 1. Settings Modal
        if self.show_settings {
            let mut close_win = false;
            let mut save_win = false;
            let mut fetch_click = false;

            egui::Window::new("Mono Core · Native Rust API Settings")
                .collapsible(false)
                .resizable(true)
                .default_width(500.0)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label("Provider (100% Native Rust TLS — ZERO CORS):");
                    egui::ComboBox::from_id_salt("settings_provider_combo")
                        .width(ui.available_width())
                        .selected_text(self.settings_draft_provider.display_name())
                        .show_ui(ui, |ui| {
                            for p in ProviderKind::all() {
                                if ui
                                    .selectable_value(
                                        &mut self.settings_draft_provider,
                                        *p,
                                        p.display_name(),
                                    )
                                    .clicked()
                                {
                                    self.settings_draft_url = p.default_base_url().to_string();
                                }
                            }
                        });

                    ui.add_space(6.0);
                    ui.label("API Key (auto-detects nvapi-, AIza, sk-or-, gsk_, sk-ant-, xai-):");
                    if ui
                        .add(
                            egui::TextEdit::singleline(&mut self.settings_draft_key)
                                .password(true)
                                .desired_width(f32::INFINITY),
                        )
                        .changed()
                    {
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
                        ui.add(
                            egui::TextEdit::singleline(&mut self.settings_draft_url)
                                .desired_width(f32::INFINITY),
                        );
                    }

                    ui.add_space(6.0);
                    ui.label("Backend Model ID (optional override):");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.settings_draft_model)
                            .hint_text(self.settings_draft_provider.default_model())
                            .desired_width(f32::INFINITY),
                    );

                    ui.add_space(6.0);
                    if ui
                        .add_enabled(
                            !self.fetching_models,
                            egui::Button::new("Fetch Available Models & Test Connection"),
                        )
                        .clicked()
                    {
                        fetch_click = true;
                    }

                    if !self.models_status.is_empty() {
                        let col = if self.models_status.starts_with("Connected") {
                            ACCENT_OK
                        } else if self.models_status.starts_with("Connection failed") {
                            ACCENT_ERR
                        } else {
                            TEXT_SECONDARY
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
                                        if ui.selectable_label(sel, m).clicked() {
                                            self.settings_draft_model = m.clone();
                                        }
                                    }
                                });
                            });
                    }

                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label("Temperature:");
                        ui.add(egui::Slider::new(&mut self.settings_draft_temp, 0.0..=1.2).step_by(0.1));
                    });
                    ui.horizontal(|ui| {
                        ui.label("Max Agent Steps:");
                        ui.add(egui::Slider::new(&mut self.settings_draft_steps, 1..=15));
                    });

                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() {
                            close_win = true;
                        }
                        if ui.button("Save Settings").clicked() {
                            save_win = true;
                        }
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

        // 2. Project Modal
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
                    self.state.update_project(
                        &id,
                        self.proj_name_buf.clone(),
                        self.proj_desc_buf.clone(),
                        self.proj_instr_buf.clone(),
                    );
                } else {
                    self.state.create_project(
                        self.proj_name_buf.clone(),
                        self.proj_desc_buf.clone(),
                        self.proj_instr_buf.clone(),
                    );
                }
                self.ensure_active_file();
                self.save();
                self.show_project_modal = false;
                self.toast("Project saved");
            }
            if close {
                self.show_project_modal = false;
            }
        }

        // 3. Rename Chat Modal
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
                self.state.rename_chat(&cid, self.rename_chat_buf.clone());
                self.save();
                self.rename_chat_id = None;
            }
            if close {
                self.rename_chat_id = None;
            }
        }

        // 4. New Workspace File Modal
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

fn render_tool_card(ui: &mut egui::Ui, tr: &ToolRunRecord, id_salt: String) {
    let border = match tr.status.as_str() {
        "ok" => egui::Color32::from_rgb(34, 86, 54),
        "err" | "denied" => egui::Color32::from_rgb(120, 44, 44),
        _ => BORDER_SUBTLE,
    };
    egui::Frame::none()
        .fill(BG_CODE)
        .stroke(egui::Stroke::new(1.0, border))
        .rounding(egui::Rounding::same(10.0))
        .inner_margin(egui::Margin::symmetric(9.0, 6.0))
        .show(ui, |ui| {
            let header = format!("[{}] {} — {}", tr.name.to_uppercase(), tr.target, tr.status_label);
            egui::CollapsingHeader::new(egui::RichText::new(header).monospace().size(11.5))
                .id_salt(id_salt)
                .default_open(tr.status == "err")
                .show(ui, |ui| {
                    if !tr.diff.is_empty() {
                        render_diff_lines(ui, &tr.diff);
                    } else if !tr.output.is_empty() {
                        ui.label(egui::RichText::new(&tr.output).monospace().size(11.2).color(TEXT_SECONDARY));
                    }
                });
        });
    ui.add_space(4.0);
}

fn render_diff_lines(ui: &mut egui::Ui, diff: &str) {
    for line in diff.lines() {
        let color = if line.starts_with("+ ") {
            ACCENT_OK
        } else if line.starts_with("- ") {
            ACCENT_ERR
        } else {
            TEXT_MUTED
        };
        ui.label(egui::RichText::new(line).monospace().size(11.2).color(color));
    }
}

impl eframe::App for MonoDesktopApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_worker();
        self.render_top_bar(ctx);
        if self.show_sidebar {
            self.render_sidebar(ctx);
        }
        self.render_workspace_panel(ctx);
        self.render_composer(ctx);
        self.render_center_chat(ctx);
        self.render_modals(ctx);
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1380.0, 860.0])
            .with_min_inner_size([860.0, 560.0])
            .with_title("MonoAI Rust Harness"),
        ..Default::default()
    };
    eframe::run_native(
        "MonoAI Rust Harness",
        options,
        Box::new(|cc| Ok(Box::new(MonoDesktopApp::new(cc)))),
    )
}
