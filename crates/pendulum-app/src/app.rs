use eframe::egui;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AppState {
    Setup,
    Running,
    Paused,
}

pub struct PendulumApp {
    pub state: AppState,
}

impl Default for PendulumApp {
    fn default() -> Self {
        Self { state: AppState::Setup }
    }
}

impl eframe::App for PendulumApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.label("N-Pendulum Simulator - scaffolding");
        });
    }
}
