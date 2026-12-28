use crate::persian::{self, MessageSegment};
use eframe::egui;
use std::f32::consts::TAU;

#[derive(Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub bg_canvas: egui::Color32,
    pub bg_sidebar: egui::Color32,
    pub bg_card: egui::Color32,
    pub bg_strong: egui::Color32,
    pub bg_subtle: egui::Color32,
    pub bg_active: egui::Color32,
    pub bg_code: egui::Color32,
    pub bg_user_bubble: egui::Color32,
    pub text_user_bubble: egui::Color32,
    pub border_subtle: egui::Color32,
    pub border_strong: egui::Color32,
    pub text_primary: egui::Color32,
    pub text_secondary: egui::Color32,
    pub text_muted: egui::Color32,
    pub accent: egui::Color32,
    pub accent_fg: egui::Color32,
    pub accent_ok: egui::Color32,
    pub accent_warn: egui::Color32,
    pub accent_err: egui::Color32,
}

impl Palette {
    pub fn from_dark(dark: bool) -> Self {
        if dark {
            // Exact monoai.html Burnt Black & Titanium Gray Glassmorphism palette
            Self {
                dark: true,
                bg_canvas: egui::Color32::from_rgb(5, 5, 6),          // #050506
                bg_sidebar: egui::Color32::from_rgb(11, 11, 14),      // #0b0b0e
                bg_card: egui::Color32::from_rgb(20, 20, 24),         // rgba(22,22,27,0.72) over #050506
                bg_strong: egui::Color32::from_rgb(26, 26, 31),       // rgba(28,28,34,0.90) composer/modals
                bg_subtle: egui::Color32::from_rgb(20, 20, 24),       // subtle pill/chip
                bg_active: egui::Color32::from_rgb(36, 36, 42),       // rgba(255,255,255,0.11)
                bg_code: egui::Color32::from_rgb(9, 9, 12),           // #09090c
                bg_user_bubble: egui::Color32::from_rgb(32, 32, 38),  // rgba(34,34,40,0.88)
                text_user_bubble: egui::Color32::from_rgb(236, 236, 239),
                border_subtle: egui::Color32::from_rgb(30, 30, 35),   // rgba(255,255,255,0.08)
                border_strong: egui::Color32::from_rgb(52, 52, 59),   // rgba(255,255,255,0.17)
                text_primary: egui::Color32::from_rgb(236, 236, 239), // #ececef
                text_secondary: egui::Color32::from_rgb(161, 161, 170), // #a1a1aa
                text_muted: egui::Color32::from_rgb(113, 113, 122),   // #71717a
                accent: egui::Color32::from_rgb(228, 228, 231),       // #e4e4e7
                accent_fg: egui::Color32::from_rgb(9, 9, 11),         // #09090b
                accent_ok: egui::Color32::from_rgb(74, 222, 128),     // #4ade80
                accent_warn: egui::Color32::from_rgb(251, 191, 36),   // #fbbf24
                accent_err: egui::Color32::from_rgb(248, 113, 113),   // #f87171
            }
        } else {
            // Optional Minimal Light Monochrome palette
            Self {
                dark: false,
                bg_canvas: egui::Color32::from_rgb(245, 245, 247),
                bg_sidebar: egui::Color32::from_rgb(238, 238, 242),
                bg_card: egui::Color32::from_rgb(255, 255, 255),
                bg_strong: egui::Color32::from_rgb(255, 255, 255),
                bg_subtle: egui::Color32::from_rgb(232, 232, 238),
                bg_active: egui::Color32::from_rgb(220, 220, 228),
                bg_code: egui::Color32::from_rgb(15, 15, 18),
                bg_user_bubble: egui::Color32::from_rgb(24, 24, 28),
                text_user_bubble: egui::Color32::from_rgb(244, 244, 246),
                border_subtle: egui::Color32::from_rgb(218, 218, 226),
                border_strong: egui::Color32::from_rgb(188, 188, 198),
                text_primary: egui::Color32::from_rgb(18, 18, 22),
                text_secondary: egui::Color32::from_rgb(82, 82, 91),
                text_muted: egui::Color32::from_rgb(120, 120, 132),
                accent: egui::Color32::from_rgb(24, 24, 28),
                accent_fg: egui::Color32::from_rgb(250, 250, 250),
                accent_ok: egui::Color32::from_rgb(22, 163, 74),
                accent_warn: egui::Color32::from_rgb(217, 119, 6),
                accent_err: egui::Color32::from_rgb(220, 38, 38),
            }
        }
    }
}

