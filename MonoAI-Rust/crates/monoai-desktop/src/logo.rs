use eframe::egui;

/// Paints the 8-ray monochrome MonoAI star matching monoai.html.
/// Orthogonal rays use `primary_color` (#e4e4e7); diagonal rays use `secondary_color` (#a1a1aa).
pub fn paint_mono_logo(
    ui: &mut egui::Ui,
    size: f32,
    primary_color: egui::Color32,
    secondary_color: egui::Color32,
) {
    let (rect, _resp) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    let c = rect.center();
    let outer = size * 0.41;
    let stroke_w = (size * 0.088).max(1.6);
    let cap_r = stroke_w * 0.5;

    for i in 0..4 {
        let ang = (i as f32) * std::f32::consts::FRAC_PI_4;
        let dx = ang.cos() * outer;
        let dy = ang.sin() * outer;
        let col = if i % 2 == 0 {
            primary_color
        } else {
            secondary_color
        };
        let p1 = egui::pos2(c.x - dx, c.y - dy);
        let p2 = egui::pos2(c.x + dx, c.y + dy);
        painter.line_segment([p1, p2], egui::Stroke::new(stroke_w, col));
        painter.circle_filled(p1, cap_r, col);
        painter.circle_filled(p2, cap_r, col);
    }
}

/// Builds a crisp 64x64 RGBA native window icon:
/// Burnt black rounded square (#08080a) + metallic ring + 8-ray silver/gray star.
pub fn build_window_icon() -> egui::IconData {
    let size: u32 = 64;
    let s = size as f32;
    let mut rgba = vec![0u8; (size * size * 4) as usize];

    let cx = s * 0.5;
    let cy = s * 0.5;
    let half_box = s * 0.46;
    let corner_r = s * 0.22;
    let outer = s * 0.30;
    let half_stroke = s * 0.032;

    let mut rays = [(0.0f32, 0.0f32, 0.0f32, 0.0f32, true); 4];
    for i in 0..4 {
        let ang = (i as f32) * std::f32::consts::FRAC_PI_4;
        let dx = ang.cos() * outer;
        let dy = ang.sin() * outer;
        rays[i] = (cx - dx, cy - dy, cx + dx, cy + dy, i % 2 == 0);
    }

    for py in 0..size {
        for px in 0..size {
            let fx = px as f32 + 0.5;
            let fy = py as f32 + 0.5;

            // Signed distance to rounded square
            let qx = (fx - cx).abs() - (half_box - corner_r);
            let qy = (fy - cy).abs() - (half_box - corner_r);
            let ox = qx.max(0.0);
            let oy = qy.max(0.0);
            let sdf = (ox * ox + oy * oy).sqrt() + qx.max(qy).min(0.0) - corner_r;
            if sdf > 1.0 {
                continue;
            }
            let bg_alpha = (0.8 - sdf).clamp(0.0, 1.0);

            // Subtle metallic border ring
            let ring_cov = (1.3 - (sdf + 2.2).abs()).clamp(0.0, 1.0) * 0.9;
            let mut r = 8.0 * (1.0 - ring_cov) + 64.0 * ring_cov;
            let mut g = 8.0 * (1.0 - ring_cov) + 64.0 * ring_cov;
            let mut b = 10.0 * (1.0 - ring_cov) + 72.0 * ring_cov;

            // Composite 8-ray star
            for &(ax, ay, bx, by, is_primary) in &rays {
                let d = dist_point_to_seg((fx, fy), (ax, ay), (bx, by));
                let cov = (half_stroke + 0.7 - d).clamp(0.0, 1.0);
                if cov > 0.0 {
                    let (fr, fg, fb) = if is_primary {
                        (228.0, 228.0, 231.0)
                    } else {
                        (161.0, 161.0, 170.0)
                    };
                    r = r * (1.0 - cov) + fr * cov;
                    g = g * (1.0 - cov) + fg * cov;
                    b = b * (1.0 - cov) + fb * cov;
                }
            }

            let idx = ((py * size + px) * 4) as usize;
            rgba[idx] = r.round() as u8;
            rgba[idx + 1] = g.round() as u8;
            rgba[idx + 2] = b.round() as u8;
            rgba[idx + 3] = (bg_alpha * 255.0).round() as u8;
        }
    }

    egui::IconData {
        rgba,
        width: size,
        height: size,
    }
}

fn dist_point_to_seg(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let vx = b.0 - a.0;
    let vy = b.1 - a.1;
    let wx = p.0 - a.0;
    let wy = p.1 - a.1;
    let len2 = vx * vx + vy * vy;
    if len2 <= 1e-6 {
        return ((p.0 - a.0).powi(2) + (p.1 - a.1).powi(2)).sqrt();
    }
    let t = ((wx * vx + wy * vy) / len2).clamp(0.0, 1.0);
    let proj_x = a.0 + t * vx;
    let proj_y = a.1 + t * vy;
    ((p.0 - proj_x).powi(2) + (p.1 - proj_y).powi(2)).sqrt()
}
