/// Compute angular accelerations θ̈ for an N-pendulum.
/// M(θ)θ̈ = f(θ, θ̇), solved via Gaussian elimination.
pub fn accelerations(
    n: usize,
    lengths: &[f64],
    masses: &[f64],
    g: f64,
    theta: &[f64],
    omega: &[f64],
) -> Vec<f64> {
    let mut tail_mass = vec![0.0; n];
    tail_mass[n - 1] = masses[n - 1];
    for i in (0..n - 1).rev() {
        tail_mass[i] = tail_mass[i + 1] + masses[i];
    }

    // Mass matrix M[i][j]
    let mut m = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..n {
            m[i][j] = tail_mass[i.max(j)] * lengths[i] * lengths[j] * (theta[i] - theta[j]).cos();
        }
    }

    // Force vector f[i]
    let mut f = vec![0.0; n];
    for i in 0..n {
        for j in 0..n {
            f[i] += tail_mass[i.max(j)] * lengths[i] * lengths[j] * omega[j].powi(2) * (theta[i] - theta[j]).sin();
        }
        f[i] -= tail_mass[i] * g * lengths[i] * theta[i].sin();
    }

    gaussian_solve(&m, &f)
}

fn gaussian_solve(a: &[Vec<f64>], b: &[f64]) -> Vec<f64> {
    let n = b.len();
    let mut aug: Vec<Vec<f64>> = (0..n)
        .map(|i| {
            let mut row = a[i].clone();
            row.push(b[i]);
            row
        })
        .collect();

    for col in 0..n {
        let mut max_row = col;
        for row in (col + 1)..n {
            if aug[row][col].abs() > aug[max_row][col].abs() {
                max_row = row;
            }
        }
        aug.swap(col, max_row);

        let pivot = aug[col][col];
        if pivot.abs() < 1e-15 {
            return vec![0.0; n];
        }

        for row in (col + 1)..n {
            let factor = aug[row][col] / pivot;
            #[allow(clippy::needless_range_loop)]
            for j in col..=n {
                aug[row][j] -= factor * aug[col][j];
            }
        }
    }

    let mut x = vec![0.0; n];
    for i in (0..n).rev() {
        let mut sum = aug[i][n];
        for j in (i + 1)..n {
            sum -= aug[i][j] * x[j];
        }
        x[i] = sum / aug[i][i];
    }
    x
}
