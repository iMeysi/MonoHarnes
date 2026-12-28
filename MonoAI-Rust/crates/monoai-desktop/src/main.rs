#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod logo;
mod persian;
mod ui_widgets;

use eframe::egui;
use monoai_core::harness::{
    compute_unified_diff, lint_file, load_local_folder_into_scope, run_harness_turn,
    run_simple_chat_turn,
    run_native_shell_command, sync_file_to_local_dir, HarnessProgress, ToolCall,
};
use monoai_core::models::{
    load_state_from_path, now_ms, save_state_to_path, AppState, EffortLevel, HarnessMode,
    ProviderKind, ToolRunRecord,
};
use monoai_core::providers::{detect_provider_from_key, fetch_models, NVIDIA_POPULAR_MODELS};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use ui_widgets::{
    aura_flow_ring, aura_stepper, aura_toggle_switch, icon_button, render_message_body, IconKind,
    Palette,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AppSection {
    Harness,
    SimpleChat,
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
    section: AppSection,
    applied_dark: Option<bool>,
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
    visuals.window_fill = pal.bg_card;
    visuals.panel_fill = pal.bg_canvas;
    visuals.faint_bg_color = pal.bg_subtle;
    visuals.extreme_bg_color = if dark {
        pal.bg_code
    } else {
        egui::Color32::from_rgb(246, 248, 251)
    };

    visuals.widgets.noninteractive.bg_fill = pal.bg_card;
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, pal.border_subtle);
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, pal.text_primary);

    visuals.widgets.inactive.bg_fill = pal.bg_subtle;
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, pal.border_subtle);
    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, pal.text_primary);
    visuals.widgets.inactive.rounding = egui::Rounding::same(10.0);

    visuals.widgets.hovered.bg_fill = if dark {
        egui::Color32::from_rgb(38, 46, 66)
    } else {
        egui::Color32::from_rgb(226, 231, 242)
    };
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, pal.border_strong);
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, pal.text_primary);
    visuals.widgets.hovered.rounding = egui::Rounding::same(10.0);

    visuals.widgets.active.bg_fill = pal.accent_indigo;
    visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0, pal.accent_indigo);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0, egui::Color32::WHITE);
    visuals.widgets.active.rounding = egui::Rounding::same(10.0);

    visuals.selection.bg_fill = pal.accent_indigo;
    visuals.selection.stroke = egui::Stroke::new(1.0, egui::Color32::WHITE);
    visuals.window_rounding = egui::Rounding::same(18.0);
    visuals.window_stroke = egui::Stroke::new(1.0, pal.border_subtle);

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
            section: AppSection::Harness,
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
            rename_is_simple: false,
            new_file_modal: false,
            new_file_buf: String::new(),
            term_cmd_buf: String::new(),
            term_output: "MonoAI Native Rust Terminal ready (zero bridge required).\n".to_string(),
            lint_status: "Lint Ready".to_string(),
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

    fn handle_escape(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if self.show_settings {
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
        if self.section == AppSection::SimpleChat {
            if self.state.active_simple_chat_id.is_some() {
                self.state.active_simple_chat_id = None;
                self.save();
            } else {
                self.section = AppSection::Harness;
            }
            return;
        }
        if self.state.active_chat_id.is_some() {
            self.state.active_chat_id = None;
            self.save();
        } else if self.state.active_project_id.is_some() {
            self.state.active_project_id = None;
            self.ensure_active_file();
            self.save();
        }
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
                                content: format!(
                                    "API Error: {}\n\nClick Settings to verify your API key or model.",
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

        self.is_running = true;
        self.running_label = self.t("monoai is replying...", "مونو در حال پاسخ‌گویی...");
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
                                    "API Error: {}\n\nClick Settings to verify your API key or model.",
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

    fn render_simple_sidebar(&mut self, ctx: &egui::Context) {
        let pal = self.pal();
        let mut new_simple = false;
        let mut open_simple: Option<String> = None;
        let mut rename_simple: Option<(String, String)> = None;
        let mut del_simple: Option<String> = None;
        let mut open_settings_click = false;

        let new_lbl = self.t("+  New Simple Chat", "+  گفتگوی ساده جدید");
        let search_hint = self.t("Search simple chats...", "جستجو در چت‌های ساده...");
        let head_lbl = self.t("SIMPLE CHATS", "چت‌های ساده");
        let settings_lbl = self.t("Settings", "تنظیمات");

        egui::SidePanel::left("left_sidebar")
            .resizable(true)
            .default_width(270.0)
            .min_width(220.0)
            .max_width(350.0)
            .frame(
                egui::Frame::none()
                    .fill(pal.bg_sidebar)
                    .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                    .inner_margin(egui::Margin::symmetric(12.0, 14.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    logo::paint_mono_logo(ui, 28.0, pal.logo_badge_fg, Some(pal.logo_badge_bg));
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new("monoai")
                            .size(20.0)
                            .strong()
                            .color(pal.text_primary),
                    );
                });
                ui.add_space(12.0);

                if ui
                    .add_sized(
                        [ui.available_width(), 36.0],
                        egui::Button::new(
                            egui::RichText::new(new_lbl)
                                .strong()
                                .color(egui::Color32::WHITE),
                        )
                        .fill(pal.accent_indigo)
                        .stroke(egui::Stroke::NONE)
                        .rounding(egui::Rounding::same(12.0)),
                    )
                    .clicked()
                {
                    new_simple = true;
                }

                ui.add_space(8.0);
                ui.add(
                    egui::TextEdit::singleline(&mut self.sidebar_search)
                        .hint_text(search_hint)
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(12.0);

                ui.label(
                    egui::RichText::new(&head_lbl)
                        .size(11.0)
                        .strong()
                        .color(pal.text_muted),
                );
                ui.add_space(6.0);

                let q = self.sidebar_search.trim().to_lowercase();
                let footer_h = 52.0;
                let list_h = (ui.available_height() - footer_h).max(120.0);

                egui::ScrollArea::vertical()
                    .id_salt("simple_chats_scroll")
                    .max_height(list_h)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let mut sorted_idx: Vec<usize> =
                            (0..self.state.simple_chats.len()).collect();
                        sorted_idx.sort_by(|&a, &b| {
                            self.state.simple_chats[b]
                                .updated_at
                                .cmp(&self.state.simple_chats[a].updated_at)
                        });

                        let mut shown = 0;
                        for idx in sorted_idx {
                            let c = &self.state.simple_chats[idx];
                            if !q.is_empty() && !c.title.to_lowercase().contains(&q) {
                                continue;
                            }
                            shown += 1;
                            let is_active = self.state.active_simple_chat_id.as_deref()
                                == Some(c.id.as_str());
                            let fill = if is_active {
                                pal.bg_card
                            } else {
                                egui::Color32::TRANSPARENT
                            };
                            let stroke = if is_active {
                                egui::Stroke::new(1.0, pal.accent_indigo)
                            } else {
                                egui::Stroke::NONE
                            };
                            egui::Frame::none()
                                .fill(fill)
                                .stroke(stroke)
                                .rounding(egui::Rounding::same(10.0))
                                .inner_margin(egui::Margin::symmetric(8.0, 6.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let disp = persian::format_display_text(&c.title);
                                        let lbl = egui::RichText::new(disp).size(12.8).color(
                                            if is_active {
                                                pal.text_primary
                                            } else {
                                                pal.text_secondary
                                            },
                                        );
                                        if ui.selectable_label(false, lbl).clicked() {
                                            open_simple = Some(c.id.clone());
                                        }
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if icon_button(
                                                    ui,
                                                    IconKind::Trash,
                                                    20.0,
                                                    pal.accent_err,
                                                    egui::Color32::TRANSPARENT,
                                                    egui::Color32::TRANSPARENT,
                                                    "Delete Chat",
                                                )
                                                .clicked()
                                                {
                                                    del_simple = Some(c.id.clone());
                                                }
                                                if icon_button(
                                                    ui,
                                                    IconKind::Edit,
                                                    20.0,
                                                    pal.text_muted,
                                                    egui::Color32::TRANSPARENT,
                                                    egui::Color32::TRANSPARENT,
                                                    "Rename Chat",
                                                )
                                                .clicked()
                                                {
                                                    rename_simple =
                                                        Some((c.id.clone(), c.title.clone()));
                                                }
                                            },
                                        );
                                    });
                                });
                            ui.add_space(3.0);
                        }
                        if shown == 0 {
                            ui.label(
                                egui::RichText::new("No simple chats yet")
                                    .size(11.5)
                                    .color(pal.text_muted),
                            );
                        }
                    });

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    if ui
                        .add_sized(
                            [ui.available_width(), 36.0],
                            egui::Button::new(
                                egui::RichText::new(format!(
                                    "{}  ·  {}",
                                    settings_lbl,
                                    self.state.settings.provider.display_name()
                                ))
                                .size(12.5)
                                .color(pal.text_primary),
                            )
                            .fill(pal.bg_card)
                            .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                            .rounding(egui::Rounding::same(11.0)),
                        )
                        .clicked()
                    {
                        open_settings_click = true;
                    }
                });
            });

        if new_simple {
            self.state.active_simple_chat_id = None;
            self.save();
        }
        if let Some(id) = open_simple {
            self.state.active_simple_chat_id = Some(id);
            self.save();
        }
        if let Some((id, title)) = rename_simple {
            self.rename_chat_id = Some(id);
            self.rename_chat_buf = title;
            self.rename_is_simple = true;
        }
        if let Some(id) = del_simple {
            self.state.delete_simple_chat(&id);
            self.save();
            self.toast("Chat deleted");
        }
        if open_settings_click {
            self.open_settings();
        }
    }

    fn render_sidebar(&mut self, ctx: &egui::Context) {
        if self.section == AppSection::SimpleChat {
            self.render_simple_sidebar(ctx);
            return;
        }
        let pal = self.pal();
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

        let new_chat_lbl = self.t("+  New Chat", "+  گفتگوی جدید");
        let search_hint = self.t("Search spaces & chats...", "جستجو در پروژه‌ها و چت‌ها...");
        let proj_head_lbl = self.t("PROJECTS", "پروژه‌ها");
        let chats_head_lbl = self.t("CHATS", "گفتگوها");
        let settings_lbl = self.t("Settings", "تنظیمات");

        egui::SidePanel::left("left_sidebar")
            .resizable(true)
            .default_width(270.0)
            .min_width(220.0)
            .max_width(350.0)
            .frame(
                egui::Frame::none()
                    .fill(pal.bg_sidebar)
                    .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                    .inner_margin(egui::Margin::symmetric(12.0, 14.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    logo::paint_mono_logo(ui, 28.0, pal.logo_badge_fg, Some(pal.logo_badge_bg));
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new("monoai")
                            .size(20.0)
                            .strong()
                            .color(pal.text_primary),
                    );
                });
                ui.add_space(12.0);

                if ui
                    .add_sized(
                        [ui.available_width(), 36.0],
                        egui::Button::new(
                            egui::RichText::new(new_chat_lbl)
                                .strong()
                                .color(pal.logo_badge_fg),
                        )
                        .fill(pal.logo_badge_bg)
                        .stroke(egui::Stroke::NONE)
                        .rounding(egui::Rounding::same(12.0)),
                    )
                    .clicked()
                {
                    new_general_chat = true;
                }

                ui.add_space(8.0);
                ui.add(
                    egui::TextEdit::singleline(&mut self.sidebar_search)
                        .hint_text(search_hint)
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(12.0);

                let q = self.sidebar_search.trim().to_lowercase();

                // 1. PROJECTS BAR
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(&proj_head_lbl)
                            .size(11.0)
                            .strong()
                            .color(pal.text_muted),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if icon_button(
                            ui,
                            IconKind::Plus,
                            22.0,
                            pal.text_primary,
                            pal.bg_subtle,
                            pal.border_subtle,
                            "New Project",
                        )
                        .clicked()
                        {
                            new_project_click = true;
                        }
                    });
                });
                ui.add_space(4.0);

                egui::ScrollArea::vertical()
                    .id_salt("projects_scroll")
                    .max_height(195.0)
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
                                pal.bg_card
                            } else {
                                egui::Color32::TRANSPARENT
                            };
                            let stroke = if is_active {
                                egui::Stroke::new(1.0, pal.accent_indigo)
                            } else {
                                egui::Stroke::NONE
                            };
                            egui::Frame::none()
                                .fill(fill)
                                .stroke(stroke)
                                .rounding(egui::Rounding::same(10.0))
                                .inner_margin(egui::Margin::symmetric(7.0, 5.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let star_kind = if p.starred {
                                            IconKind::StarFilled
                                        } else {
                                            IconKind::Star
                                        };
                                        let star_col = if p.starred {
                                            pal.accent_indigo
                                        } else {
                                            pal.text_muted
                                        };
                                        if icon_button(
                                            ui,
                                            star_kind,
                                            20.0,
                                            star_col,
                                            egui::Color32::TRANSPARENT,
                                            egui::Color32::TRANSPARENT,
                                            "Star Project",
                                        )
                                        .clicked()
                                        {
                                            star_proj = Some(p.id.clone());
                                        }

                                        let disp = persian::format_display_text(&p.name);
                                        let lbl = egui::RichText::new(disp).size(12.8).color(
                                            if is_active {
                                                pal.text_primary
                                            } else {
                                                pal.text_secondary
                                            },
                                        );
                                        if ui.selectable_label(false, lbl).clicked() {
                                            enter_proj = Some(p.id.clone());
                                        }
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if icon_button(
                                                    ui,
                                                    IconKind::Trash,
                                                    20.0,
                                                    pal.accent_err,
                                                    egui::Color32::TRANSPARENT,
                                                    egui::Color32::TRANSPARENT,
                                                    "Delete Project",
                                                )
                                                .clicked()
                                                {
                                                    del_proj = Some(p.id.clone());
                                                }
                                                if icon_button(
                                                    ui,
                                                    IconKind::Edit,
                                                    20.0,
                                                    pal.text_muted,
                                                    egui::Color32::TRANSPARENT,
                                                    egui::Color32::TRANSPARENT,
                                                    "Edit Project",
                                                )
                                                .clicked()
                                                {
                                                    edit_proj = Some(p.id.clone());
                                                }
                                            },
                                        );
                                    });
                                });
                            ui.add_space(2.0);
                        }
                        if shown == 0 {
                            ui.label(
                                egui::RichText::new("No projects yet")
                                    .size(11.5)
                                    .color(pal.text_muted),
                            );
                        }
                    });

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(6.0);

                // 2. CHATS BAR
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(&chats_head_lbl)
                            .size(11.0)
                            .strong()
                            .color(pal.text_muted),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if icon_button(
                            ui,
                            IconKind::Plus,
                            22.0,
                            pal.text_primary,
                            pal.bg_subtle,
                            pal.border_subtle,
                            "New Chat",
                        )
                        .clicked()
                        {
                            new_general_chat = true;
                        }
                    });
                });
                ui.add_space(4.0);

                let footer_h = 52.0;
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
                                pal.bg_card
                            } else {
                                egui::Color32::TRANSPARENT
                            };
                            let stroke = if is_active {
                                egui::Stroke::new(1.0, pal.border_strong)
                            } else {
                                egui::Stroke::NONE
                            };
                            egui::Frame::none()
                                .fill(fill)
                                .stroke(stroke)
                                .rounding(egui::Rounding::same(10.0))
                                .inner_margin(egui::Margin::symmetric(8.0, 5.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let disp = persian::format_display_text(&c.title);
                                        let lbl = egui::RichText::new(disp).size(12.6).color(
                                            if is_active {
                                                pal.text_primary
                                            } else {
                                                pal.text_secondary
                                            },
                                        );
                                        if ui.selectable_label(false, lbl).clicked() {
                                            open_chat = Some(c.id.clone());
                                        }
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if icon_button(
                                                    ui,
                                                    IconKind::Trash,
                                                    20.0,
                                                    pal.accent_err,
                                                    egui::Color32::TRANSPARENT,
                                                    egui::Color32::TRANSPARENT,
                                                    "Delete Chat",
                                                )
                                                .clicked()
                                                {
                                                    del_chat = Some(c.id.clone());
                                                }
                                                if icon_button(
                                                    ui,
                                                    IconKind::Edit,
                                                    20.0,
                                                    pal.text_muted,
                                                    egui::Color32::TRANSPARENT,
                                                    egui::Color32::TRANSPARENT,
                                                    "Rename Chat",
                                                )
                                                .clicked()
                                                {
                                                    rename_chat =
                                                        Some((c.id.clone(), c.title.clone()));
                                                }
                                            },
                                        );
                                    });
                                });
                            ui.add_space(2.0);
                        }
                        if shown == 0 {
                            ui.label(
                                egui::RichText::new("No chats yet")
                                    .size(11.5)
                                    .color(pal.text_muted),
                            );
                        }
                    });

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    if ui
                        .add_sized(
                            [ui.available_width(), 36.0],
                            egui::Button::new(
                                egui::RichText::new(format!(
                                    "{}  ·  {}",
                                    settings_lbl,
                                    self.state.settings.provider.display_name()
                                ))
                                .size(12.5)
                                .color(pal.text_primary),
                            )
                            .fill(pal.bg_card)
                            .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                            .rounding(egui::Rounding::same(11.0)),
                        )
                        .clicked()
                    {
                        open_settings_click = true;
                    }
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
            self.rename_is_simple = false;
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
        let pal = self.pal();
        let can_back = match self.section {
            AppSection::SimpleChat => self.state.active_simple_chat_id.is_some(),
            AppSection::Harness => {
                self.state.active_chat_id.is_some() || self.state.active_project_id.is_some()
            }
        };
        let mut back_clicked = false;
        let harness_tab_lbl = self.t("Code Harness", "هارنس کد");
        let simple_tab_lbl = self.t("Simple Chat", "چت ساده");

        egui::TopBottomPanel::top("top_bar")
            .frame(
                egui::Frame::none()
                    .fill(pal.bg_canvas)
                    .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                    .inner_margin(egui::Margin::symmetric(14.0, 9.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if icon_button(
                        ui,
                        IconKind::Menu,
                        32.0,
                        pal.text_primary,
                        pal.bg_card,
                        pal.border_subtle,
                        "Toggle Sidebar",
                    )
                    .clicked()
                    {
                        self.show_sidebar = !self.show_sidebar;
                    }

                    if can_back {
                        if icon_button(
                            ui,
                            IconKind::Back,
                            32.0,
                            pal.text_primary,
                            pal.bg_card,
                            pal.border_subtle,
                            "Back to Dashboard",
                        )
                        .clicked()
                        {
                            back_clicked = true;
                        }
                    }

                    // Clean Section Switcher: Code Harness | Simple Chat
                    egui::Frame::none()
                        .fill(pal.bg_subtle)
                        .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                        .rounding(egui::Rounding::same(14.0))
                        .inner_margin(egui::Margin::same(3.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                for (sec, lbl) in [
                                    (AppSection::Harness, harness_tab_lbl.as_str()),
                                    (AppSection::SimpleChat, simple_tab_lbl.as_str()),
                                ] {
                                    let active = self.section == sec;
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                egui::RichText::new(lbl)
                                                    .size(12.0)
                                                    .strong()
                                                    .color(if active {
                                                        egui::Color32::WHITE
                                                    } else {
                                                        pal.text_secondary
                                                    }),
                                            )
                                            .fill(if active {
                                                pal.accent_indigo
                                            } else {
                                                egui::Color32::TRANSPARENT
                                            })
                                            .stroke(egui::Stroke::NONE)
                                            .rounding(egui::Rounding::same(11.0)),
                                        )
                                        .clicked()
                                    {
                                        self.section = sec;
                                    }
                                }
                            });
                        });

                    let prov_label = if !self.state.settings.api_key.is_empty()
                        || !self.state.settings.provider.needs_api_key()
                    {
                        format!(
                            "{}  ·  Zero CORS",
                            self.state.settings.provider.display_name()
                        )
                    } else {
                        "Configure API Key".to_string()
                    };
                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new(prov_label)
                                    .size(12.3)
                                    .color(pal.text_primary),
                            )
                            .fill(pal.bg_card)
                            .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                            .rounding(egui::Rounding::same(18.0)),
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
                            egui::RichText::new(pname)
                                .strong()
                                .size(13.0)
                                .color(pal.text_primary),
                        );
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if self.section == AppSection::Harness {
                            let ws_fill = if self.show_workspace {
                                pal.accent_indigo
                            } else {
                                pal.bg_card
                            };
                            let ws_fg = if self.show_workspace {
                                egui::Color32::WHITE
                            } else {
                                pal.text_primary
                            };
                            if icon_button(
                                ui,
                                IconKind::Workspace,
                                32.0,
                                ws_fg,
                                ws_fill,
                                pal.border_subtle,
                                "Toggle Workspace IDE",
                            )
                            .clicked()
                            {
                                self.show_workspace = !self.show_workspace;
                            }
                        }

                        // Settings Gear Button
                        if icon_button(
                            ui,
                            IconKind::Gear,
                            32.0,
                            pal.text_primary,
                            pal.bg_card,
                            pal.border_subtle,
                            "Settings",
                        )
                        .clicked()
                        {
                            self.open_settings();
                        }

                        // Cream Light / Obsidian Dark Vector Icon Toggle
                        let theme_icon = if self.state.settings.dark_mode {
                            IconKind::Sun
                        } else {
                            IconKind::Moon
                        };
                        if icon_button(
                            ui,
                            theme_icon,
                            32.0,
                            pal.text_primary,
                            pal.bg_card,
                            pal.border_subtle,
                            "Switch Cream / Obsidian Theme",
                        )
                        .clicked()
                        {
                            self.state.settings.dark_mode = !self.state.settings.dark_mode;
                            self.save();
                        }

                        // Instant FA / EN RTL Language Switch Pill
                        let lang_lbl = if self.state.settings.ui_rtl {
                            "FA"
                        } else {
                            "EN"
                        };
                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new(lang_lbl)
                                        .size(11.5)
                                        .strong()
                                        .color(if self.state.settings.ui_rtl {
                                            egui::Color32::WHITE
                                        } else {
                                            pal.text_secondary
                                        }),
                                )
                                .fill(if self.state.settings.ui_rtl {
                                    pal.accent_indigo
                                } else {
                                    pal.bg_card
                                })
                                .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                                .rounding(egui::Rounding::same(10.0))
                                .min_size(egui::vec2(34.0, 32.0)),
                            )
                            .on_hover_text("Toggle Persian RTL / English UI")
                            .clicked()
                        {
                            self.state.settings.ui_rtl = !self.state.settings.ui_rtl;
                            self.save();
                        }

                        if let Some((ref msg, until)) = self.status_toast {
                            if now_ms() < until {
                                ui.label(
                                    egui::RichText::new(msg).size(11.8).color(pal.accent_ok),
                                );
                            }
                        }
                    });
                });
            });

        if back_clicked {
            self.navigate_back();
        }
    }

    fn render_workspace_panel(&mut self, ctx: &egui::Context) {
        if !self.show_workspace {
            return;
        }
        let pal = self.pal();
        egui::SidePanel::right("right_workspace")
            .resizable(true)
            .default_width(470.0)
            .min_width(315.0)
            .max_width(760.0)
            .frame(
                egui::Frame::none()
                    .fill(pal.bg_sidebar)
                    .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                    .inner_margin(egui::Margin::symmetric(12.0, 12.0)),
            )
            .show(ctx, |ui| {
                // Clean Segmented Tab Bar
                egui::Frame::none()
                    .fill(pal.bg_subtle)
                    .rounding(egui::Rounding::same(12.0))
                    .inner_margin(egui::Margin::same(3.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for (tab, label) in [
                                (IdeTab::Files, "Files"),
                                (IdeTab::MonoMd, "MONO.md"),
                                (IdeTab::Diff, "Diff"),
                                (IdeTab::Terminal, "Terminal"),
                            ] {
                                let active = self.ide_tab == tab;
                                if ui
                                    .add(
                                        egui::Button::new(
                                            egui::RichText::new(label)
                                                .size(12.0)
                                                .strong()
                                                .color(if active {
                                                    pal.text_primary
                                                } else {
                                                    pal.text_muted
                                                }),
                                        )
                                        .fill(if active {
                                            pal.bg_card
                                        } else {
                                            egui::Color32::TRANSPARENT
                                        })
                                        .stroke(egui::Stroke::NONE)
                                        .rounding(egui::Rounding::same(9.0)),
                                    )
                                    .clicked()
                                {
                                    self.ide_tab = tab;
                                }
                            }
                        });
                    });
                ui.add_space(10.0);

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
                    .size(10.8)
                    .monospace()
                    .color(pal.accent_ok),
            );
        }
        ui.add_space(4.0);

        let mut select_file: Option<String> = None;
        let mut del_file: Option<String> = None;
        egui::Frame::none()
            .fill(pal.bg_card)
            .stroke(egui::Stroke::new(1.0, pal.border_subtle))
            .rounding(egui::Rounding::same(12.0))
            .inner_margin(egui::Margin::symmetric(8.0, 6.0))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("ws_file_list")
                    .max_height(120.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let paths: Vec<String> =
                            self.state.active_scope().files.keys().cloned().collect();
                        for p in paths {
                            let is_sel = p == self.active_file;
                            ui.horizontal(|ui| {
                                let txt = egui::RichText::new(&p).monospace().size(12.0).color(
                                    if is_sel {
                                        pal.accent_indigo
                                    } else {
                                        pal.text_primary
                                    },
                                );
                                if ui.selectable_label(is_sel, txt).clicked() {
                                    select_file = Some(p.clone());
                                }
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if icon_button(
                                            ui,
                                            IconKind::Trash,
                                            19.0,
                                            pal.accent_err,
                                            egui::Color32::TRANSPARENT,
                                            egui::Color32::TRANSPARENT,
                                            "Delete file",
                                        )
                                        .clicked()
                                        {
                                            del_file = Some(p.clone());
                                        }
                                    },
                                );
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

        ui.add_space(8.0);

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

            let editor_h = (ui.available_height() - 32.0).max(120.0);
            let mut changed = false;
            egui::Frame::none()
                .fill(pal.bg_card)
                .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                .rounding(egui::Rounding::same(12.0))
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
        ui.label(
            egui::RichText::new(&self.lint_status)
                .size(11.0)
                .monospace()
                .color(if self.lint_is_err {
                    pal.accent_err
                } else {
                    pal.accent_ok
                }),
        );
    }

    fn render_ide_monomd_tab(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal();
        egui::Frame::none()
            .fill(pal.bg_card)
            .stroke(egui::Stroke::new(1.0, pal.border_subtle))
            .rounding(egui::Rounding::same(14.0))
            .inner_margin(egui::Margin::symmetric(12.0, 10.0))
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new("MONO.md — Project Rules")
                        .strong()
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
            });

        ui.add_space(10.0);

        egui::Frame::none()
            .fill(pal.bg_card)
            .stroke(egui::Stroke::new(1.0, pal.border_subtle))
            .rounding(egui::Rounding::same(14.0))
            .inner_margin(egui::Margin::symmetric(12.0, 10.0))
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new("Architecture Memory & Notes")
                        .strong()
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
            });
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
            if ui.small_button("Restore Last Checkpoint").clicked() {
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
                            .fill(pal.bg_card)
                            .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                            .rounding(egui::Rounding::same(12.0))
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
                        ui.add_space(8.0);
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
                .color(pal.text_primary),
        );
        ui.add_space(4.0);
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
        ui.add_space(8.0);
        egui::Frame::none()
            .fill(pal.bg_card)
            .stroke(egui::Stroke::new(1.0, pal.border_subtle))
            .rounding(egui::Rounding::same(12.0))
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
                                .desired_width(f32::INFINITY)
                                .desired_rows(22),
                        );
                    });
            });
    }

    fn render_simple_composer(&mut self, ctx: &egui::Context) {
        let pal = self.pal();
        let mut send_now = false;
        let hint = self.t(
            "Message monoai...",
            "پیام خود را برای چت‌بات مونو بنویسید...",
        );

        egui::TopBottomPanel::bottom("composer_bar")
            .frame(
                egui::Frame::none()
                    .fill(pal.bg_canvas)
                    .inner_margin(egui::Margin::symmetric(36.0, 14.0)),
            )
            .show(ctx, |ui| {
                egui::Frame::none()
                    .fill(pal.bg_card)
                    .stroke(egui::Stroke::new(1.0, pal.border_strong))
                    .rounding(egui::Rounding::same(22.0))
                    .inner_margin(egui::Margin::symmetric(16.0, 12.0))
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

                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(self.t("Thinking", "تفکر"))
                                    .size(11.8)
                                    .color(pal.text_secondary),
                            );
                            if aura_toggle_switch(
                                ui,
                                "simple_thinking",
                                &mut self.state.settings.thinking,
                                pal,
                            ) {
                                self.save();
                            }

                            ui.add_space(10.0);
                            for (key, en, fa) in [
                                ("general", "General", "عمومی"),
                                ("concise", "Concise", "کوتاه"),
                                ("creative", "Creative", "خلاق"),
                                ("tutor", "Tutor", "معلم"),
                            ] {
                                let active = self.state.settings.simple_persona == key;
                                let lbl = self.t(en, fa);
                                if ui
                                    .add(
                                        egui::Button::new(
                                            egui::RichText::new(lbl).size(11.5).color(if active {
                                                egui::Color32::WHITE
                                            } else {
                                                pal.text_secondary
                                            }),
                                        )
                                        .fill(if active {
                                            pal.accent_indigo
                                        } else {
                                            pal.bg_subtle
                                        })
                                        .stroke(egui::Stroke::NONE)
                                        .rounding(egui::Rounding::same(12.0)),
                                    )
                                    .clicked()
                                {
                                    self.state.settings.simple_persona = key.to_string();
                                    self.save();
                                }
                            }

                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if !self.is_running {
                                    if icon_button(
                                        ui,
                                        IconKind::Send,
                                        36.0,
                                        egui::Color32::WHITE,
                                        pal.accent_indigo,
                                        egui::Color32::TRANSPARENT,
                                        "Send (Enter)",
                                    )
                                    .clicked()
                                    {
                                        send_now = true;
                                    }
                                } else {
                                    ui.label(
                                        egui::RichText::new(self.t("Replying...", "در حال پاسخ..."))
                                            .size(12.0)
                                            .strong()
                                            .color(pal.accent_indigo),
                                    );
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

    fn render_simple_center(&mut self, ctx: &egui::Context) {
        let pal = self.pal();
        let mut quick_prompt: Option<String> = None;
        let mut copy_msg: Option<String> = None;

        let title_txt = self.t("How can I help you today?", "چطور می‌تونم کمکت کنم؟");
        let sub_txt = self.t(
            "Clean, fast everyday chatbot — zero coding clutter.",
            "چت‌بات ساده، سریع و خلوت برای گفتگوهای روزمره.",
        );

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
                    ui.vertical_centered(|ui| {
                        ui.add_space(56.0);
                        logo::paint_mono_logo(ui, 62.0, pal.logo_badge_fg, Some(pal.logo_badge_bg));
                        ui.add_space(16.0);
                        ui.label(
                            egui::RichText::new(title_txt)
                                .size(28.0)
                                .strong()
                                .color(pal.text_primary),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new(sub_txt)
                                .size(13.2)
                                .color(pal.text_muted),
                        );
                        ui.add_space(24.0);
                        ui.horizontal_wrapped(|ui| {
                            let chips = [
                                (
                                    self.t("Explain simply", "ساده توضیح بده"),
                                    "Explain quantum entanglement simply with an everyday analogy.",
                                ),
                                (
                                    self.t("Translate & Polish", "ترجمه و ویرایش"),
                                    "Help me translate and polish a short paragraph naturally.",
                                ),
                                (
                                    self.t("Summarize text", "خلاصه‌سازی متن"),
                                    "I will paste an article—please summarize its 5 key takeaways clearly.",
                                ),
                                (
                                    self.t("Brainstorm ideas", "ایده‌پردازی"),
                                    "Give me 5 fresh, practical project ideas I can build this weekend.",
                                ),
                            ];
                            for (lbl, pr) in chips {
                                if ui
                                    .add(
                                        egui::Button::new(
                                            egui::RichText::new(lbl)
                                                .size(12.5)
                                                .color(pal.text_primary),
                                        )
                                        .fill(pal.bg_card)
                                        .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                                        .rounding(egui::Rounding::same(18.0)),
                                    )
                                    .clicked()
                                {
                                    quick_prompt = Some(pr.to_string());
                                }
                            }
                        });
                    });
                } else {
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
                                                .rounding(egui::Rounding::same(18.0))
                                                .inner_margin(egui::Margin::symmetric(15.0, 10.0))
                                                .show(ui, |ui| {
                                                    ui.set_max_width(
                                                        (ui.available_width() * 0.78).max(200.0),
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
                                    egui::Frame::none()
                                        .fill(pal.bg_card)
                                        .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                                        .rounding(egui::Rounding::same(18.0))
                                        .inner_margin(egui::Margin::symmetric(16.0, 13.0))
                                        .show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                logo::paint_mono_logo(
                                                    ui,
                                                    18.0,
                                                    pal.text_primary,
                                                    None,
                                                );
                                                ui.label(
                                                    egui::RichText::new("monoai")
                                                        .strong()
                                                        .size(13.5)
                                                        .color(pal.text_primary),
                                                );
                                                ui.with_layout(
                                                    egui::Layout::right_to_left(
                                                        egui::Align::Center,
                                                    ),
                                                    |ui| {
                                                        if icon_button(
                                                            ui,
                                                            IconKind::Copy,
                                                            24.0,
                                                            pal.text_secondary,
                                                            pal.bg_subtle,
                                                            egui::Color32::TRANSPARENT,
                                                            "Copy reply",
                                                        )
                                                        .clicked()
                                                        {
                                                            copy_msg = Some(msg.content.clone());
                                                        }
                                                    },
                                                );
                                            });

                                            if !msg.thought.trim().is_empty() {
                                                ui.add_space(5.0);
                                                egui::CollapsingHeader::new("Thought process")
                                                    .id_salt(format!("simple_thought_{}", idx))
                                                    .show(ui, |ui| {
                                                        let disp = persian::format_display_text(
                                                            &msg.thought,
                                                        );
                                                        ui.label(
                                                            egui::RichText::new(disp)
                                                                .size(12.2)
                                                                .color(pal.text_secondary),
                                                        );
                                                    });
                                            }

                                            ui.add_space(6.0);
                                            render_message_body(
                                                ui,
                                                &msg.content,
                                                pal,
                                                &mut copy_msg,
                                            );
                                        });
                                }
                                ui.add_space(10.0);
                            }

                            if self.is_running {
                                egui::Frame::none()
                                    .fill(pal.bg_card)
                                    .stroke(egui::Stroke::new(1.0, pal.accent_indigo))
                                    .rounding(egui::Rounding::same(16.0))
                                    .inner_margin(egui::Margin::symmetric(14.0, 10.0))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            aura_flow_ring(ui, 0.5, true, "AI", "Chat", pal);
                                            ui.add_space(10.0);
                                            ui.label(
                                                egui::RichText::new(&self.running_label)
                                                    .strong()
                                                    .size(14.0)
                                                    .color(pal.accent_indigo),
                                            );
                                        });
                                    });
                            }
                        });
                }
            });

        if let Some(p) = quick_prompt {
            self.start_simple_send(p, ctx);
        }
        if let Some(txt) = copy_msg {
            ctx.copy_text(txt);
            self.toast("Copied");
        }
    }

    fn render_composer(&mut self, ctx: &egui::Context) {
        let pal = self.pal();
        let mut send_now = false;
        let hint = self.t(
            "Ask monoai to plan, build, patch, or type /plan, /review, /fix, /init...",
            "از مونو بخواه کد بزنه، بررسی کنه یا /plan و /fix رو تایپ کن...",
        );

        egui::TopBottomPanel::bottom("composer_bar")
            .frame(
                egui::Frame::none()
                    .fill(pal.bg_canvas)
                    .inner_margin(egui::Margin::symmetric(20.0, 12.0)),
            )
            .show(ctx, |ui| {
                egui::Frame::none()
                    .fill(pal.bg_card)
                    .stroke(egui::Stroke::new(1.0, pal.border_strong))
                    .rounding(egui::Rounding::same(20.0))
                    .inner_margin(egui::Margin::symmetric(14.0, 11.0))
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

                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            for m in [
                                HarnessMode::Agent,
                                HarnessMode::Plan,
                                HarnessMode::Review,
                                HarnessMode::Chat,
                            ] {
                                let active = self.state.settings.harness_mode == m;
                                let btn = egui::Button::new(
                                    egui::RichText::new(m.label()).size(12.0).color(if active {
                                        egui::Color32::WHITE
                                    } else {
                                        pal.text_secondary
                                    }),
                                )
                                .fill(if active {
                                    pal.accent_indigo
                                } else {
                                    pal.bg_subtle
                                })
                                .stroke(egui::Stroke::NONE)
                                .rounding(egui::Rounding::same(10.0));
                                if ui.add(btn).clicked() {
                                    self.state.settings.harness_mode = m;
                                    self.save();
                                }
                            }

                            ui.add_space(6.0);
                            ui.label(egui::RichText::new("Auto-Run").size(11.5).color(pal.text_secondary));
                            if aura_toggle_switch(ui, "comp_autorun", &mut self.state.settings.auto_run, pal) {
                                self.save();
                            }

                            ui.add_space(4.0);
                            ui.label(egui::RichText::new("Thinking").size(11.5).color(pal.text_secondary));
                            if aura_toggle_switch(ui, "comp_thinking", &mut self.state.settings.thinking, pal) {
                                self.save();
                            }

                            let mut effort_changed = false;
                            egui::ComboBox::from_id_salt("effort_combo")
                                .width(88.0)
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
                                if !self.is_running {
                                    if icon_button(
                                        ui,
                                        IconKind::Send,
                                        34.0,
                                        egui::Color32::WHITE,
                                        pal.accent_indigo,
                                        egui::Color32::TRANSPARENT,
                                        "Send (Enter)",
                                    )
                                    .clicked()
                                    {
                                        send_now = true;
                                    }
                                } else {
                                    ui.label(
                                        egui::RichText::new("Working...")
                                            .size(12.0)
                                            .strong()
                                            .color(pal.accent_indigo),
                                    );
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
        let pal = self.pal();
        let mut quick_prompt: Option<String> = None;
        let mut restore_cp: Option<String> = None;
        let mut open_proj_chat: Option<String> = None;
        let mut del_proj_chat: Option<String> = None;
        let mut select_space_proj: Option<String> = None;
        let mut copy_msg: Option<String> = None;
        let mut execute_plan_txt: Option<String> = None;
        let mut autofix_review_txt: Option<String> = None;
        let mut approval_choice: Option<bool> = None;

        let greet_default = self.t("Good day, monoai.", "روز بخیر، مونو.");
        let spaces_title = self.t("Smart Spaces", "پروژه‌های هوشمند");

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(pal.bg_canvas)
                    .inner_margin(egui::Margin::symmetric(22.0, 14.0)),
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
                    egui::ScrollArea::vertical()
                        .id_salt("welcome_scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.add_space(12.0);
                            let heading = if let Some(ref pid) = self.state.active_project_id {
                                self.state
                                    .projects
                                    .iter()
                                    .find(|p| &p.id == pid)
                                    .map(|p| persian::format_display_text(&p.name))
                                    .unwrap_or_else(|| greet_default.clone())
                            } else {
                                greet_default.clone()
                            };
                            let file_count = self.state.active_scope().files.len();
                            let api_ready = !self.state.settings.api_key.is_empty()
                                || !self.state.settings.provider.needs_api_key();
                            let flow_pct: f32 = if api_ready { 0.92 } else { 0.45 };
                            let flow_text = if api_ready { "92%" } else { "45%" };
                            let flow_sub = if api_ready { "Flow Ready" } else { "Set Key" };

                            ui.vertical_centered(|ui| {
                                ui.label(
                                    egui::RichText::new(heading)
                                        .size(26.0)
                                        .strong()
                                        .color(pal.text_primary),
                                );
                                ui.add_space(3.0);
                                ui.label(
                                    egui::RichText::new(format!(
                                        "{}  ·  {} files  ·  Native Rust (Zero CORS)",
                                        self.state.settings.provider.display_name(),
                                        file_count
                                    ))
                                    .size(12.8)
                                    .color(pal.text_muted),
                                );
                            });

                            ui.add_space(16.0);

                            // Aura-style Hero Card with Circular Flow Gauge Ring + Mood Preset Pills
                            egui::Frame::none()
                                .fill(pal.bg_card)
                                .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                                .rounding(egui::Rounding::same(20.0))
                                .inner_margin(egui::Margin::symmetric(20.0, 18.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            egui::RichText::new("Current Flow")
                                                .strong()
                                                .size(14.5)
                                                .color(pal.text_primary),
                                        );
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "{}  ·  {}",
                                                        self.state.settings.harness_mode.label(),
                                                        self.state.settings.effort.label()
                                                    ))
                                                    .size(12.0)
                                                    .color(pal.accent_indigo),
                                                );
                                            },
                                        );
                                    });
                                    ui.add_space(8.0);
                                    ui.vertical_centered(|ui| {
                                        aura_flow_ring(
                                            ui,
                                            flow_pct,
                                            false,
                                            flow_text,
                                            flow_sub,
                                            pal,
                                        );
                                    });
                                    ui.add_space(12.0);
                                    ui.horizontal_wrapped(|ui| {
                                        let chips = [
                                            ("Deep Build", "Create a clean, modular, production-grade implementation in the workspace with full error handling."),
                                            ("Plan First", "/plan Analyze the current workspace and design a clean implementation blueprint."),
                                            ("Strict Audit", "/review Audit all workspace files for bugs, edge cases, and UX improvements."),
                                            ("Auto-Fix", "/fix Inspect workspace files and fix any syntax or logic errors."),
                                            ("Init MONO.md", "/init"),
                                        ];
                                        for (label, prompt) in chips {
                                            if ui
                                                .add(
                                                    egui::Button::new(
                                                        egui::RichText::new(label)
                                                            .size(12.2)
                                                            .color(pal.text_primary),
                                                    )
                                                    .fill(pal.bg_subtle)
                                                    .stroke(egui::Stroke::new(
                                                        1.0,
                                                        pal.border_subtle,
                                                    ))
                                                    .rounding(egui::Rounding::same(16.0)),
                                                )
                                                .clicked()
                                            {
                                                quick_prompt = Some(prompt.to_string());
                                            }
                                        }
                                    });
                                });

                            // Aura-style 2-Column Smart Spaces Cards
                            if !self.state.projects.is_empty() {
                                ui.add_space(16.0);
                                ui.label(
                                    egui::RichText::new(&spaces_title)
                                        .size(14.0)
                                        .strong()
                                        .color(pal.text_primary),
                                );
                                ui.add_space(8.0);
                                let projs: Vec<(String, String, usize, bool)> = self
                                    .state
                                    .projects
                                    .iter()
                                    .take(4)
                                    .map(|p| {
                                        (
                                            p.id.clone(),
                                            p.name.clone(),
                                            p.files.len(),
                                            self.state.active_project_id.as_deref()
                                                == Some(p.id.as_str()),
                                        )
                                    })
                                    .collect();

                                egui::Grid::new("smart_spaces_grid")
                                    .num_columns(2)
                                    .spacing([12.0, 12.0])
                                    .show(ui, |ui| {
                                        for (idx, (pid, pname, fcnt, is_act)) in
                                            projs.iter().enumerate()
                                        {
                                            egui::Frame::none()
                                                .fill(pal.bg_card)
                                                .stroke(egui::Stroke::new(
                                                    1.0,
                                                    if *is_act {
                                                        pal.accent_indigo
                                                    } else {
                                                        pal.border_subtle
                                                    },
                                                ))
                                                .rounding(egui::Rounding::same(16.0))
                                                .inner_margin(egui::Margin::symmetric(14.0, 12.0))
                                                .show(ui, |ui| {
                                                    ui.set_min_width(210.0);
                                                    ui.horizontal(|ui| {
                                                        let disp =
                                                            persian::format_display_text(pname);
                                                        ui.label(
                                                            egui::RichText::new(disp)
                                                                .strong()
                                                                .size(13.5)
                                                                .color(pal.text_primary),
                                                        );
                                                        ui.with_layout(
                                                            egui::Layout::right_to_left(
                                                                egui::Align::Center,
                                                            ),
                                                            |ui| {
                                                                let mut active_toggle = *is_act;
                                                                if aura_toggle_switch(
                                                                    ui,
                                                                    &format!("space_{}", pid),
                                                                    &mut active_toggle,
                                                                    pal,
                                                                ) {
                                                                    select_space_proj = Some(
                                                                        if active_toggle {
                                                                            pid.clone()
                                                                        } else {
                                                                            String::new()
                                                                        },
                                                                    );
                                                                }
                                                            },
                                                        );
                                                    });
                                                    ui.add_space(4.0);
                                                    ui.label(
                                                        egui::RichText::new(format!(
                                                            "{}  ·  {} files",
                                                            if *is_act { "Active" } else { "Idle" },
                                                            fcnt
                                                        ))
                                                        .size(11.5)
                                                        .color(if *is_act {
                                                            pal.accent_indigo
                                                        } else {
                                                            pal.text_muted
                                                        }),
                                                    );
                                                });
                                            if idx % 2 == 1 {
                                                ui.end_row();
                                            }
                                        }
                                    });
                            }

                            // Project chats when inside a project
                            if let Some(ref pid) = self.state.active_project_id {
                                let p_chats: Vec<(String, String, usize)> = self
                                    .state
                                    .chats
                                    .iter()
                                    .filter(|c| c.project_id.as_deref() == Some(pid.as_str()))
                                    .map(|c| (c.id.clone(), c.title.clone(), c.messages.len()))
                                    .collect();
                                if !p_chats.is_empty() {
                                    ui.add_space(16.0);
                                    ui.label(
                                        egui::RichText::new("PROJECT CHATS")
                                            .size(11.0)
                                            .strong()
                                            .color(pal.text_muted),
                                    );
                                    ui.add_space(6.0);
                                    for (cid, title, cnt) in p_chats {
                                        egui::Frame::none()
                                            .fill(pal.bg_card)
                                            .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                                            .rounding(egui::Rounding::same(14.0))
                                            .inner_margin(egui::Margin::symmetric(12.0, 9.0))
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
                                                        egui::Layout::right_to_left(
                                                            egui::Align::Center,
                                                        ),
                                                        |ui| {
                                                            if icon_button(
                                                                ui,
                                                                IconKind::Trash,
                                                                20.0,
                                                                pal.accent_err,
                                                                egui::Color32::TRANSPARENT,
                                                                egui::Color32::TRANSPARENT,
                                                                "Delete Chat",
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
                                                                .size(11.5)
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
                        });
                    if let Some(pid) = select_space_proj {
                        self.state.active_project_id = if pid.is_empty() { None } else { Some(pid) };
                        self.state.active_chat_id = None;
                        self.ensure_active_file();
                        self.save();
                    }
                    if let Some(p) = quick_prompt {
                        self.start_send(p, ctx);
                    }
                    if let Some(cid) = open_proj_chat {
                        self.state.active_chat_id = Some(cid);
                        self.save();
                    }
                    if let Some(cid) = del_proj_chat {
                        self.state.delete_chat(&cid);
                        self.save();
                    }
                    return;
                }

                // Active Chat Feed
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
                                            .rounding(egui::Rounding::same(18.0))
                                            .inner_margin(egui::Margin::symmetric(15.0, 10.0))
                                            .show(ui, |ui| {
                                                ui.set_max_width(
                                                    (ui.available_width() * 0.80).max(200.0),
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
                                egui::Frame::none()
                                    .fill(pal.bg_card)
                                    .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                                    .rounding(egui::Rounding::same(18.0))
                                    .inner_margin(egui::Margin::symmetric(16.0, 13.0))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            logo::paint_mono_logo(ui, 18.0, pal.text_primary, None);
                                            ui.label(
                                                egui::RichText::new("monoai")
                                                    .strong()
                                                    .size(13.5)
                                                    .color(pal.text_primary),
                                            );
                                            ui.label(
                                                egui::RichText::new(msg.mode.label())
                                                    .monospace()
                                                    .size(10.5)
                                                    .color(pal.accent_indigo),
                                            );
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    if icon_button(
                                                        ui,
                                                        IconKind::Copy,
                                                        24.0,
                                                        pal.text_secondary,
                                                        pal.bg_subtle,
                                                        egui::Color32::TRANSPARENT,
                                                        "Copy full response",
                                                    )
                                                    .clicked()
                                                    {
                                                        copy_msg = Some(msg.content.clone());
                                                    }
                                                    if let Some(ref cp_id) = msg.checkpoint_id {
                                                        if ui
                                                            .small_button("Restore Checkpoint")
                                                            .clicked()
                                                        {
                                                            restore_cp = Some(cp_id.clone());
                                                        }
                                                    }
                                                },
                                            );
                                        });

                                        if !msg.thought.trim().is_empty() {
                                            ui.add_space(5.0);
                                            egui::CollapsingHeader::new("Reasoning & Plan")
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
                                        }

                                        for (ti, tr) in msg.tool_runs.iter().enumerate() {
                                            render_tool_card(
                                                ui,
                                                tr,
                                                format!("tool_{}_{}", idx, ti),
                                                pal,
                                            );
                                        }

                                        ui.add_space(6.0);
                                        render_message_body(ui, &msg.content, pal, &mut copy_msg);

                                        if msg.mode == HarnessMode::Plan && !msg.content.is_empty()
                                        {
                                            ui.add_space(6.0);
                                            if ui
                                                .add(
                                                    egui::Button::new(
                                                        egui::RichText::new(
                                                            "Approve & Execute Plan",
                                                        )
                                                        .color(egui::Color32::WHITE),
                                                    )
                                                    .fill(pal.accent_indigo)
                                                    .rounding(egui::Rounding::same(11.0)),
                                                )
                                                .clicked()
                                            {
                                                execute_plan_txt =
                                                    Some(format!("{}\n{}", msg.thought, msg.content));
                                            }
                                        } else if msg.mode == HarnessMode::Review
                                            && !msg.content.is_empty()
                                        {
                                            ui.add_space(6.0);
                                            if ui
                                                .add(
                                                    egui::Button::new(
                                                        egui::RichText::new(
                                                            "Auto-Fix Review Findings",
                                                        )
                                                        .color(egui::Color32::WHITE),
                                                    )
                                                    .fill(pal.accent_indigo)
                                                    .rounding(egui::Rounding::same(11.0)),
                                                )
                                                .clicked()
                                            {
                                                autofix_review_txt = Some(msg.content.clone());
                                            }
                                        }
                                    });
                            }
                            ui.add_space(10.0);
                        }

                        if self.is_running {
                            egui::Frame::none()
                                .fill(pal.bg_card)
                                .stroke(egui::Stroke::new(1.0, pal.accent_indigo))
                                .rounding(egui::Rounding::same(16.0))
                                .inner_margin(egui::Margin::symmetric(14.0, 12.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        aura_flow_ring(ui, 0.5, true, "AI", "Working", pal);
                                        ui.add_space(10.0);
                                        ui.vertical(|ui| {
                                            ui.label(
                                                egui::RichText::new(&self.running_label)
                                                    .strong()
                                                    .size(14.0)
                                                    .color(pal.accent_indigo),
                                            );
                                            for (ti, tr) in self.live_tools.iter().enumerate() {
                                                render_tool_card(
                                                    ui,
                                                    tr,
                                                    format!("live_tool_{}", ti),
                                                    pal,
                                                );
                                            }
                                        });
                                    });
                                });

                            if let Some(ref pend) = self.pending_approval {
                                ui.add_space(8.0);
                                egui::Frame::none()
                                    .fill(pal.bg_card)
                                    .stroke(egui::Stroke::new(1.5, pal.accent_warn))
                                    .rounding(egui::Rounding::same(14.0))
                                    .inner_margin(egui::Margin::symmetric(14.0, 10.0))
                                    .show(ui, |ui| {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "Permission required: {} on {}",
                                                pend.tool_name, pend.target
                                            ))
                                            .strong()
                                            .color(pal.accent_warn),
                                        );
                                        ui.label(
                                            egui::RichText::new(&pend.preview)
                                                .monospace()
                                                .size(11.5),
                                        );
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

    fn render_modals(&mut self, ctx: &egui::Context) {
        let pal = self.pal();

        // 1. Settings Modal (Aura Screen 2 style: Stepper + Sliders + Active Plugins Toggles)
        if self.show_settings {
            let mut close_win = false;
            let mut save_win = false;
            let mut fetch_click = false;

            egui::Window::new("Settings  ·  Mono Core")
                .collapsible(false)
                .resizable(true)
                .default_width(530.0)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("settings_modal_scroll")
                        .max_height(560.0)
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new("Provider (Native Rust TLS — Zero CORS)")
                                    .strong()
                                    .size(12.5)
                                    .color(pal.text_primary),
                            );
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
                                            self.settings_draft_url =
                                                p.default_base_url().to_string();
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
                                if let Some(det) = detect_provider_from_key(&self.settings_draft_key)
                                {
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

                            ui.add_space(8.0);
                            if ui
                                .add_enabled(
                                    !self.fetching_models,
                                    egui::Button::new(
                                        egui::RichText::new(
                                            "Fetch Available Models & Test Connection",
                                        )
                                        .color(egui::Color32::WHITE),
                                    )
                                    .fill(pal.accent_indigo)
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
                                ui.label(
                                    egui::RichText::new(&self.models_status)
                                        .size(12.0)
                                        .color(col),
                                );
                            }

                            if !self.fetched_models.is_empty() {
                                egui::ScrollArea::vertical()
                                    .id_salt("fetched_models_scroll")
                                    .max_height(105.0)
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

                            ui.add_space(10.0);
                            ui.separator();
                            ui.add_space(8.0);

                            // Aura-style Controls Card (Temperature Slider + Max Steps Stepper)
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new("Temperature")
                                        .strong()
                                        .color(pal.text_primary),
                                );
                                ui.add(
                                    egui::Slider::new(&mut self.settings_draft_temp, 0.0..=1.2)
                                        .step_by(0.1),
                                );
                            });
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new("Max Agent Steps")
                                        .strong()
                                        .color(pal.text_primary),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        aura_stepper(
                                            ui,
                                            &mut self.settings_draft_steps,
                                            1,
                                            15,
                                            " steps",
                                            pal,
                                        );
                                    },
                                );
                            });

                            ui.add_space(10.0);
                            ui.separator();
                            ui.add_space(6.0);

                            // Active Plugins & Preferences (Aura Active Devices Toggle List!)
                            ui.label(
                                egui::RichText::new("Active Plugins & Preferences")
                                    .strong()
                                    .size(13.0)
                                    .color(pal.text_primary),
                            );
                            ui.add_space(6.0);

                            let mut changed_pref = false;
                            let toggle_rows: [(&str, &str); 5] = [
                                ("Clean Architecture Enforcer", "p_arch"),
                                ("Security & Bug Guard", "p_sec"),
                                ("Persian / English Bilingual", "p_bi"),
                                ("Math & Algorithm Rigor", "p_math"),
                                ("Persian RTL Interface", "p_rtl"),
                            ];
                            for (idx, (label, id_s)) in toggle_rows.iter().enumerate() {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(*label)
                                            .size(12.8)
                                            .color(pal.text_secondary),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            let target = match idx {
                                                0 => &mut self.state.settings.strict_arch_plugin,
                                                1 => &mut self.state.settings.security_plugin,
                                                2 => &mut self.state.settings.bilingual_plugin,
                                                3 => &mut self.state.settings.math_plugin,
                                                _ => &mut self.state.settings.ui_rtl,
                                            };
                                            if aura_toggle_switch(ui, id_s, target, pal) {
                                                changed_pref = true;
                                            }
                                        },
                                    );
                                });
                                ui.add_space(4.0);
                            }
                            if changed_pref {
                                self.save();
                            }
                        });

                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() {
                            close_win = true;
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(
                                    egui::Button::new(
                                        egui::RichText::new("Save Settings")
                                            .strong()
                                            .color(egui::Color32::WHITE),
                                    )
                                    .fill(pal.accent_indigo)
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
                    ui.add(
                        egui::TextEdit::singleline(&mut self.proj_name_buf)
                            .desired_width(f32::INFINITY),
                    );
                    ui.label("Description:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.proj_desc_buf)
                            .desired_width(f32::INFINITY),
                    );
                    ui.label("MONO.md Rules:");
                    ui.add(
                        egui::TextEdit::multiline(&mut self.proj_instr_buf)
                            .desired_rows(4)
                            .desired_width(f32::INFINITY),
                    );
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

        if let Some(cid) = self.rename_chat_id.clone() {
            let mut close = false;
            let mut save = false;
            egui::Window::new("Rename Chat")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.rename_chat_buf).desired_width(300.0),
                    );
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

        if self.new_file_modal {
            let mut close = false;
            let mut create = false;
            egui::Window::new("New Workspace File")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.new_file_buf).desired_width(300.0),
                    );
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
                    self.state
                        .active_scope_mut()
                        .files
                        .entry(p.clone())
                        .or_default();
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

