use eframe::egui::{self, Color32, Pos2, Stroke};
use pendulum_physics::positions;
use crate::app::{AppState, PendulumApp};

fn node_color(index: usize, total: usize) -> Color32 {
    let hue = (index as f32) / (total.max(1) as f32);
    let (r, g, b) = hsv_to_rgb(hue, 0.9, 0.9);
    Color32::from_rgb(r, g, b)
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (u8, u8, u8) {
    let i = (h * 6.0).floor() as i32;
    let f = h * 6.0 - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    let (r, g, b) = match i % 6 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    ((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8)
}

pub fn draw_canvas(ui: &mut egui::Ui, app: &mut PendulumApp) {
    let available = ui.available_size();
    let (response, painter) = ui.allocate_painter(available, egui::Sense::click_and_drag());
    let rect = response.rect;
    let pivot = Pos2::new(rect.center().x, rect.top() + 50.0);

    let total_length: f64 = app.params.lengths[..app.params.n].iter().sum();
    let max_extent = ((rect.height() - 100.0) as f64).min((rect.width() - 100.0) as f64 / 2.0);
    let scale = if total_length > 0.0 { max_extent / total_length } else { 1.0 };

    let to_screen = |x: f64, y: f64| -> Pos2 {
        Pos2::new(pivot.x + (x * scale) as f32, pivot.y + (y * scale) as f32)
    };

    painter.circle_filled(pivot, 5.0, Color32::GRAY);

    let n = app.params.n;
    let current_pts: Vec<(f64, f64)> = if let (Some(sys), Some(st)) = (&app.system, &app.physics_state) {
        positions(sys, st)
    } else {
        let mut pts = Vec::new();
        let (mut x, mut y) = (0.0, 0.0);
        for i in 0..n {
            let th = app.params.angles_deg[i].to_radians();
            x += app.params.lengths[i] * th.sin();
            y += app.params.lengths[i] * th.cos();
            pts.push((x, y));
        }
        pts
    };

    // Trails
    for i in 0..n.min(app.trails.len()) {
        let color = node_color(i, n);
        for (j, &(tx, ty)) in app.trails[i].iter().enumerate() {
            let alpha = if app.trail_infinite {
                200u8
            } else {
                let age = app.sim_time - app.trail_times[i][j];
                ((1.0 - age / 5.0).clamp(0.0, 1.0) * 200.0) as u8
            };
            let c = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha);
            painter.circle_filled(to_screen(tx, ty), 1.5, c);
        }
    }

    // Pendulum
    let mut prev = pivot;
    #[allow(clippy::needless_range_loop)]
    for i in 0..n.min(current_pts.len()) {
        let pos = to_screen(current_pts[i].0, current_pts[i].1);
        let color = node_color(i, n);
        painter.line_segment([prev, pos], Stroke::new(2.0, Color32::DARK_GRAY));
        painter.circle_filled(pos, 8.0, color);
        painter.circle_stroke(pos, 8.0, Stroke::new(1.0, Color32::BLACK));
        prev = pos;
    }

    // Mouse drag in Setup
    if app.app_state == AppState::Setup && response.dragged() {
        if let Some(ptr) = response.interact_pointer_pos() {
            // Find closest node
            let mut best: Option<usize> = None;
            let mut best_dist = 30.0f32;
            let (mut px, mut py) = (0.0f64, 0.0f64);
            for i in 0..n {
                let th = app.params.angles_deg[i].to_radians();
                px += app.params.lengths[i] * th.sin();
                py += app.params.lengths[i] * th.cos();
                let sp = to_screen(px, py);
                let d = sp.distance(ptr);
                if d < best_dist {
                    best_dist = d;
                    best = Some(i);
                }
            }
            if let Some(idx) = best {
                // Parent position
                let (mut ppx, mut ppy) = (0.0f64, 0.0f64);
                for i in 0..idx {
                    let th = app.params.angles_deg[i].to_radians();
                    ppx += app.params.lengths[i] * th.sin();
                    ppy += app.params.lengths[i] * th.cos();
                }
                let parent_screen = to_screen(ppx, ppy);
                let dx = ptr.x - parent_screen.x;
                let dy = ptr.y - parent_screen.y;
                app.params.angles_deg[idx] = (dx as f64).atan2(dy as f64).to_degrees();
            }
        }
    }
}
