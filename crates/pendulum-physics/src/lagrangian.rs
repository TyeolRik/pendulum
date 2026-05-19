/// Compute angular accelerations θ̈ given current state.
/// Uses Lagrangian mechanics: M(θ)θ̈ = f(θ, θ̇)
pub fn accelerations(
    n: usize,
    lengths: &[f64],
    masses: &[f64],
    g: f64,
    theta: &[f64],
    omega: &[f64],
) -> Vec<f64> {
    // Will be implemented in Task 2
    vec![0.0; n]
}