#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IconKind {
    Menu,
    Back,
    Plus,
    Search,
    Folder,
    Book,
    Code,
    Chat,
    Plugins,
    Star,
    StarFilled,
    Edit,
    Trash,
    Sun,
    Moon,
    Send,
    Copy,
    Gear,
    Workspace,
    Bookmark,
}

fn lerp_color(a: egui::Color32, b: egui::Color32, t: f32) -> egui::Color32 {
    let t = t.clamp(0.0, 1.0);
    egui::Color32::from_rgba_unmultiplied(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t) as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t) as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t) as u8,
        (a.a() as f32 + (b.a() as f32 - a.a() as f32) * t) as u8,
    )
}

pub fn paint_icon_at(painter: &egui::Painter, rect: egui::Rect, kind: IconKind, color: egui::Color32) {
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.5;
    let st = egui::Stroke::new((s * 0.21).max(1.35), color);

    match kind {
        IconKind::Menu => {
            for dy in [-0.55, 0.0, 0.55] {
                painter.line_segment(
                    [egui::pos2(c.x - s * 0.72, c.y + dy * s), egui::pos2(c.x + s * 0.72, c.y + dy * s)],
                    st,
                );
            }
        }
        IconKind::Back => {
            painter.line_segment([egui::pos2(c.x - s * 0.65, c.y), egui::pos2(c.x + s * 0.68, c.y)], st);
            painter.line_segment([egui::pos2(c.x - s * 0.12, c.y - s * 0.55), egui::pos2(c.x - s * 0.68, c.y)], st);
            painter.line_segment([egui::pos2(c.x - s * 0.12, c.y + s * 0.55), egui::pos2(c.x - s * 0.68, c.y)], st);
        }
        IconKind::Plus => {
            painter.line_segment([egui::pos2(c.x - s * 0.65, c.y), egui::pos2(c.x + s * 0.65, c.y)], st);
            painter.line_segment([egui::pos2(c.x, c.y - s * 0.65), egui::pos2(c.x, c.y + s * 0.65)], st);
        }
        IconKind::Search => {
            let center = egui::pos2(c.x - s * 0.12, c.y - s * 0.12);
            painter.circle_stroke(center, s * 0.48, st);
            painter.line_segment(
                [egui::pos2(c.x + s * 0.25, c.y + s * 0.25), egui::pos2(c.x + s * 0.72, c.y + s * 0.72)],
                st,
            );
        }
        IconKind::Folder => {
            let body = egui::Rect::from_min_max(
                egui::pos2(c.x - s * 0.72, c.y - s * 0.42),
                egui::pos2(c.x + s * 0.72, c.y + s * 0.58),
            );
            painter.rect_stroke(body, egui::Rounding::same(2.0), st);
            painter.line_segment(
                [egui::pos2(c.x - s * 0.72, c.y - s * 0.42), egui::pos2(c.x - s * 0.52, c.y - s * 0.62)],
                st,
            );
            painter.line_segment(
                [egui::pos2(c.x - s * 0.52, c.y - s * 0.62), egui::pos2(c.x - s * 0.05, c.y - s * 0.62)],
                st,
            );
        }
        IconKind::Book | IconKind::Bookmark => {
            let r = egui::Rect::from_min_max(
                egui::pos2(c.x - s * 0.55, c.y - s * 0.65),
                egui::pos2(c.x + s * 0.55, c.y + s * 0.65),
            );
            painter.rect_stroke(r, egui::Rounding::same(2.0), st);
            painter.line_segment(
                [egui::pos2(c.x - s * 0.25, c.y - s * 0.22), egui::pos2(c.x + s * 0.25, c.y - s * 0.22)],
                st,
            );
            painter.line_segment(
                [egui::pos2(c.x - s * 0.25, c.y + s * 0.16), egui::pos2(c.x + s * 0.25, c.y + s * 0.16)],
                st,
            );
        }
        IconKind::Code => {
            painter.line_segment([egui::pos2(c.x - s * 0.26, c.y - s * 0.46), egui::pos2(c.x - s * 0.70, c.y)], st);
            painter.line_segment([egui::pos2(c.x - s * 0.70, c.y), egui::pos2(c.x - s * 0.26, c.y + s * 0.46)], st);
            painter.line_segment([egui::pos2(c.x + s * 0.26, c.y - s * 0.46), egui::pos2(c.x + s * 0.70, c.y)], st);
            painter.line_segment([egui::pos2(c.x + s * 0.70, c.y), egui::pos2(c.x + s * 0.26, c.y + s * 0.46)], st);
        }
        IconKind::Chat => {
            let r = egui::Rect::from_min_max(
                egui::pos2(c.x - s * 0.68, c.y - s * 0.55),
                egui::pos2(c.x + s * 0.68, c.y + s * 0.35),
            );
            painter.rect_stroke(r, egui::Rounding::same(3.0), st);
            painter.line_segment([egui::pos2(c.x - s * 0.32, c.y + s * 0.35), egui::pos2(c.x - s * 0.55, c.y + s * 0.65)], st);
        }
        IconKind::Plugins => {
            let r = egui::Rect::from_center_size(c, egui::vec2(s * 0.92, s * 0.72));
            painter.rect_stroke(r, egui::Rounding::same(3.0), st);
            painter.line_segment([egui::pos2(c.x - s * 0.24, c.y - s * 0.68), egui::pos2(c.x - s * 0.24, c.y - s * 0.36)], st);
            painter.line_segment([egui::pos2(c.x + s * 0.24, c.y - s * 0.68), egui::pos2(c.x + s * 0.24, c.y - s * 0.36)], st);
            painter.line_segment([egui::pos2(c.x, c.y + s * 0.36), egui::pos2(c.x, c.y + s * 0.72)], st);
        }
        IconKind::Star | IconKind::StarFilled => {
            let mut pts = Vec::with_capacity(10);
            for i in 0..10 {
                let ang = -std::f32::consts::FRAC_PI_2 + (i as f32) * (TAU / 10.0);
                let r = if i % 2 == 0 { s * 0.78 } else { s * 0.34 };
                pts.push(egui::pos2(c.x + ang.cos() * r, c.y + ang.sin() * r));
            }
            if kind == IconKind::StarFilled {
                painter.add(egui::Shape::convex_polygon(pts, color, egui::Stroke::NONE));
            } else {
                pts.push(pts[0]);
                painter.add(egui::Shape::line(pts, egui::Stroke::new((s * 0.16).max(1.2), color)));
            }
        }
        IconKind::Edit => {
            painter.line_segment([egui::pos2(c.x - s * 0.52, c.y + s * 0.52), egui::pos2(c.x + s * 0.45, c.y - s * 0.45)], st);
            painter.line_segment([egui::pos2(c.x + s * 0.18, c.y - s * 0.56), egui::pos2(c.x + s * 0.58, c.y - s * 0.16)], st);
        }
        IconKind::Trash => {
            painter.line_segment([egui::pos2(c.x - s * 0.65, c.y - s * 0.42), egui::pos2(c.x + s * 0.65, c.y - s * 0.42)], st);
            painter.line_segment([egui::pos2(c.x - s * 0.25, c.y - s * 0.68), egui::pos2(c.x + s * 0.25, c.y - s * 0.68)], st);
            let body = egui::Rect::from_min_max(
                egui::pos2(c.x - s * 0.48, c.y - s * 0.38),
                egui::pos2(c.x + s * 0.48, c.y + s * 0.68),
            );
            painter.rect_stroke(body, egui::Rounding::same(2.0), st);
        }
        IconKind::Sun => {
            painter.circle_stroke(c, s * 0.38, st);
            for i in 0..8 {
                let a = (i as f32) * (TAU / 8.0);
                painter.line_segment(
                    [
                        egui::pos2(c.x + a.cos() * s * 0.56, c.y + a.sin() * s * 0.56),
                        egui::pos2(c.x + a.cos() * s * 0.80, c.y + a.sin() * s * 0.80),
                    ],
                    st,
                );
            }
        }
        IconKind::Moon => {
            let mut pts = Vec::with_capacity(14);
            for i in 0..=12 {
                let a = 0.55 + (i as f32 / 12.0) * 4.2;
                pts.push(egui::pos2(c.x + a.cos() * s * 0.62, c.y + a.sin() * s * 0.62));
            }
            painter.add(egui::Shape::line(pts, st));
        }
        IconKind::Send => {
            painter.line_segment([egui::pos2(c.x, c.y + s * 0.62), egui::pos2(c.x, c.y - s * 0.58)], st);
            painter.line_segment([egui::pos2(c.x - s * 0.48, c.y - s * 0.12), egui::pos2(c.x, c.y - s * 0.62)], st);
            painter.line_segment([egui::pos2(c.x + s * 0.48, c.y - s * 0.12), egui::pos2(c.x, c.y - s * 0.62)], st);
        }
        IconKind::Copy => {
            let r1 = egui::Rect::from_min_max(
                egui::pos2(c.x - s * 0.35, c.y - s * 0.35),
                egui::pos2(c.x + s * 0.62, c.y + s * 0.68),
            );
            let r2 = egui::Rect::from_min_max(
                egui::pos2(c.x - s * 0.62, c.y - s * 0.68),
                egui::pos2(c.x + s * 0.28, c.y + s * 0.28),
            );
            painter.rect_stroke(r2, egui::Rounding::same(2.0), st);
            painter.rect_stroke(r1, egui::Rounding::same(2.0), st);
        }
        IconKind::Gear => {
            painter.circle_stroke(c, s * 0.36, st);
            for i in 0..6 {
                let a = (i as f32) * (TAU / 6.0);
                painter.line_segment(
                    [
                        egui::pos2(c.x + a.cos() * s * 0.52, c.y + a.sin() * s * 0.52),
                        egui::pos2(c.x + a.cos() * s * 0.78, c.y + a.sin() * s * 0.78),
                    ],
                    st,
                );
            }
        }
        IconKind::Workspace => {
            let outer = egui::Rect::from_center_size(c, egui::vec2(s * 1.45, s * 1.25));
            painter.rect_stroke(outer, egui::Rounding::same(3.0), st);
            painter.line_segment(
                [egui::pos2(c.x + s * 0.18, outer.min.y), egui::pos2(c.x + s * 0.18, outer.max.y)],
                st,
            );
        }
    }
}

