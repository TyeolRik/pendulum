mod app;
mod ui;
mod canvas;
mod logger;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1024.0, 768.0]),
        ..Default::default()
    };
    eframe::run_native(
        "N-Pendulum Simulator",
        options,
        Box::new(|_cc| Ok(Box::new(app::PendulumApp::default()))),
    )
}
