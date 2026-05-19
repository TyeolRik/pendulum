pub mod lagrangian;
pub mod integrator;

/// N-pendulum system parameters.
#[derive(Clone)]
pub struct PendulumSystem {
    pub n: usize,
    pub lengths: Vec<f64>,  // cm
    pub masses: Vec<f64>,   // kg
    pub g: f64,             // cm/s² (default 980.0)
}

/// Dynamic state of the pendulum.
#[derive(Clone, Debug)]
pub struct State {
    pub theta: Vec<f64>,  // rad, 0 = straight down
    pub omega: Vec<f64>,  // rad/s
}

impl PendulumSystem {
    pub fn new(lengths: Vec<f64>, masses: Vec<f64>) -> Self {
        let n = lengths.len();
        assert_eq!(n, masses.len());
        Self { n, lengths, masses, g: 980.0 }
    }
}

/// Compute (x, y) positions of each mass in cm. Origin = pivot, y positive downward.
pub fn positions(system: &PendulumSystem, state: &State) -> Vec<(f64, f64)> {
    let mut pts = Vec::with_capacity(system.n);
    let mut x = 0.0;
    let mut y = 0.0;
    for i in 0..system.n {
        x += system.lengths[i] * state.theta[i].sin();
        y += system.lengths[i] * state.theta[i].cos();
        pts.push((x, y));
    }
    pts
}
