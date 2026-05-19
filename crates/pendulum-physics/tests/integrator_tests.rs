use pendulum_physics::{PendulumSystem, State, positions};
use pendulum_physics::integrator::step;
use std::f64::consts::PI;

fn total_energy(system: &PendulumSystem, state: &State) -> f64 {
    let pts = positions(system, state);
    let mut ke = 0.0;
    let mut pe = 0.0;
    let mut vx = 0.0;
    let mut vy = 0.0;
    for i in 0..system.n {
        let dx = system.lengths[i] * state.theta[i].cos() * state.omega[i];
        let dy = -system.lengths[i] * state.theta[i].sin() * state.omega[i];
        vx += dx;
        vy += dy;
        ke += 0.5 * system.masses[i] * (vx * vx + vy * vy);
    }
    for i in 0..system.n {
        pe -= system.masses[i] * system.g * pts[i].1;
    }
    ke + pe
}

#[test]
fn single_pendulum_energy_conservation() {
    let system = PendulumSystem::new(vec![100.0], vec![1.0]);
    let mut state = State { theta: vec![PI / 3.0], omega: vec![0.0] };
    let e0 = total_energy(&system, &state);
    for _ in 0..1000 {
        state = step(&system, &state, 0.001);
    }
    let e1 = total_energy(&system, &state);
    let drift = ((e1 - e0) / e0).abs();
    assert!(drift < 0.001, "Energy drift: {:.6}%", drift * 100.0);
}

#[test]
fn single_pendulum_period() {
    let system = PendulumSystem::new(vec![100.0], vec![1.0]);
    let mut state = State { theta: vec![0.1], omega: vec![0.0] };
    let dt = 0.0001;
    let expected_period = 2.0 * PI * (100.0_f64 / 980.0).sqrt();
    let mut last_theta = state.theta[0];
    let mut zero_crossings = Vec::new();
    let mut t = 0.0;
    let steps = ((expected_period * 3.0) / dt) as usize;
    for _ in 0..steps {
        state = step(&system, &state, dt);
        t += dt;
        if last_theta < 0.0 && state.theta[0] >= 0.0 {
            zero_crossings.push(t);
        }
        last_theta = state.theta[0];
    }
    assert!(zero_crossings.len() >= 2, "Not enough crossings: {:?}", zero_crossings);
    let measured_period = zero_crossings[1] - zero_crossings[0];
    let error = ((measured_period - expected_period) / expected_period).abs();
    assert!(error < 0.01, "Period error: {:.4}%, expected {}, got {}", error * 100.0, expected_period, measured_period);
}
