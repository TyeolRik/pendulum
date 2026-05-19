//! Lagrangian 역학 기반 N중진자 운동 방정식.
//!
//! 일반화 좌표 θ₁…θₙ에 대해 `M(θ)·θ̈ = f(θ, θ̇)` 형태의
//! 운동 방정식을 구성하고, 가우스 소거법으로 각가속도 θ̈을 계산한다.

/// N중진자의 각가속도 θ̈을 계산한다.
///
/// Lagrangian 역학으로 유도된 운동 방정식 `M(θ)·θ̈ = f(θ, θ̇)`를
/// 가우스 소거(부분 피벗)로 풀어 각가속도 벡터를 반환한다.
///
/// # 인자
/// - `n`: 질점 개수
/// - `lengths`: 각 막대 길이 (cm)
/// - `masses`: 각 질점 질량 (kg)
/// - `g`: 중력가속도 (cm/s²)
/// - `theta`: 현재 각도 (rad)
/// - `omega`: 현재 각속도 (rad/s)
///
/// # 반환값
/// 각가속도 벡터 `Vec<f64>` (rad/s²), 길이 = n.
pub fn accelerations(
    n: usize,
    lengths: &[f64],
    masses: &[f64],
    g: f64,
    theta: &[f64],
    omega: &[f64],
) -> Vec<f64> {
    // tail_mass[i] = Σ_{k=i}^{n-1} masses[k]
    let mut tail_mass = vec![0.0; n];
    tail_mass[n - 1] = masses[n - 1];
    for i in (0..n - 1).rev() {
        tail_mass[i] = tail_mass[i + 1] + masses[i];
    }

    // 질량 행렬 M[i][j]
    let mut m = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..n {
            m[i][j] = tail_mass[i.max(j)] * lengths[i] * lengths[j] * (theta[i] - theta[j]).cos();
        }
    }

    // 힘 벡터 f[i] = 코리올리/원심력 + 중력 토크
    let mut f = vec![0.0; n];
    for i in 0..n {
        for j in 0..n {
            f[i] -= tail_mass[i.max(j)] * lengths[i] * lengths[j] * omega[j].powi(2) * (theta[i] - theta[j]).sin();
        }
        f[i] -= tail_mass[i] * g * lengths[i] * theta[i].sin();
    }

    gaussian_solve(&m, &f)
}

/// 가우스 소거법 (부분 피벗)으로 Ax = b를 풀어 x를 반환한다.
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
        // 부분 피벗: 최대 절대값 행 선택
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

        // 전방 소거
        for row in (col + 1)..n {
            let factor = aug[row][col] / pivot;
            #[allow(clippy::needless_range_loop)]
            for j in col..=n {
                aug[row][j] -= factor * aug[col][j];
            }
        }
    }

    // 후방 대입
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
