use eframe::egui;
use pendulum_physics::{PendulumSystem, State, positions};
use pendulum_physics::integrator::step;
use crate::logger::Logger;
use crate::canvas;
use crate::ui;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AppState {
    Setup,
    Running,
    Paused,
}

pub struct SimParams {
    pub n: usize,
    pub lengths: Vec<f64>,
    pub masses: Vec<f64>,
    pub angles_deg: Vec<f64>,
}

impl Default for SimParams {
    fn default() -> Self {
        Self {
            n: 2,
            lengths: vec![100.0, 100.0],
            masses: vec![1.0, 1.0],
            angles_deg: vec![90.0, 90.0],
        }
    }
}

pub struct PendulumApp {
    pub app_state: AppState,
    pub params: SimParams,
    pub trail_infinite: bool,
    pub system: Option<PendulumSystem>,
    pub physics_state: Option<State>,
    pub trails: Vec<Vec<(f64, f64)>>,
    pub trail_times: Vec<Vec<f64>>,
    pub sim_time: f64,
    pub logger: Option<Logger>,
    pub error_msg: Option<String>,
}

impl Default for PendulumApp {
    fn default() -> Self {
        Self {
            app_state: AppState::Setup,
            params: SimParams::default(),
            trail_infinite: false,
            system: None,
            physics_state: None,
            trails: Vec::new(),
            trail_times: Vec::new(),
            sim_time: 0.0,
            logger: None,
            error_msg: None,
        }
    }
}

impl PendulumApp {
    pub fn start_simulation(&mut self) {
        let n = self.params.n;
        let system = PendulumSystem::new(
            self.params.lengths[..n].to_vec(),
            self.params.masses[..n].to_vec(),
        );
        let state = State {
            theta: self.params.angles_deg[..n].iter().map(|d| d.to_radians()).collect(),
            omega: vec![0.0; n],
        };
        self.trails = vec![Vec::new(); n];
        self.trail_times = vec![Vec::new(); n];
        self.sim_time = 0.0;
        self.logger = Logger::new().ok();
        self.system = Some(system);
        self.physics_state = Some(state);
        self.app_state = AppState::Running;
    }

    pub fn reset(&mut self) {
        if let Some(logger) = self.logger.take() {
            if let Err(e) = logger.flush() {
                self.error_msg = Some(format!("Log flush: {}", e));
            }
        }
        self.system = None;
        self.physics_state = None;
        self.trails.clear();
        self.trail_times.clear();
        self.sim_time = 0.0;
        self.app_state = AppState::Setup;
    }

    fn tick(&mut self) {
        if self.app_state != AppState::Running { return; }
        let Some(system) = &self.system else { return };
        let Some(state) = &self.physics_state else { return };

        let dt = 0.001;
        let mut s = state.clone();
        for _ in 0..16 {
            s = step(system, &s, dt);
            self.sim_time += dt;
            if s.theta.iter().any(|v| !v.is_finite()) || s.omega.iter().any(|v| !v.is_finite()) {
                self.error_msg = Some("수치 발산 감지".to_string());
                self.app_state = AppState::Paused;
                return;
            }
        }

        let pts = positions(system, &s);
        #[allow(clippy::needless_range_loop)]
        for i in 0..system.n {
            self.trails[i].push(pts[i]);
            self.trail_times[i].push(self.sim_time);
        }
        if !self.trail_infinite {
            let cutoff = self.sim_time - 5.0;
            for i in 0..system.n {
                while self.trail_times[i].first().is_some_and(|&t| t < cutoff) {
                    self.trail_times[i].remove(0);
                    self.trails[i].remove(0);
                }
            }
        }
        if let Some(logger) = &mut self.logger {
            logger.record(&pts);
        }
        self.physics_state = Some(s);
    }
}

impl eframe::App for PendulumApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.tick();
        egui::SidePanel::left("controls").min_width(250.0).show(ctx, |ui| {
            ui::draw_side_panel(ui, self);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            canvas::draw_canvas(ui, self);
        });
        if self.app_state == AppState::Running {
            ctx.request_repaint();
        }
    }
}
