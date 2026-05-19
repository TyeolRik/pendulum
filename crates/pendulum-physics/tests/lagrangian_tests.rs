use pendulum_physics::lagrangian::accelerations;
use std::f64::consts::PI;

#[test]
fn single_pendulum_at_90_degrees() {
    // θ=π/2 (horizontal), ω=0 → θ̈ = -g/L * sin(θ) = -980/100 * 1.0 = -9.8
    let acc = accelerations(1, &[100.0], &[1.0], 980.0, &[PI / 2.0], &[0.0]);
    assert!((acc[0] - (-9.8)).abs() < 0.01, "got {}", acc[0]);
}

#[test]
fn single_pendulum_at_rest() {
    let acc = accelerations(1, &[100.0], &[1.0], 980.0, &[0.0], &[0.0]);
    assert!(acc[0].abs() < 1e-10, "got {}", acc[0]);
}

#[test]
fn double_pendulum_symmetric_initial() {
    // When θ₁=θ₂ and ω=0, M·α=f gives:
    // α₁ = -g/L * sin(θ), α₂ = 0 (second rod has no net torque relative to first)
    let theta = PI / 4.0;
    let acc = accelerations(2, &[100.0, 100.0], &[1.0, 1.0], 980.0, &[theta, theta], &[0.0, 0.0]);
    let expected_a0 = -980.0 / 100.0 * theta.sin();
    assert!((acc[0] - expected_a0).abs() < 1e-10, "acc[0]={}, expected={}", acc[0], expected_a0);
    assert!(acc[1].abs() < 1e-10, "acc[1]={}", acc[1]);
}