pub fn icon_button(
    ui: &mut egui::Ui,
    kind: IconKind,
    size: f32,
    icon_color: egui::Color32,
    bg_fill: egui::Color32,
    border_color: egui::Color32,
    tooltip: &str,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::click());
    let hover_t = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("hov"), resp.hovered(), 0.15);
    let press_t = ui.ctx().animate_bool_with_time(
        resp.id.with("prs"),
        resp.is_pointer_button_down_on(),
        0.08,
    );
    let visual_rect = rect.shrink(press_t * 1.4);
    let fill = if bg_fill == egui::Color32::TRANSPARENT {
        egui::Color32::from_rgba_unmultiplied(255, 255, 255, (hover_t * 22.0) as u8)
    } else {
        lerp_color(bg_fill, egui::Color32::from_rgb(64, 64, 74), hover_t * 0.35)
    };
    let rounding = egui::Rounding::same(size * 0.30);
    ui.painter().rect_filled(visual_rect, rounding, fill);
    if border_color != egui::Color32::TRANSPARENT {
        let b_col = lerp_color(
            border_color,
            egui::Color32::from_rgb(108, 108, 120),
            hover_t * 0.45,
        );
        ui.painter()
            .rect_stroke(visual_rect, rounding, egui::Stroke::new(1.0, b_col));
    }
    paint_icon_at(ui.painter(), visual_rect.shrink(size * 0.27), kind, icon_color);
    resp.on_hover_text(tooltip)
}

