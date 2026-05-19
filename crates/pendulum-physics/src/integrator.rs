use crate::{PendulumSystem, State};
use crate::lagrangian::accelerations;

/// Advance state by dt using 4th-order Runge-Kutta.
pub fn step(system: &PendulumSystem, state: &State, dt: f64) -> State {
    let n = system.n;

    let deriv = |theta: &[f64], omega: &[f64]| -> (Vec<f64>, Vec<f64>) {
        let alpha = accelerations(n, &system.lengths, &system.masses, system.g, theta, omega);
        (omega.to_vec(), alpha)
    };

    let (k1_t, k1_o) = deriv(&state.theta, &state.omega);

    let t2: Vec<f64> = (0..n).map(|i| state.theta[i] + 0.5 * dt * k1_t[i]).collect();
    let o2: Vec<f64> = (0..n).map(|i| state.omega[i] + 0.5 * dt * k1_o[i]).collect();
    let (k2_t, k2_o) = deriv(&t2, &o2);

    let t3: Vec<f64> = (0..n).map(|i| state.theta[i] + 0.5 * dt * k2_t[i]).collect();
    let o3: Vec<f64> = (0..n).map(|i| state.omega[i] + 0.5 * dt * k2_o[i]).collect();
    let (k3_t, k3_o) = deriv(&t3, &o3);

    let t4: Vec<f64> = (0..n).map(|i| state.theta[i] + dt * k3_t[i]).collect();
    let o4: Vec<f64> = (0..n).map(|i| state.omega[i] + dt * k3_o[i]).collect();
    let (k4_t, k4_o) = deriv(&t4, &o4);

    State {
        theta: (0..n).map(|i| state.theta[i] + (dt / 6.0) * (k1_t[i] + 2.0 * k2_t[i] + 2.0 * k3_t[i] + k4_t[i])).collect(),
        omega: (0..n).map(|i| state.omega[i] + (dt / 6.0) * (k1_o[i] + 2.0 * k2_o[i] + 2.0 * k3_o[i] + k4_o[i])).collect(),
    }
}
