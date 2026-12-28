use crate::persian::{self, MessageSegment};
use eframe::egui;
use std::f32::consts::TAU;

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg_canvas: egui::Color32,
    pub bg_sidebar: egui::Color32,
    pub bg_card: egui::Color32,
    pub bg_subtle: egui::Color32,
    pub bg_code: egui::Color32,
    pub bg_user_bubble: egui::Color32,
    pub text_user_bubble: egui::Color32,
    pub border_subtle: egui::Color32,
    pub border_strong: egui::Color32,
    pub text_primary: egui::Color32,
    pub text_secondary: egui::Color32,
    pub text_muted: egui::Color32,
    pub accent_indigo: egui::Color32,
    pub accent_ok: egui::Color32,
    pub accent_warn: egui::Color32,
    pub accent_err: egui::Color32,
    pub logo_badge_bg: egui::Color32,
    pub logo_badge_fg: egui::Color32,
}

impl Palette {
    pub fn from_dark(dark: bool) -> Self {
        if !dark {
            Self {
                bg_canvas: egui::Color32::from_rgb(241, 243, 247),      // #F1F3F7 Cream
                bg_sidebar: egui::Color32::from_rgb(249, 250, 252),
                bg_card: egui::Color32::from_rgb(255, 255, 255),
                bg_subtle: egui::Color32::from_rgb(235, 238, 245),
                bg_code: egui::Color32::from_rgb(18, 22, 32),           // #121620 Obsidian
                bg_user_bubble: egui::Color32::from_rgb(18, 22, 32),
                text_user_bubble: egui::Color32::from_rgb(241, 243, 247),
                border_subtle: egui::Color32::from_rgb(225, 229, 238),
                border_strong: egui::Color32::from_rgb(200, 206, 220),
                text_primary: egui::Color32::from_rgb(18, 22, 32),
                text_secondary: egui::Color32::from_rgb(90, 98, 114),
                text_muted: egui::Color32::from_rgb(146, 153, 166),     // #9299A6 Muted Slate
                accent_indigo: egui::Color32::from_rgb(79, 103, 255),   // #4F67FF Indigo
                accent_ok: egui::Color32::from_rgb(22, 163, 74),
                accent_warn: egui::Color32::from_rgb(217, 119, 6),
                accent_err: egui::Color32::from_rgb(220, 38, 38),
                logo_badge_bg: egui::Color32::from_rgb(18, 22, 32),
                logo_badge_fg: egui::Color32::from_rgb(241, 243, 247),
            }
        } else {
            Self {
                bg_canvas: egui::Color32::from_rgb(11, 14, 20),
                bg_sidebar: egui::Color32::from_rgb(15, 19, 28),
                bg_card: egui::Color32::from_rgb(20, 25, 37),
                bg_subtle: egui::Color32::from_rgb(28, 34, 49),
                bg_code: egui::Color32::from_rgb(8, 10, 15),
                bg_user_bubble: egui::Color32::from_rgb(33, 41, 61),
                text_user_bubble: egui::Color32::from_rgb(241, 243, 247),
                border_subtle: egui::Color32::from_rgb(34, 41, 58),
                border_strong: egui::Color32::from_rgb(54, 65, 92),
                text_primary: egui::Color32::from_rgb(241, 243, 247),
                text_secondary: egui::Color32::from_rgb(168, 176, 192),
                text_muted: egui::Color32::from_rgb(122, 130, 148),
                accent_indigo: egui::Color32::from_rgb(79, 103, 255),
                accent_ok: egui::Color32::from_rgb(74, 222, 128),
                accent_warn: egui::Color32::from_rgb(251, 191, 36),
                accent_err: egui::Color32::from_rgb(248, 113, 113),
                logo_badge_bg: egui::Color32::from_rgb(241, 243, 247),
                logo_badge_fg: egui::Color32::from_rgb(18, 22, 32),
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IconKind {
    Menu,
    Back,
    Plus,
    Star,
    StarFilled,
    Edit,
    Trash,
    Sun,
    Moon,
    Send,
    Copy,
    Check,
    Gear,
    Close,
    Workspace,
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
    let st = egui::Stroke::new((s * 0.22).max(1.4), color);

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
            painter.line_segment(
                [egui::pos2(c.x - s * 0.65, c.y), egui::pos2(c.x + s * 0.68, c.y)],
                st,
            );
            painter.line_segment(
                [egui::pos2(c.x - s * 0.12, c.y - s * 0.55), egui::pos2(c.x - s * 0.68, c.y)],
                st,
            );
            painter.line_segment(
                [egui::pos2(c.x - s * 0.12, c.y + s * 0.55), egui::pos2(c.x - s * 0.68, c.y)],
                st,
            );
        }
        IconKind::Plus => {
            painter.line_segment([egui::pos2(c.x - s * 0.65, c.y), egui::pos2(c.x + s * 0.65, c.y)], st);
            painter.line_segment([egui::pos2(c.x, c.y - s * 0.65), egui::pos2(c.x, c.y + s * 0.65)], st);
        }
        IconKind::Close => {
            painter.line_segment(
                [egui::pos2(c.x - s * 0.52, c.y - s * 0.52), egui::pos2(c.x + s * 0.52, c.y + s * 0.52)],
                st,
            );
            painter.line_segment(
                [egui::pos2(c.x + s * 0.52, c.y - s * 0.52), egui::pos2(c.x - s * 0.52, c.y + s * 0.52)],
                st,
            );
        }
        IconKind::Check => {
            painter.line_segment(
                [egui::pos2(c.x - s * 0.62, c.y + s * 0.05), egui::pos2(c.x - s * 0.15, c.y + s * 0.52)],
                st,
            );
            painter.line_segment(
                [egui::pos2(c.x - s * 0.15, c.y + s * 0.52), egui::pos2(c.x + s * 0.68, c.y - s * 0.48)],
                st,
            );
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
                painter.add(egui::Shape::line(pts, egui::Stroke::new((s * 0.17).max(1.2), color)));
            }
        }
        IconKind::Edit => {
            painter.line_segment(
                [egui::pos2(c.x - s * 0.52, c.y + s * 0.52), egui::pos2(c.x + s * 0.45, c.y - s * 0.45)],
                st,
            );
            painter.line_segment(
                [egui::pos2(c.x + s * 0.18, c.y - s * 0.56), egui::pos2(c.x + s * 0.58, c.y - s * 0.16)],
                st,
            );
            painter.line_segment(
                [egui::pos2(c.x - s * 0.65, c.y + s * 0.65), egui::pos2(c.x - s * 0.25, c.y + s * 0.60)],
                st,
            );
        }
        IconKind::Trash => {
            painter.line_segment(
                [egui::pos2(c.x - s * 0.65, c.y - s * 0.42), egui::pos2(c.x + s * 0.65, c.y - s * 0.42)],
                st,
            );
            painter.line_segment(
                [egui::pos2(c.x - s * 0.25, c.y - s * 0.68), egui::pos2(c.x + s * 0.25, c.y - s * 0.68)],
                st,
            );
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
            painter.circle_stroke(c, s * 0.62, st);
            painter.circle_filled(egui::pos2(c.x + s * 0.26, c.y - s * 0.22), s * 0.42, egui::Color32::from_rgba_unmultiplied(0, 0, 0, 0));
            // Clean crescent arc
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

/// Tactile minimal icon button with smooth hover interpolation.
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
    let hover_t = ui.ctx().animate_bool(resp.id.with("hov"), resp.hovered());
    let fill = if bg_fill == egui::Color32::TRANSPARENT {
        egui::Color32::from_rgba_unmultiplied(120, 130, 160, (hover_t * 36.0) as u8)
    } else {
        lerp_color(bg_fill, egui::Color32::from_rgb(79, 103, 255), hover_t * 0.12)
    };
    let rounding = egui::Rounding::same(size * 0.34);
    ui.painter().rect_filled(rect, rounding, fill);
    if border_color != egui::Color32::TRANSPARENT {
        ui.painter().rect_stroke(rect, rounding, egui::Stroke::new(1.0, border_color));
    }
    let icon_rect = rect.shrink(size * 0.26);
    paint_icon_at(ui.painter(), icon_rect, kind, icon_color);
    resp.on_hover_text(tooltip)
}

/// Smooth Aura-style capsule toggle switch with animated thumb slide & color transition.
pub fn aura_toggle_switch(ui: &mut egui::Ui, id_salt: &str, on: &mut bool, pal: Palette) -> bool {
    let desired = egui::vec2(42.0, 24.0);
    let (rect, mut resp) = ui.allocate_exact_size(desired, egui::Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool(ui.make_persistent_id(id_salt), *on);
    let track_col = lerp_color(pal.border_strong, pal.accent_indigo, t);
    let radius = rect.height() * 0.5;
    ui.painter().rect_filled(rect, egui::Rounding::same(radius), track_col);

    let thumb_r = radius - 3.0;
    let thumb_x = egui::lerp((rect.left() + radius)..=(rect.right() - radius), t);
    ui.painter().circle_filled(
        egui::pos2(thumb_x, rect.center().y),
        thumb_r,
        egui::Color32::WHITE,
    );
    resp.changed()
}

/// Circular Aura-style Flow Gauge Ring (like the "72% Flow" ring in the brand design).
pub fn aura_flow_ring(
    ui: &mut egui::Ui,
    progress: f32,
    spinning: bool,
    big_text: &str,
    sub_text: &str,
    pal: Palette,
) {
    let size = 132.0;
    let (rect, _resp) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    let center = rect.center();
    let radius = size * 0.42;
    let stroke_w = 9.0;

    // Track circle
    painter.circle_stroke(center, radius, egui::Stroke::new(stroke_w, pal.bg_subtle));

    let time = ui.input(|i| i.time) as f32;
    let (start_ang, sweep) = if spinning {
        ui.ctx().request_repaint();
        (-std::f32::consts::FRAC_PI_2 + time * 2.4, TAU * 0.38)
    } else {
        (-std::f32::consts::FRAC_PI_2, TAU * progress.clamp(0.05, 1.0))
    };

    let steps = 48;
    let mut arc_pts = Vec::with_capacity(steps + 1);
    for k in 0..=steps {
        let a = start_ang + sweep * (k as f32 / steps as f32);
        arc_pts.push(egui::pos2(center.x + a.cos() * radius, center.y + a.sin() * radius));
    }
    let arc_col = if spinning { pal.accent_indigo } else { pal.text_primary };
    painter.add(egui::Shape::line(arc_pts.clone(), egui::Stroke::new(stroke_w, arc_col)));
    if let Some(&first) = arc_pts.first() {
        painter.circle_filled(first, stroke_w * 0.5, arc_col);
    }
    if let Some(&last) = arc_pts.last() {
        painter.circle_filled(last, stroke_w * 0.5, arc_col);
    }

    painter.text(
        egui::pos2(center.x, center.y - 7.0),
        egui::Align2::CENTER_CENTER,
        big_text,
        egui::FontId::proportional(24.0),
        pal.text_primary,
    );
    painter.text(
        egui::pos2(center.x, center.y + 16.0),
        egui::Align2::CENTER_CENTER,
        sub_text,
        egui::FontId::proportional(11.5),
        pal.text_muted,
    );
}

/// Aura-style tactile circular stepper (`-  8  +` like `- 21.5°C +`).
pub fn aura_stepper(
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
                egui::Button::new(egui::RichText::new("−").strong().size(15.0).color(pal.text_primary))
                    .fill(pal.bg_subtle)
                    .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                    .rounding(egui::Rounding::same(14.0))
                    .min_size(egui::vec2(28.0, 28.0)),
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
                .size(16.0)
                .strong()
                .color(pal.text_primary),
        );
        ui.add_space(6.0);
        if ui
            .add(
                egui::Button::new(egui::RichText::new("+").strong().size(15.0).color(pal.text_primary))
                    .fill(pal.bg_subtle)
                    .stroke(egui::Stroke::new(1.0, pal.border_subtle))
                    .rounding(egui::Rounding::same(14.0))
                    .min_size(egui::vec2(28.0, 28.0)),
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

/// Renders assistant markdown cleanly: RTL-aligned Persian paragraphs + Obsidian code cards with Copy button!
pub fn render_message_body(
    ui: &mut egui::Ui,
    raw: &str,
    pal: Palette,
    copy_out: &mut Option<String>,
) {
    let segments = persian::split_message_segments(raw);
    if segments.is_empty() {
        return;
    }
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
                    .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(38, 46, 64)))
                    .rounding(egui::Rounding::same(12.0))
                    .inner_margin(egui::Margin::symmetric(12.0, 8.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(&lang)
                                    .monospace()
                                    .size(10.8)
                                    .color(egui::Color32::from_rgb(146, 153, 166)),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if icon_button(
                                        ui,
                                        IconKind::Copy,
                                        22.0,
                                        egui::Color32::from_rgb(200, 206, 220),
                                        egui::Color32::TRANSPARENT,
                                        egui::Color32::TRANSPARENT,
                                        "Copy code",
                                    )
                                    .clicked()
                                    {
                                        *copy_out = Some(code.clone());
                                    }
                                },
                            );
                        });
                        ui.add_space(4.0);
                        egui::ScrollArea::horizontal()
                            .id_salt(ui.next_auto_id())
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new(&code)
                                        .monospace()
                                        .size(12.2)
                                        .color(egui::Color32::from_rgb(236, 240, 248)),
                                );
                            });
                    });
                ui.add_space(6.0);
            }
        }
    }
}