/// Crisp, uniform, animated monochrome pill button with smooth hover & press feedback.
pub fn mono_pill_button(
    ui: &mut egui::Ui,
    id_salt: &str,
    label: &str,
    active: bool,
    pal: Palette,
) -> egui::Response {
    let font = egui::FontId::proportional(11.8);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), pal.text_primary);
    let w = (galley.size().x + 22.0).max(52.0);
    let h = 28.0;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::click());
    let id = ui.make_persistent_id(id_salt);
    let hover_t = ui.ctx().animate_bool_with_time(id.with("h"), resp.hovered(), 0.14);
    let active_t = ui.ctx().animate_bool_with_time(id.with("a"), active, 0.16);
    let press_t = ui
        .ctx()
        .animate_bool_with_time(id.with("p"), resp.is_pointer_button_down_on(), 0.08);

    let vrect = rect.shrink(press_t * 1.1);
    let base_fill = lerp_color(pal.bg_card, pal.bg_active, active_t);
    let fill = lerp_color(base_fill, pal.bg_active, hover_t * (1.0 - active_t * 0.5) * 0.75);
    let border = lerp_color(pal.border_subtle, pal.border_strong, (active_t + hover_t * 0.7).clamp(0.0, 1.0));
    let fg = lerp_color(pal.text_secondary, pal.text_primary, (active_t + hover_t * 0.8).clamp(0.0, 1.0));

    let rounding = egui::Rounding::same(10.0);
    ui.painter().rect_filled(vrect, rounding, fill);
    ui.painter()
        .rect_stroke(vrect, rounding, egui::Stroke::new(1.0, border));
    ui.painter()
        .text(vrect.center(), egui::Align2::CENTER_CENTER, label, font, fg);
    resp
}

