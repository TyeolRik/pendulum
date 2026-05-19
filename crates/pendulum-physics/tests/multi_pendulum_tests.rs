use pendulum_physics::{PendulumSystem, State, positions};
use pendulum_physics::integrator::step;
use std::f64::consts::PI;

fn energy(system: &PendulumSystem, state: &State) -> f64 {
    let pts = positions(system, state);
    let mut ke = 0.0;
    let mut vx = 0.0f64;
    let mut vy = 0.0f64;
    for i in 0..system.n {
        vx += system.lengths[i] * state.theta[i].cos() * state.omega[i];
        vy += -system.lengths[i] * state.theta[i].sin() * state.omega[i];
        ke += 0.5 * system.masses[i] * (vx * vx + vy * vy);
    }
    let mut pe = 0.0;
    for i in 0..system.n {
        pe -= system.masses[i] * system.g * pts[i].1;
    }
    ke + pe
}

#[test]
fn double_pendulum_energy_conservation() {
    let system = PendulumSystem::new(vec![100.0, 100.0], vec![1.0, 1.0]);
    let mut state = State { theta: vec![PI / 4.0, PI / 3.0], omega: vec![0.0, 0.0] };
    let e0 = energy(&system, &state);
    for _ in 0..5000 {
        state = step(&system, &state, 0.001);
    }
    let ef = energy(&system, &state);
    let drift = ((ef - e0) / e0.abs()).abs();
    assert!(drift < 0.001, "Energy drift: {:.6}%", drift * 100.0);
}

#[test]
fn triple_pendulum_energy_conservation() {
    let system = PendulumSystem::new(vec![80.0, 60.0, 40.0], vec![1.0, 0.8, 0.5]);
    let mut state = State { theta: vec![PI / 3.0, PI / 4.0, PI / 6.0], omega: vec![0.0, 0.0, 0.0] };
    let e0 = energy(&system, &state);
    for _ in 0..5000 {
        state = step(&system, &state, 0.001);
    }
    let ef = energy(&system, &state);
    let drift = ((ef - e0) / e0.abs()).abs();
    assert!(drift < 0.001, "Energy drift: {:.6}%", drift * 100.0);
}
