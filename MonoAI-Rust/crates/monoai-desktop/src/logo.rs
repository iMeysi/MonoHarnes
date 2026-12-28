use eframe::egui;

fn cubic_bezier(
    p0: (f32, f32),
    p1: (f32, f32),
    p2: (f32, f32),
    p3: (f32, f32),
    steps: usize,
) -> Vec<(f32, f32)> {
    let mut pts = Vec::with_capacity(steps + 1);
    for k in 0..=steps {
        let t = k as f32 / steps as f32;
        let mt = 1.0 - t;
        let x = mt * mt * mt * p0.0
            + 3.0 * mt * mt * t * p1.0
            + 3.0 * mt * t * t * p2.0
            + t * t * t * p3.0;
        let y = mt * mt * mt * p0.1
            + 3.0 * mt * mt * t * p1.1
            + 3.0 * mt * t * t * p2.1
            + t * t * t * p3.1;
        pts.push((x, y));
    }
    pts
}

fn normalized_logo_points(steps_per_seg: usize) -> Vec<(f32, f32)> {
    let segs: [((f32, f32), (f32, f32), (f32, f32), (f32, f32)); 7] = [
        ((0.665, 0.495), (0.59, 0.56), (0.42, 0.74), (0.31, 0.82)),
        ((0.31, 0.82), (0.21, 0.88), (0.13, 0.77), (0.20, 0.65)),
        ((0.20, 0.65), (0.29, 0.48), (0.41, 0.25), (0.46, 0.17)),
        ((0.46, 0.17), (0.485, 0.13), (0.515, 0.13), (0.54, 0.17)),
        ((0.54, 0.17), (0.59, 0.25), (0.71, 0.48), (0.80, 0.65)),
        ((0.80, 0.65), (0.87, 0.77), (0.79, 0.88), (0.69, 0.82)),
        ((0.69, 0.82), (0.58, 0.74), (0.41, 0.56), (0.335, 0.495)),
    ];
    let mut out = Vec::new();
    for seg in segs {
        let pts = cubic_bezier(seg.0, seg.1, seg.2, seg.3, steps_per_seg);
        if out.is_empty() {
            out.extend(pts);
        } else {
            out.extend(pts.into_iter().skip(1));
        }
    }
    out
}

/// Paints the minimal geometric continuous-loop MonoAI monogram at full trace.
pub fn paint_mono_logo(
    ui: &mut egui::Ui,
    size: f32,
    stroke_color: egui::Color32,
    badge_bg: Option<egui::Color32>,
) {
    paint_mono_logo_traced(ui, size, stroke_color, badge_bg, 1.0, 0.0);
}

/// Paints the geometric continuous-loop monogram with progressive stroke tracing (`trace` in 0..=1)
/// and an optional soft radial ambient halo (`glow_alpha` in 0..=1) for launch & welcome animations.
pub fn paint_mono_logo_traced(
    ui: &mut egui::Ui,
    size: f32,
    stroke_color: egui::Color32,
    badge_bg: Option<egui::Color32>,
    trace: f32,
    glow_alpha: f32,
) {
    let (rect, _resp) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let painter = ui.painter_at(rect.expand(size * 0.4));

    if glow_alpha > 0.01 {
        let g = glow_alpha.clamp(0.0, 1.0);
        for (mul, a) in [(0.74, 16.0), (0.58, 24.0), (0.44, 32.0)] {
            painter.circle_filled(
                rect.center(),
                size * mul,
                egui::Color32::from_rgba_unmultiplied(228, 228, 236, (a * g) as u8),
            );
        }
    }

    let pad = if let Some(bg) = badge_bg {
        painter.circle_filled(rect.center(), size * 0.48, bg);
        painter.circle_stroke(
            rect.center(),
            size * 0.48,
            egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 28)),
        );
        size * 0.20
    } else {
        size * 0.06
    };

    let span = size - pad * 2.0;
    let stroke_w = (span * 0.088).max(1.8);
    let all_pts: Vec<egui::Pos2> = normalized_logo_points(20)
        .into_iter()
        .map(|(x, y)| egui::pos2(rect.min.x + pad + x * span, rect.min.y + pad + y * span))
        .collect();

    let count = ((all_pts.len() as f32) * trace.clamp(0.0, 1.0)).ceil() as usize;
    if count < 2 {
        return;
    }
    let slice = all_pts[..count.min(all_pts.len())].to_vec();

    painter.add(egui::Shape::line(
        slice.clone(),
        egui::Stroke::new(stroke_w, stroke_color),
    ));
    if let Some(&first) = slice.first() {
        painter.circle_filled(first, stroke_w * 0.48, stroke_color);
    }
    if let Some(&last) = slice.last() {
        painter.circle_filled(last, stroke_w * 0.48, stroke_color);
    }
}

/// Builds a crisp 64x64 RGBA native OS window icon:
/// Burnt black rounded square (#08080a) + metallic ring + crisp #ececef geometric continuous loop.
pub fn build_window_icon() -> egui::IconData {
    let size: u32 = 64;
    let s = size as f32;
    let mut rgba = vec![0u8; (size * size * 4) as usize];

    let norm_pts = normalized_logo_points(28);
    let pad = s * 0.17;
    let span = s - pad * 2.0;
    let pts: Vec<(f32, f32)> = norm_pts
        .into_iter()
        .map(|(x, y)| (pad + x * span, pad + y * span))
        .collect();
    let half_w = s * 0.036;
    let cx = s * 0.5;
    let cy = s * 0.5;
    let half_box = s * 0.46;
    let corner_r = s * 0.22;

    for py in 0..size {
        for px in 0..size {
            let fx = px as f32 + 0.5;
            let fy = py as f32 + 0.5;
            let qx = (fx - cx).abs() - (half_box - corner_r);
            let qy = (fy - cy).abs() - (half_box - corner_r);
            let ox = qx.max(0.0);
            let oy = qy.max(0.0);
            let sdf = (ox * ox + oy * oy).sqrt() + qx.max(qy).min(0.0) - corner_r;
            if sdf > 1.0 {
                continue;
            }
            let bg_alpha = (0.8 - sdf).clamp(0.0, 1.0);
            let ring_cov = (1.3 - (sdf + 2.2).abs()).clamp(0.0, 1.0) * 0.9;
            let mut r = 8.0 * (1.0 - ring_cov) + 60.0 * ring_cov;
            let mut g = 8.0 * (1.0 - ring_cov) + 60.0 * ring_cov;
            let mut b = 10.0 * (1.0 - ring_cov) + 68.0 * ring_cov;

            let mut min_d = f32::MAX;
            for w in pts.windows(2) {
                let d = dist_point_to_seg((fx, fy), w[0], w[1]);
                if d < min_d {
                    min_d = d;
                }
            }
            let fg_cov = (half_w + 0.75 - min_d).clamp(0.0, 1.0);
            r = r * (1.0 - fg_cov) + 236.0 * fg_cov;
            g = g * (1.0 - fg_cov) + 236.0 * fg_cov;
            b = b * (1.0 - fg_cov) + 239.0 * fg_cov;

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
