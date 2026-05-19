use eframe::egui;
use crate::app::{AppState, PendulumApp};

pub fn draw_side_panel(ui: &mut egui::Ui, app: &mut PendulumApp) {
    ui.heading("N-Pendulum");
    ui.separator();

    let is_setup = app.app_state == AppState::Setup;

    // N input
    ui.horizontal(|ui| {
        ui.label("N:");
        if is_setup {
            let mut n = app.params.n;
            if ui.add(egui::Slider::new(&mut n, 1..=20)).changed() {
                app.params.n = n;
                app.params.lengths.resize(n, 100.0);
                app.params.masses.resize(n, 1.0);
                app.params.angles_deg.resize(n, 45.0);
            }
        } else {
            ui.label(format!("{}", app.params.n));
        }
    });
    ui.separator();

    // Per-node parameters
    egui::ScrollArea::vertical().max_height(400.0).show(ui, |ui| {
        for i in 0..app.params.n {
            ui.group(|ui| {
                ui.label(format!("Node {}", i + 1));
                ui.horizontal(|ui| {
                    ui.label("L(cm):");
                    if is_setup {
                        ui.add(egui::DragValue::new(&mut app.params.lengths[i]).speed(1.0).range(1.0..=1000.0));
                    } else {
                        ui.label(format!("{:.1}", app.params.lengths[i]));
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("M(kg):");
                    if is_setup {
                        ui.add(egui::DragValue::new(&mut app.params.masses[i]).speed(0.1).range(0.01..=100.0));
                    } else {
                        ui.label(format!("{:.2}", app.params.masses[i]));
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("θ(°):");
                    if is_setup {
                        ui.add(egui::DragValue::new(&mut app.params.angles_deg[i]).speed(1.0).range(-360.0..=360.0));
                    } else {
                        ui.label(format!("{:.1}", app.params.angles_deg[i]));
                    }
                });
            });
        }
    });

    ui.separator();
    ui.checkbox(&mut app.trail_infinite, "무한 궤적 누적");
    ui.separator();

    // Control buttons
    match app.app_state {
        AppState::Setup => {
            if ui.button("▶ 시작").clicked() {
                app.start_simulation();
            }
        }
        AppState::Running => {
            if ui.button("⏸ 일시정지").clicked() {
                app.app_state = AppState::Paused;
            }
        }
        AppState::Paused => {
            ui.horizontal(|ui| {
                if ui.button("▶ 재개").clicked() {
                    app.app_state = AppState::Running;
                }
                if ui.button("⏹ 리셋").clicked() {
                    app.reset();
                }
            });
        }
    }

    if let Some(err) = &app.error_msg {
        ui.separator();
        ui.colored_label(egui::Color32::RED, err.clone());
    }
    if let Some(logger) = &app.logger {
        ui.separator();
        ui.label(format!("Records: {}", logger.record_count()));
    }
}
