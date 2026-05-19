//! # pendulum-physics
//!
//! N중진자(N-pendulum) 물리 엔진 라이브러리.
//!
//! Lagrangian 역학으로 운동 방정식을 유도하고, 4차 Runge-Kutta(RK4)로
//! 시간 적분을 수행한다. GUI 의존성 없이 순수 수학 연산만 포함.
//!
//! # 사용 예시
//!
//! ```
//! use pendulum_physics::{PendulumSystem, State, positions};
//! use pendulum_physics::integrator::step;
//!
//! let system = PendulumSystem::new(vec![100.0, 80.0], vec![1.0, 0.5]);
//! let mut state = State {
//!     theta: vec![1.57, 1.57],  // 90° in radians
//!     omega: vec![0.0, 0.0],
//! };
//!
//! // Advance one step
//! state = step(&system, &state, 0.001);
//! let pts = positions(&system, &state);
//! ```

pub mod lagrangian;
pub mod integrator;

/// N중진자 시스템의 물리 파라미터.
///
/// 각 막대의 길이와 질점의 질량을 정의한다.
/// 중력가속도 `g`는 cm/s² 단위 (기본 980.0).
#[derive(Clone)]
pub struct PendulumSystem {
    /// 질점 개수
    pub n: usize,
    /// 각 막대 길이 (cm)
    pub lengths: Vec<f64>,
    /// 각 질점 질량 (kg)
    pub masses: Vec<f64>,
    /// 중력가속도 (cm/s², 기본 980.0)
    pub g: f64,
}

/// N중진자의 동적 상태 (각도 + 각속도).
///
/// `theta[i]`는 i번째 막대가 연직 아래 방향과 이루는 각도 (rad).
/// `omega[i]`는 i번째 막대의 각속도 (rad/s).
#[derive(Clone, Debug)]
pub struct State {
    /// 각 막대의 각도 (rad). 0 = 연직 아래.
    pub theta: Vec<f64>,
    /// 각 막대의 각속도 (rad/s)
    pub omega: Vec<f64>,
}

impl PendulumSystem {
    /// 새 N중진자 시스템 생성.
    ///
    /// # Panics
    /// `lengths`와 `masses`의 길이가 다르면 panic.
    pub fn new(lengths: Vec<f64>, masses: Vec<f64>) -> Self {
        let n = lengths.len();
        assert_eq!(n, masses.len());
        Self { n, lengths, masses, g: 980.0 }
    }
}

/// 각 질점의 (x, y) 물리 좌표를 계산한다.
///
/// 고정점(pivot)을 원점 (0, 0)으로, y축 아래쪽을 양수 방향으로 한다.
/// 단위는 cm.
///
/// # 반환값
/// `Vec<(f64, f64)>` — 각 질점의 (x, y) 좌표. 길이 = `system.n`.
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
