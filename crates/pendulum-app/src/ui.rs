use eframe::egui;
use crate::app::{AppState, PendulumApp};

pub fn draw_side_panel(ui: &mut egui::Ui, app: &mut PendulumApp) {
    ui.heading("N-Pendulum");
    ui.separator();

    let is_setup = app.app_state == AppState::Setup;

    ui.horizontal(|ui| {
        ui.label("N:");
        let mut n = app.params.n as u32;
        if ui.add_enabled(is_setup, egui::DragValue::new(&mut n).range(1..=20)).changed() {
            let new_n = n as usize;
            app.params.n = new_n;
            app.params.lengths.resize(new_n, 100.0);
            app.params.masses.resize(new_n, 1.0);
            app.params.angles_deg.resize(new_n, 45.0);
        }
    });
    ui.separator();

    egui::ScrollArea::vertical().max_height(400.0).show(ui, |ui| {
        for i in 0..app.params.n {
            ui.group(|ui| {
                ui.label(format!("Node {}", i + 1));
                ui.horizontal(|ui| {
                    ui.label("L(cm):");
                    ui.add_enabled(is_setup, egui::DragValue::new(&mut app.params.lengths[i]).speed(1.0).range(1.0..=1000.0));
                });
                ui.horizontal(|ui| {
                    ui.label("M(kg):");
                    ui.add_enabled(is_setup, egui::DragValue::new(&mut app.params.masses[i]).speed(0.1).range(0.01..=100.0));
                });
                ui.horizontal(|ui| {
                    ui.label("θ(°):");
                    ui.add_enabled(is_setup, egui::DragValue::new(&mut app.params.angles_deg[i]).speed(1.0).range(-360.0..=360.0));
                });
            });
        }
    });

    ui.separator();
    ui.checkbox(&mut app.trail_infinite, "무한 궤적 누적");
    ui.separator();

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