/// Monochrome glass toggle switch with smooth cubic-eased thumb slide.
pub fn mono_toggle_switch(ui: &mut egui::Ui, id_salt: &str, on: &mut bool, pal: Palette) -> bool {
    let desired = egui::vec2(42.0, 23.0);
    let (rect, mut resp) = ui.allocate_exact_size(desired, egui::Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let id = ui.make_persistent_id(id_salt);
    let raw_t = ui.ctx().animate_bool_with_time(id, *on, 0.19);
    // Smooth cubic ease-in-out
    let t = raw_t * raw_t * (3.0 - 2.0 * raw_t);
    let hover_t = ui.ctx().animate_bool_with_time(id.with("h"), resp.hovered(), 0.14);

    let track_off = if pal.dark {
        egui::Color32::from_rgb(36, 36, 43)
    } else {
        pal.border_strong
    };
    let track_col = lerp_color(track_off, pal.accent, t);
    let thumb_col = lerp_color(pal.text_secondary, pal.accent_fg, t);
    let border_col = lerp_color(pal.border_subtle, pal.border_strong, hover_t);
    let radius = rect.height() * 0.5;
    ui.painter()
        .rect_filled(rect, egui::Rounding::same(radius), track_col);
    ui.painter().rect_stroke(
        rect,
        egui::Rounding::same(radius),
        egui::Stroke::new(1.0, border_col),
    );
    let thumb_x = egui::lerp((rect.left() + radius)..=(rect.right() - radius), t);
    ui.painter()
        .circle_filled(egui::pos2(thumb_x, rect.center().y), radius - 3.0, thumb_col);
    resp.changed()
}

/// Lightweight ambient monochrome particles for Effects toggle (zero lag).
pub fn paint_ambient_particles(ctx: &egui::Context, enabled: bool, dark: bool) {
    if !enabled || !dark {
        return;
    }
    let screen = ctx.screen_rect();
    let painter = ctx.layer_painter(egui::LayerId::background());
    let t = ctx.input(|i| i.time) as f32;
    for i in 0..26u32 {
        let seed = (i as f32) * 1.618_034;
        let x = ((seed * 19.73 + t * (0.004 + (i % 5) as f32 * 0.0012)).fract()) * screen.width();
        let y = ((seed * 11.41 + t * (0.003 + (i % 4) as f32 * 0.0010)).fract()) * screen.height();
        let r = 0.8 + ((i % 3) as f32) * 0.45;
        let alpha = 18u8 + ((i % 4) as u8) * 9u8;
        painter.circle_filled(
            egui::pos2(screen.min.x + x, screen.min.y + y),
            r,
            egui::Color32::from_rgba_unmultiplied(220, 220, 232, alpha),
        );
    }
    // Gentle low-cost ambient repaint only when effects are enabled
    ctx.request_repaint_after(std::time::Duration::from_millis(80));
}

/// Animated pulsing monochrome ring + 3-dot wave thinking indicator.
pub fn paint_working_star(ui: &mut egui::Ui, size: f32, pal: Palette) {
    let (rect, _resp) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    let c = rect.center();
    let r = size * 0.40;
    let t = ui.input(|i| i.time) as f32;
    ui.ctx().request_repaint();

    painter.circle_stroke(c, r, egui::Stroke::new(2.0, pal.border_strong));
    let start = -std::f32::consts::FRAC_PI_2 + t * 3.8;
    let steps = 16;
    let mut arc = Vec::with_capacity(steps + 1);
    for k in 0..=steps {
        let a = start + (k as f32 / steps as f32) * 2.1;
        arc.push(egui::pos2(c.x + a.cos() * r, c.y + a.sin() * r));
    }
    painter.add(egui::Shape::line(arc, egui::Stroke::new(2.2, pal.accent)));
}

/// Renders a sleek Thinking animation row: animated spinner + 3 bouncing dots + pulsing label.
pub fn paint_thinking_wave(ui: &mut egui::Ui, label: &str, pal: Palette) {
    let t = ui.input(|i| i.time) as f32;
    ui.ctx().request_repaint();

    egui::Frame::none()
        .fill(pal.bg_card)
        .stroke(egui::Stroke::new(1.0, pal.border_subtle))
        .rounding(egui::Rounding::same(13.0))
        .inner_margin(egui::Margin::symmetric(12.0, 9.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                paint_working_star(ui, 18.0, pal);
                ui.add_space(4.0);
                // 3 silky cosine-eased wave dots with gentle radius breathing
                let (drect, _) = ui.allocate_exact_size(egui::vec2(32.0, 18.0), egui::Sense::hover());
                for i in 0..3 {
                    let phase = t * 4.8 - (i as f32) * 0.78;
                    let w = (phase.sin() * 0.5 + 0.5).powf(1.8);
                    let lift = w * 4.8;
                    let radius = 2.1 + w * 0.85;
                    let alpha = (95.0 + w * 160.0) as u8;
                    let cx = drect.min.x + 5.5 + (i as f32) * 10.0;
                    let cy = drect.center().y + 2.2 - lift;
                    ui.painter().circle_filled(
                        egui::pos2(cx, cy),
                        radius,
                        egui::Color32::from_rgba_unmultiplied(
                            pal.text_primary.r(),
                            pal.text_primary.g(),
                            pal.text_primary.b(),
                            alpha,
                        ),
                    );
                }
                ui.add_space(4.0);
                let pulse = 0.62 + 0.38 * ((t * 3.0).sin() * 0.5 + 0.5);
                let lbl_col = egui::Color32::from_rgba_unmultiplied(
                    pal.text_secondary.r(),
                    pal.text_secondary.g(),
                    pal.text_secondary.b(),
                    (pulse * 255.0) as u8,
                );
                ui.label(egui::RichText::new(label).size(12.6).color(lbl_col));
            });
        });
}

