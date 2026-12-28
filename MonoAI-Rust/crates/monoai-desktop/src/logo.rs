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

/// Paints the minimal geometric MonoAI continuous-loop monogram.
pub fn paint_mono_logo(
    ui: &mut egui::Ui,
    size: f32,
    stroke_color: egui::Color32,
    badge_bg: Option<egui::Color32>,
) {
    let (rect, _resp) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let painter = ui.painter_at(rect);

    let pad = if let Some(bg) = badge_bg {
        painter.circle_filled(rect.center(), size * 0.48, bg);
        size * 0.20
    } else {
        size * 0.06
    };

    let span = size - pad * 2.0;
    let stroke_w = (span * 0.088).max(1.8);
    let pts: Vec<egui::Pos2> = normalized_logo_points(18)
        .into_iter()
        .map(|(x, y)| egui::pos2(rect.min.x + pad + x * span, rect.min.y + pad + y * span))
        .collect();

    painter.add(egui::Shape::line(
        pts.clone(),
        egui::Stroke::new(stroke_w, stroke_color),
    ));
    // Smooth rounded endcaps
    if let Some(&first) = pts.first() {
        painter.circle_filled(first, stroke_w * 0.48, stroke_color);
    }
    if let Some(&last) = pts.last() {
        painter.circle_filled(last, stroke_w * 0.48, stroke_color);
    }
}

/// Builds a crisp 64x64 RGBA native OS window icon (Obsidian circle + Cream geometric loop).
pub fn build_window_icon() -> egui::IconData {
    let size: u32 = 64;
    let s = size as f32;
    let mut rgba = vec![0u8; (size * size * 4) as usize];

    let norm_pts = normalized_logo_points(28);
    let pad = s * 0.18;
    let span = s - pad * 2.0;
    let pts: Vec<(f32, f32)> = norm_pts
        .into_iter()
        .map(|(x, y)| (pad + x * span, pad + y * span))
        .collect();
    let half_w = s * 0.036;
    let cx = s * 0.5;
    let cy = s * 0.5;
    let radius = s * 0.47;

    for py in 0..size {
        for px in 0..size {
            let fx = px as f32 + 0.5;
            let fy = py as f32 + 0.5;
            let dist_c = ((fx - cx).powi(2) + (fy - cy).powi(2)).sqrt();
            if dist_c > radius + 1.0 {
                continue;
            }
            let bg_alpha = (radius + 0.8 - dist_c).clamp(0.0, 1.0);

            // Compute min distance to polyline segments
            let mut min_d = f32::MAX;
            for w in pts.windows(2) {
                let d = dist_point_to_seg((fx, fy), w[0], w[1]);
                if d < min_d {
                    min_d = d;
                }
            }
            let fg_cov = (half_w + 0.8 - min_d).clamp(0.0, 1.0);

            let r = (18.0 * (1.0 - fg_cov) + 241.0 * fg_cov) as u8;
            let g = (22.0 * (1.0 - fg_cov) + 243.0 * fg_cov) as u8;
            let b = (32.0 * (1.0 - fg_cov) + 247.0 * fg_cov) as u8;
            let a = (bg_alpha * 255.0) as u8;

            let idx = ((py * size + px) * 4) as usize;
            rgba[idx] = r;
            rgba[idx + 1] = g;
            rgba[idx + 2] = b;
            rgba[idx + 3] = a;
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