fn render_tool_card(ui: &mut egui::Ui, tr: &ToolRunRecord, id_salt: String, pal: Palette) {
    let border = match tr.status.as_str() {
        "ok" => pal.accent_ok,
        "err" | "denied" => pal.accent_err,
        _ => pal.border_subtle,
    };
    egui::Frame::none()
        .fill(pal.bg_subtle)
        .stroke(egui::Stroke::new(1.0, border))
        .rounding(egui::Rounding::same(11.0))
        .inner_margin(egui::Margin::symmetric(10.0, 7.0))
        .show(ui, |ui| {
            let header = format!(
                "[{}] {}  —  {}",
                tr.name.to_uppercase(),
                tr.target,
                tr.status_label
            );
            egui::CollapsingHeader::new(
                egui::RichText::new(header)
                    .monospace()
                    .size(11.5)
                    .color(pal.text_primary),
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
    ui.add_space(4.0);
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
        self.handle_escape(ctx);
        if self.applied_dark != Some(self.state.settings.dark_mode) {
            apply_theme(ctx, self.state.settings.dark_mode);
            self.applied_dark = Some(self.state.settings.dark_mode);
        }
        self.render_top_bar(ctx);
        if self.show_sidebar {
            self.render_sidebar(ctx);
        }
        if self.section == AppSection::SimpleChat {
            self.render_simple_composer(ctx);
            self.render_simple_center(ctx);
        } else {
            self.render_workspace_panel(ctx);
            self.render_composer(ctx);
            self.render_center_chat(ctx);
        }
        self.render_modals(ctx);
    }
}

fn main() -> eframe::Result<()> {
    let icon = logo::build_window_icon();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1380.0, 860.0])
            .with_min_inner_size([860.0, 560.0])
            .with_icon(std::sync::Arc::new(icon))
            .with_title("monoai — Rust Code Harness"),
        ..Default::default()
    };
    eframe::run_native(
        "monoai",
        options,
        Box::new(|cc| Ok(Box::new(MonoDesktopApp::new(cc)))),
    )
}