pub fn mono_stepper(
    ui: &mut egui::Ui,
    value: &mut usize,
    min: usize,
    max: usize,
    suffix: &str,
    pal: Palette,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        if ui
            .add(
                egui::Button::new(egui::RichText::new("−").strong().size(14.0).color(pal.text_primary))
                    .fill(pal.bg_subtle)
                    .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                    .rounding(egui::Rounding::same(8.0))
                    .min_size(egui::vec2(26.0, 26.0)),
            )
            .clicked()
            && *value > min
        {
            *value -= 1;
            changed = true;
        }
        ui.add_space(6.0);
        ui.label(
            egui::RichText::new(format!("{}{}", *value, suffix))
                .size(14.0)
                .strong()
                .color(pal.text_primary),
        );
        ui.add_space(6.0);
        if ui
            .add(
                egui::Button::new(egui::RichText::new("+").strong().size(14.0).color(pal.text_primary))
                    .fill(pal.bg_subtle)
                    .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                    .rounding(egui::Rounding::same(8.0))
                    .min_size(egui::vec2(26.0, 26.0)),
            )
            .clicked()
            && *value < max
        {
            *value += 1;
            changed = true;
        }
    });
    changed
}

/// Renders assistant markdown matching monoai.html:
/// clean prose (auto RTL/LTR) + #09090c code blocks with header bar & Copy button.
pub fn render_message_body(
    ui: &mut egui::Ui,
    raw: &str,
    pal: Palette,
    copy_out: &mut Option<String>,
) {
    let segments = persian::split_message_segments(raw);
    for seg in segments {
        match seg {
            MessageSegment::Prose { text, is_rtl } => {
                let display = persian::format_display_text(&text);
                if is_rtl {
                    ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
                        ui.label(egui::RichText::new(display).size(14.0).color(pal.text_primary));
                    });
                } else {
                    ui.label(egui::RichText::new(display).size(14.0).color(pal.text_primary));
                }
                ui.add_space(6.0);
            }
            MessageSegment::Code { lang, code } => {
                egui::Frame::none()
                    .fill(pal.bg_code)
                    .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(30, 30, 36)))
                    .rounding(egui::Rounding::same(12.0))
                    .show(ui, |ui| {
                        // Code block header bar (matching .code-block-head in monoai.html)
                        egui::Frame::none()
                            .fill(egui::Color32::from_rgb(17, 17, 21))
                            .rounding(egui::Rounding {
                                nw: 12.0,
                                ne: 12.0,
                                sw: 0.0,
                                se: 0.0,
                            })
                            .inner_margin(egui::Margin::symmetric(11.0, 5.0))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(&lang)
                                            .monospace()
                                            .size(11.0)
                                            .color(egui::Color32::from_rgb(113, 113, 122)),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if ui
                                                .add(
                                                    egui::Button::new(
                                                        egui::RichText::new("Copy")
                                                            .size(10.5)
                                                            .color(egui::Color32::from_rgb(161, 161, 170)),
                                                    )
                                                    .fill(egui::Color32::TRANSPARENT)
                                                    .stroke(egui::Stroke::new(
                                                        1.0,
                                                        egui::Color32::from_rgb(40, 40, 48),
                                                    ))
                                                    .rounding(egui::Rounding::same(6.0)),
                                                )
                                                .clicked()
                                            {
                                                *copy_out = Some(code.clone());
                                            }
                                        },
                                    );
                                });
                            });
                        egui::Frame::none()
                            .inner_margin(egui::Margin::symmetric(12.0, 9.0))
                            .show(ui, |ui| {
                                egui::ScrollArea::horizontal()
                                    .id_salt(ui.next_auto_id())
                                    .show(ui, |ui| {
                                        ui.label(
                                            egui::RichText::new(&code)
                                                .monospace()
                                                .size(12.4)
                                                .color(egui::Color32::from_rgb(228, 228, 231)),
                                        );
                                    });
                            });
                    });
                ui.add_space(7.0);
            }
        }
    }
}


/// Renders a progressive typewriter reveal with a blinking cursor `▍`.
pub fn render_message_body_typing(
    ui: &mut egui::Ui,
    raw: &str,
    shown_chars: usize,
    pal: Palette,
    copy_out: &mut Option<String>,
) {
    let total = raw.chars().count();
    if shown_chars >= total {
        render_message_body(ui, raw, pal, copy_out);
        return;
    }
    let slice: String = raw.chars().take(shown_chars).collect();
    let t = ui.input(|i| i.time);
    let caret = if ((t * 2.4) as i64) % 2 == 0 { " ▍" } else { "" };
    let with_caret = format!("{}{}", slice, caret);
    let is_rtl = persian::is_primarily_rtl(&slice);
    let display = persian::format_display_text(&with_caret);
    if is_rtl {
        ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
            ui.label(egui::RichText::new(display).size(14.0).color(pal.text_primary));
        });
    } else {
        ui.label(egui::RichText::new(display).size(14.0).color(pal.text_primary));
    }
}
