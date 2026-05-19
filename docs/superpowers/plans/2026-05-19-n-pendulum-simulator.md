# N중진자 시뮬레이터 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Rust로 N중진자 실시간 시뮬레이션 + 시각화 + JSON 로그 기록 데스크톱 앱 구축

**Architecture:** Cargo workspace with two crates — `pendulum-physics` (pure math, no deps) provides Lagrangian mechanics + RK4 integration, `pendulum-app` (eframe GUI) consumes it for real-time rendering, user input, and JSON logging.

**Tech Stack:** Rust, eframe/egui 0.31.x, serde + serde_json, chrono

---

## File Structure

```
pendulum/
├── Cargo.toml                          # workspace definition
├── README.md                           # project vision + PRNG TODO
├── logs/.gitkeep                       # log output directory
├── .gitignore                          # add logs/*.json
├── crates/
│   ├── pendulum-physics/
│   │   ├── Cargo.toml                  # no external deps
│   │   └── src/
│   │       ├── lib.rs                  # public API: PendulumSystem, State, positions()
│   │       ├── lagrangian.rs           # mass matrix M(θ), force vector f(θ,θ̇), accelerations()
│   │       └── integrator.rs           # RK4 step()
│   └── pendulum-app/
│       ├── Cargo.toml                  # deps: pendulum-physics, eframe, serde, serde_json, chrono
│       └── src/
│           ├── main.rs                 # eframe entry point
│           ├── app.rs                  # PendulumApp struct, eframe::App impl, state machine
│           ├── ui.rs                   # side panel: inputs, buttons, toggles
│           ├── canvas.rs               # custom painting: pendulum, trails, drag interaction
│           └── logger.rs               # JSON log buffer + file write
```

---

### Task 1: Workspace Scaffolding + README

**Files:**
- Create: `Cargo.toml`
- Create: `crates/pendulum-physics/Cargo.toml`
- Create: `crates/pendulum-physics/src/lib.rs`
- Create: `crates/pendulum-app/Cargo.toml`
- Create: `crates/pendulum-app/src/main.rs`
- Modify: `README.md`
- Modify: `.gitignore`
- Create: `logs/.gitkeep`

- [ ] **Step 1: Create workspace Cargo.toml**

```toml
[workspace]
resolver = "2"
members = ["crates/pendulum-physics", "crates/pendulum-app"]
```

- [ ] **Step 2: Create pendulum-physics Cargo.toml**

```toml
[package]
name = "pendulum-physics"
version = "0.1.0"
edition = "2021"

[dependencies]
```

- [ ] **Step 3: Create pendulum-physics src/lib.rs with placeholder**

```rust
pub mod lagrangian;
pub mod integrator;

/// N-pendulum system parameters.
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
```

- [ ] **Step 4: Create pendulum-physics src/lagrangian.rs stub**

```rust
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
```

- [ ] **Step 5: Create pendulum-physics src/integrator.rs stub**

```rust
use crate::{PendulumSystem, State};

/// Advance state by dt using RK4.
pub fn step(system: &PendulumSystem, state: &State, dt: f64) -> State {
    // Will be implemented in Task 3
    state.clone()
}
```

- [ ] **Step 6: Create pendulum-app Cargo.toml**

```toml
[package]
name = "pendulum-app"
version = "0.1.0"
edition = "2021"

[dependencies]
pendulum-physics = { path = "../pendulum-physics" }
eframe = "0.31"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
chrono = "0.4"
```

- [ ] **Step 7: Create pendulum-app src/main.rs minimal**

```rust
mod app;
mod ui;
mod canvas;
mod logger;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1024.0, 768.0]),
        ..Default::default()
    };
    eframe::run_native(
        "N-Pendulum Simulator",
        options,
        Box::new(|_cc| Ok(Box::new(app::PendulumApp::default()))),
    )
}
```

- [ ] **Step 8: Create pendulum-app src/app.rs minimal**

```rust
use eframe::egui;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AppState {
    Setup,
    Running,
    Paused,
}

pub struct PendulumApp {
    pub state: AppState,
}

impl Default for PendulumApp {
    fn default() -> Self {
        Self { state: AppState::Setup }
    }
}

impl eframe::App for PendulumApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.label("N-Pendulum Simulator - scaffolding");
        });
    }
}
```

- [ ] **Step 9: Create empty module files for ui, canvas, logger**

`crates/pendulum-app/src/ui.rs`:
```rust
// UI side panel - implemented in Task 5
```

`crates/pendulum-app/src/canvas.rs`:
```rust
// Canvas rendering - implemented in Task 6
```

`crates/pendulum-app/src/logger.rs`:
```rust
// JSON logger - implemented in Task 7
```

- [ ] **Step 10: Update README.md**

```markdown
# pendulum

N중진자(N-pendulum) 실시간 시뮬레이터.

## Purpose

N중진자의 카오스적 운동을 시뮬레이션하고 시각화하며, 각 질점의 물리 좌표를 JSON으로 기록한다.

## TODO

- [ ] PRNG 실험: N중진자 좌표 로그를 이용한 의사 난수 생성기 구현 (`crates/pendulum-prng/`)

## Build

```bash
# WSL Fedora 시스템 패키지
sudo dnf install libxcb-devel libxkbcommon-devel mesa-libGL-devel

# 빌드 & 실행
cargo run -p pendulum-app
```

## Structure

- `crates/pendulum-physics/` — 순수 물리 엔진 (Lagrangian + RK4)
- `crates/pendulum-app/` — eframe GUI 앱
- `logs/` — 시뮬레이션 JSON 로그 출력
```

- [ ] **Step 11: Update .gitignore and create logs/.gitkeep**

Append to `.gitignore`:
```
logs/*.json
```

Create empty `logs/.gitkeep`.

- [ ] **Step 12: Verify workspace builds**

Run: `cargo build --workspace`
Expected: Compiles successfully with no errors.

- [ ] **Step 13: Commit**

```bash
git add -A
git commit -m "feat: scaffold workspace with pendulum-physics and pendulum-app crates"
```

---

### Task 2: Lagrangian Mechanics (운동 방정식)

**Files:**
- Modify: `crates/pendulum-physics/src/lagrangian.rs`
- Create: `crates/pendulum-physics/tests/lagrangian_tests.rs`

- [ ] **Step 1: Write failing test for single pendulum acceleration**

`crates/pendulum-physics/tests/lagrangian_tests.rs`:
```rust
use pendulum_physics::lagrangian::accelerations;
use std::f64::consts::PI;

#[test]
fn single_pendulum_at_90_degrees() {
    // Single pendulum at θ=π/2 (horizontal), ω=0
    // Expected: θ̈ = -g/L * sin(θ) = -980/100 * 1.0 = -9.8 rad/s²
    let acc = accelerations(1, &[100.0], &[1.0], 980.0, &[PI / 2.0], &[0.0]);
    assert!((acc[0] - (-9.8)).abs() < 0.01, "got {}", acc[0]);
}

#[test]
fn single_pendulum_at_rest() {
    // θ=0 (hanging straight down), ω=0 → no acceleration
    let acc = accelerations(1, &[100.0], &[1.0], 980.0, &[0.0], &[0.0]);
    assert!(acc[0].abs() < 1e-10, "got {}", acc[0]);
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p pendulum-physics --test lagrangian_tests`
Expected: FAIL (stub returns 0.0 for 90-degree case)

- [ ] **Step 3: Implement accelerations() with full Lagrangian**

`crates/pendulum-physics/src/lagrangian.rs`:
```rust
/// Compute angular accelerations θ̈ for an N-pendulum.
///
/// Uses Lagrangian mechanics. The mass matrix M and force vector f are:
///   M[i][j] = Σ_{k=max(i,j)}^{n-1} m_k * l_i * l_j * cos(θ_i - θ_j)
///   f[i] = -Σ_{j=0}^{n-1} (Σ_{k=max(i,j)}^{n-1} m_k) * l_i * l_j * ω_j² * sin(θ_i - θ_j)
///           - (Σ_{k=i}^{n-1} m_k) * g * l_i * sin(θ_i)
///
/// Then θ̈ = M⁻¹ f, solved via Gaussian elimination.
pub fn accelerations(
    n: usize,
    lengths: &[f64],
    masses: &[f64],
    g: f64,
    theta: &[f64],
    omega: &[f64],
) -> Vec<f64> {
    // Compute cumulative mass sums: tail_mass[i] = Σ_{k=i}^{n-1} m_k
    let mut tail_mass = vec![0.0; n];
    tail_mass[n - 1] = masses[n - 1];
    for i in (0..n - 1).rev() {
        tail_mass[i] = tail_mass[i + 1] + masses[i];
    }

    // Build mass matrix M (n x n)
    let mut m_matrix = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..n {
            let k_start = i.max(j);
            let mass_sum = tail_mass[k_start];
            m_matrix[i][j] = mass_sum * lengths[i] * lengths[j] * (theta[i] - theta[j]).cos();
        }
    }

    // Build force vector f (n)
    let mut f = vec![0.0; n];
    for i in 0..n {
        // Coriolis/centrifugal terms
        for j in 0..n {
            let k_start = i.max(j);
            let mass_sum = tail_mass[k_start];
            f[i] += mass_sum * lengths[i] * lengths[j] * omega[j].powi(2) * (theta[i] - theta[j]).sin();
        }
        // Gravity term
        f[i] -= tail_mass[i] * g * lengths[i] * theta[i].sin();
    }

    // Solve M * alpha = f via Gaussian elimination with partial pivoting
    gaussian_solve(&m_matrix, &f)
}

fn gaussian_solve(a: &[Vec<f64>], b: &[f64]) -> Vec<f64> {
    let n = b.len();
    // Augmented matrix
    let mut aug: Vec<Vec<f64>> = (0..n)
        .map(|i| {
            let mut row = a[i].clone();
            row.push(b[i]);
            row
        })
        .collect();

    // Forward elimination with partial pivoting
    for col in 0..n {
        // Find pivot
        let mut max_row = col;
        let mut max_val = aug[col][col].abs();
        for row in (col + 1)..n {
            if aug[row][col].abs() > max_val {
                max_val = aug[row][col].abs();
                max_row = row;
            }
        }
        aug.swap(col, max_row);

        let pivot = aug[col][col];
        if pivot.abs() < 1e-15 {
            return vec![0.0; n]; // Degenerate case
        }

        for row in (col + 1)..n {
            let factor = aug[row][col] / pivot;
            for j in col..=n {
                aug[row][j] -= factor * aug[col][j];
            }
        }
    }

    // Back substitution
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
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p pendulum-physics --test lagrangian_tests`
Expected: 2 tests PASS

- [ ] **Step 5: Add double pendulum symmetry test**

Append to `crates/pendulum-physics/tests/lagrangian_tests.rs`:
```rust
#[test]
fn double_pendulum_symmetric_initial() {
    // Two identical pendulums at same angle → first mass has smaller acceleration
    // (it carries more inertia from the second mass)
    let acc = accelerations(2, &[100.0, 100.0], &[1.0, 1.0], 980.0, &[PI / 4.0, PI / 4.0], &[0.0, 0.0]);
    // When both at same angle with same lengths/masses:
    // Both should have same acceleration (symmetric config)
    assert!((acc[0] - acc[1]).abs() < 1e-10, "acc[0]={}, acc[1]={}", acc[0], acc[1]);
}
```

- [ ] **Step 6: Run all physics tests**

Run: `cargo test -p pendulum-physics`
Expected: All PASS

- [ ] **Step 7: Commit**

```bash
git add -A
git commit -m "feat(physics): implement Lagrangian mechanics for N-pendulum"
```

---

### Task 3: RK4 Integrator

**Files:**
- Modify: `crates/pendulum-physics/src/integrator.rs`
- Create: `crates/pendulum-physics/tests/integrator_tests.rs`

- [ ] **Step 1: Write failing test for energy conservation**

`crates/pendulum-physics/tests/integrator_tests.rs`:
```rust
use pendulum_physics::{PendulumSystem, State, positions};
use pendulum_physics::integrator::step;
use std::f64::consts::PI;

fn total_energy(system: &PendulumSystem, state: &State) -> f64 {
    let pts = positions(system, state);
    let mut ke = 0.0;
    let mut pe = 0.0;

    // Compute velocities from omega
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
        // PE = -m*g*y (y positive downward, so lower = less PE)
        pe -= system.masses[i] * system.g * pts[i].1;
    }

    ke + pe
}

#[test]
fn single_pendulum_energy_conservation() {
    let system = PendulumSystem::new(vec![100.0], vec![1.0]);
    let mut state = State {
        theta: vec![PI / 3.0],
        omega: vec![0.0],
    };

    let e0 = total_energy(&system, &state);
    let dt = 0.001;

    for _ in 0..1000 {
        state = step(&system, &state, dt);
    }

    let e1 = total_energy(&system, &state);
    let drift = ((e1 - e0) / e0).abs();
    assert!(drift < 0.001, "Energy drift: {:.6}%", drift * 100.0);
}

#[test]
fn single_pendulum_period() {
    // Small angle: period ≈ 2π√(L/g) = 2π√(100/980) ≈ 2.007s
    let system = PendulumSystem::new(vec![100.0], vec![1.0]);
    let mut state = State {
        theta: vec![0.1], // small angle ~5.7°
        omega: vec![0.0],
    };

    let dt = 0.0001;
    let expected_period = 2.0 * PI * (100.0_f64 / 980.0).sqrt();
    let mut last_theta = state.theta[0];
    let mut zero_crossings = Vec::new();
    let mut t = 0.0;

    // Run for 3 periods
    let steps = ((expected_period * 3.0) / dt) as usize;
    for _ in 0..steps {
        state = step(&system, &state, dt);
        t += dt;
        // Detect positive-going zero crossing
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
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p pendulum-physics --test integrator_tests`
Expected: FAIL (stub returns clone of input, energy never changes, no period)

- [ ] **Step 3: Implement RK4 integrator**

`crates/pendulum-physics/src/integrator.rs`:
```rust
use crate::{PendulumSystem, State};
use crate::lagrangian::accelerations;

/// Advance state by dt using 4th-order Runge-Kutta.
pub fn step(system: &PendulumSystem, state: &State, dt: f64) -> State {
    let n = system.n;

    // State vector: [theta_0..theta_n, omega_0..omega_n]
    // Derivative: [omega_0..omega_n, alpha_0..alpha_n]

    let deriv = |theta: &[f64], omega: &[f64]| -> (Vec<f64>, Vec<f64>) {
        let alpha = accelerations(n, &system.lengths, &system.masses, system.g, theta, omega);
        (omega.to_vec(), alpha)
    };

    // k1
    let (k1_theta, k1_omega) = deriv(&state.theta, &state.omega);

    // k2
    let theta2: Vec<f64> = (0..n).map(|i| state.theta[i] + 0.5 * dt * k1_theta[i]).collect();
    let omega2: Vec<f64> = (0..n).map(|i| state.omega[i] + 0.5 * dt * k1_omega[i]).collect();
    let (k2_theta, k2_omega) = deriv(&theta2, &omega2);

    // k3
    let theta3: Vec<f64> = (0..n).map(|i| state.theta[i] + 0.5 * dt * k2_theta[i]).collect();
    let omega3: Vec<f64> = (0..n).map(|i| state.omega[i] + 0.5 * dt * k2_omega[i]).collect();
    let (k3_theta, k3_omega) = deriv(&theta3, &omega3);

    // k4
    let theta4: Vec<f64> = (0..n).map(|i| state.theta[i] + dt * k3_theta[i]).collect();
    let omega4: Vec<f64> = (0..n).map(|i| state.omega[i] + dt * k3_omega[i]).collect();
    let (k4_theta, k4_omega) = deriv(&theta4, &omega4);

    // Combine
    let theta_new: Vec<f64> = (0..n)
        .map(|i| {
            state.theta[i] + (dt / 6.0) * (k1_theta[i] + 2.0 * k2_theta[i] + 2.0 * k3_theta[i] + k4_theta[i])
        })
        .collect();
    let omega_new: Vec<f64> = (0..n)
        .map(|i| {
            state.omega[i] + (dt / 6.0) * (k1_omega[i] + 2.0 * k2_omega[i] + 2.0 * k3_omega[i] + k4_omega[i])
        })
        .collect();

    State {
        theta: theta_new,
        omega: omega_new,
    }
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p pendulum-physics --test integrator_tests`
Expected: 2 tests PASS

- [ ] **Step 5: Commit**

```bash
git add -A
git commit -m "feat(physics): implement RK4 integrator with energy conservation"
```

---

### Task 4: JSON Logger

**Files:**
- Modify: `crates/pendulum-app/src/logger.rs`

- [ ] **Step 1: Implement logger**

`crates/pendulum-app/src/logger.rs`:
```rust
use chrono::Local;
use serde_json::{json, Value};
use std::fs;
use std::io::Write;
use std::path::PathBuf;

pub struct Logger {
    buffer: Vec<Value>,
    file_path: PathBuf,
}

impl Logger {
    pub fn new() -> Result<Self, String> {
        let dir = PathBuf::from("logs");
        fs::create_dir_all(&dir).map_err(|e| format!("Failed to create logs dir: {}", e))?;

        let filename = Local::now().format("%Y%m%d-%H%M%S").to_string();
        let file_path = dir.join(format!("{}.json", filename));

        Ok(Self {
            buffer: Vec::new(),
            file_path,
        })
    }

    pub fn record(&mut self, positions: &[(f64, f64)]) {
        let time = Local::now().format("%Y-%m-%dT%H:%M:%S%.3f").to_string();
        let mut entry = serde_json::Map::new();
        entry.insert("time".to_string(), json!(time));
        for (i, (x, y)) in positions.iter().enumerate() {
            let key = format!("node{}", i + 1);
            entry.insert(key, json!([*x, *y]));
        }
        self.buffer.push(Value::Object(entry));
    }

    pub fn flush(&self) -> Result<(), String> {
        let json = serde_json::to_string_pretty(&self.buffer)
            .map_err(|e| format!("JSON serialize error: {}", e))?;
        let mut file = fs::File::create(&self.file_path)
            .map_err(|e| format!("File create error: {}", e))?;
        file.write_all(json.as_bytes())
            .map_err(|e| format!("File write error: {}", e))?;
        Ok(())
    }

    pub fn file_path(&self) -> &PathBuf {
        &self.file_path
    }

    pub fn record_count(&self) -> usize {
        self.buffer.len()
    }
}
```

- [ ] **Step 2: Verify it compiles**

Run: `cargo build -p pendulum-app`
Expected: Compiles successfully.

- [ ] **Step 3: Commit**

```bash
git add -A
git commit -m "feat(app): implement JSON logger for simulation coordinates"
```

---

### Task 5: UI Side Panel (입력 폼 + 컨트롤)

**Files:**
- Modify: `crates/pendulum-app/src/ui.rs`
- Modify: `crates/pendulum-app/src/app.rs`

- [ ] **Step 1: Expand app.rs with full state**

`crates/pendulum-app/src/app.rs`:
```rust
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

pub struct TrailConfig {
    pub infinite: bool,
}

pub struct PendulumApp {
    pub app_state: AppState,
    pub params: SimParams,
    pub trail_config: TrailConfig,
    pub system: Option<PendulumSystem>,
    pub physics_state: Option<State>,
    pub trails: Vec<Vec<(f64, f64)>>,  // per-node trail points
    pub trail_times: Vec<Vec<f64>>,     // timestamps for fade
    pub sim_time: f64,
    pub logger: Option<Logger>,
    pub error_msg: Option<String>,
}

impl Default for PendulumApp {
    fn default() -> Self {
        Self {
            app_state: AppState::Setup,
            params: SimParams::default(),
            trail_config: TrailConfig { infinite: false },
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
        let system = PendulumSystem::new(
            self.params.lengths[..self.params.n].to_vec(),
            self.params.masses[..self.params.n].to_vec(),
        );
        let theta: Vec<f64> = self.params.angles_deg[..self.params.n]
            .iter()
            .map(|d| d.to_radians())
            .collect();
        let omega = vec![0.0; self.params.n];
        let state = State { theta, omega };

        self.trails = vec![Vec::new(); self.params.n];
        self.trail_times = vec![Vec::new(); self.params.n];
        self.sim_time = 0.0;

        match Logger::new() {
            Ok(logger) => self.logger = Some(logger),
            Err(e) => self.error_msg = Some(format!("Logger: {}", e)),
        }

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

    pub fn tick(&mut self) {
        if self.app_state != AppState::Running {
            return;
        }
        let Some(system) = &self.system else { return };
        let Some(state) = &self.physics_state else { return };

        let dt = 0.001;
        let steps_per_frame = 16;
        let mut new_state = state.clone();

        for _ in 0..steps_per_frame {
            new_state = step(system, &new_state, dt);
            self.sim_time += dt;

            // Check for NaN/Inf
            if new_state.theta.iter().any(|v| !v.is_finite())
                || new_state.omega.iter().any(|v| !v.is_finite())
            {
                self.error_msg = Some("수치 발산 감지. 시뮬레이션 일시정지.".to_string());
                self.app_state = AppState::Paused;
                return;
            }
        }

        let pts = positions(system, &new_state);

        // Record trail
        for i in 0..system.n {
            self.trails[i].push(pts[i]);
            self.trail_times[i].push(self.sim_time);
        }

        // Prune old trail points (fade mode: keep last 5 seconds)
        if !self.trail_config.infinite {
            let cutoff = self.sim_time - 5.0;
            for i in 0..system.n {
                while let Some(&t) = self.trail_times[i].first() {
                    if t < cutoff {
                        self.trail_times[i].remove(0);
                        self.trails[i].remove(0);
                    } else {
                        break;
                    }
                }
            }
        }

        // Log
        if let Some(logger) = &mut self.logger {
            logger.record(&pts);
        }

        self.physics_state = Some(new_state);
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

        // Request continuous repaint while running
        if self.app_state == AppState::Running {
            ctx.request_repaint();
        }
    }
}
```

- [ ] **Step 2: Implement ui.rs**

`crates/pendulum-app/src/ui.rs`:
```rust
use eframe::egui;
use crate::app::{AppState, PendulumApp};

pub fn draw_side_panel(ui: &mut egui::Ui, app: &mut PendulumApp) {
    ui.heading("N-Pendulum");
    ui.separator();

    let is_setup = app.app_state == AppState::Setup;

    // N input
    ui.horizontal(|ui| {
        ui.label("N:");
        let mut n = app.params.n as u32;
        if ui.add_enabled(is_setup, egui::DragValue::new(&mut n).range(1..=20)).changed() {
            let new_n = n as usize;
            app.params.n = new_n;
            app.params.lengths.resize(new_n, 100.0);
            app.params.masses.resize(new_n, 1.0);
            app.params.angles_deg.resize(new_n, 45.0);
        }
    });

    ui.separator();

    // Per-node parameters
    egui::ScrollArea::vertical().max_height(400.0).show(ui, |ui| {
        for i in 0..app.params.n {
            ui.group(|ui| {
                ui.label(format!("Node {}", i + 1));
                ui.horizontal(|ui| {
                    ui.label("L (cm):");
                    ui.add_enabled(is_setup, egui::DragValue::new(&mut app.params.lengths[i]).speed(1.0).range(1.0..=1000.0));
                });
                ui.horizontal(|ui| {
                    ui.label("M (kg):");
                    ui.add_enabled(is_setup, egui::DragValue::new(&mut app.params.masses[i]).speed(0.1).range(0.01..=100.0));
                });
                ui.horizontal(|ui| {
                    ui.label("θ (°):");
                    ui.add_enabled(is_setup, egui::DragValue::new(&mut app.params.angles_deg[i]).speed(1.0).range(-360.0..=360.0));
                });
            });
        }
    });

    ui.separator();

    // Trail toggle
    ui.checkbox(&mut app.trail_config.infinite, "무한 궤적 누적");

    ui.separator();

    // Control buttons
    match app.app_state {
        AppState::Setup => {
            let valid = app.params.lengths.iter().all(|&l| l > 0.0)
                && app.params.masses.iter().all(|&m| m > 0.0);
            if ui.add_enabled(valid, egui::Button::new("▶ 시작")).clicked() {
                app.start_simulation();
            }
        }
        AppState::Running => {
            if ui.button("⏸ 일시정지").clicked() {
                app.app_state = AppState::Paused;
            }
        }
        AppState::Paused => {
            ui.horizontal(|ui| {
                if ui.button("▶ 재개").clicked() {
                    app.app_state = AppState::Running;
                }
                if ui.button("⏹ 리셋").clicked() {
                    app.reset();
                }
            });
        }
    }

    // Error display
    if let Some(err) = &app.error_msg {
        ui.separator();
        ui.colored_label(egui::Color32::RED, err);
    }

    // Log info
    if let Some(logger) = &app.logger {
        ui.separator();
        ui.label(format!("Records: {}", logger.record_count()));
    }
}
```

- [ ] **Step 3: Verify it compiles**

Run: `cargo build -p pendulum-app`
Expected: Compiles successfully.

- [ ] **Step 4: Commit**

```bash
git add -A
git commit -m "feat(app): implement UI side panel with inputs and controls"
```

---

### Task 6: Canvas Rendering + Mouse Drag

**Files:**
- Modify: `crates/pendulum-app/src/canvas.rs`

- [ ] **Step 1: Implement canvas.rs**

`crates/pendulum-app/src/canvas.rs`:
```rust
use eframe::egui::{self, Color32, Pos2, Stroke, Vec2};
use pendulum_physics::positions;
use crate::app::{AppState, PendulumApp};

const FADE_DURATION: f64 = 5.0;

fn node_color(index: usize, total: usize) -> Color32 {
    let hue = (index as f32) / (total as f32);
    let (r, g, b) = hsv_to_rgb(hue, 0.9, 0.9);
    Color32::from_rgb(r, g, b)
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (u8, u8, u8) {
    let i = (h * 6.0).floor() as i32;
    let f = h * 6.0 - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    let (r, g, b) = match i % 6 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    ((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8)
}

pub fn draw_canvas(ui: &mut egui::Ui, app: &mut PendulumApp) {
    let available = ui.available_size();
    let (response, painter) = ui.allocate_painter(available, egui::Sense::click_and_drag());
    let rect = response.rect;

    // Pivot at top center
    let pivot = Pos2::new(rect.center().x, rect.top() + 50.0);

    // Compute scale: fit longest possible chain in canvas
    let total_length: f64 = app.params.lengths[..app.params.n].iter().sum();
    let canvas_height = (rect.height() - 100.0) as f64;
    let canvas_width = (rect.width() - 100.0) as f64;
    let max_extent = canvas_height.min(canvas_width / 2.0);
    let scale = if total_length > 0.0 { max_extent / total_length } else { 1.0 };

    let to_screen = |x: f64, y: f64| -> Pos2 {
        Pos2::new(
            pivot.x + (x * scale) as f32,
            pivot.y + (y * scale) as f32,
        )
    };

    // Draw pivot
    painter.circle_filled(pivot, 5.0, Color32::GRAY);

    // Get current positions
    let n = app.params.n;
    let current_pts: Vec<(f64, f64)> = if let (Some(system), Some(state)) = (&app.system, &app.physics_state) {
        positions(system, state)
    } else {
        // Setup mode: show preview from angles
        let mut pts = Vec::new();
        let mut x = 0.0;
        let mut y = 0.0;
        for i in 0..n {
            let theta = app.params.angles_deg[i].to_radians();
            x += app.params.lengths[i] * theta.sin();
            y += app.params.lengths[i] * theta.cos();
            pts.push((x, y));
        }
        pts
    };

    // Draw trails
    for i in 0..n.min(app.trails.len()) {
        let color = node_color(i, n);
        let trail = &app.trails[i];
        let times = &app.trail_times[i];

        for (j, &(tx, ty)) in trail.iter().enumerate() {
            let alpha = if app.trail_config.infinite {
                200u8
            } else {
                let age = app.sim_time - times[j];
                let frac = 1.0 - (age / FADE_DURATION);
                (frac.clamp(0.0, 1.0) * 200.0) as u8
            };
            let c = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha);
            let p = to_screen(tx, ty);
            painter.circle_filled(p, 1.5, c);
        }
    }

    // Draw pendulum links and masses
    let mut prev = pivot;
    for i in 0..n.min(current_pts.len()) {
        let (x, y) = current_pts[i];
        let pos = to_screen(x, y);
        let color = node_color(i, n);

        // Rod
        painter.line_segment([prev, pos], Stroke::new(2.0, Color32::DARK_GRAY));
        // Mass
        painter.circle_filled(pos, 8.0, color);
        painter.circle_stroke(pos, 8.0, Stroke::new(1.0, Color32::BLACK));

        prev = pos;
    }

    // Mouse drag in Setup mode
    if app.app_state == AppState::Setup {
        handle_drag(&response, app, pivot, scale);
    }
}

fn handle_drag(response: &egui::Response, app: &mut PendulumApp, pivot: Pos2, scale: f64) {
    let n = app.params.n;

    if response.dragged() {
        if let Some(pointer_pos) = response.interact_pointer_pos() {
            // Find which node is closest to where drag started
            let mut prev_x = 0.0f64;
            let mut prev_y = 0.0f64;
            let mut best_node: Option<usize> = None;
            let mut best_dist = 20.0f32; // minimum grab distance in pixels

            for i in 0..n {
                let theta = app.params.angles_deg[i].to_radians();
                prev_x += app.params.lengths[i] * theta.sin();
                prev_y += app.params.lengths[i] * theta.cos();
                let screen_pos = Pos2::new(
                    pivot.x + (prev_x * scale) as f32,
                    pivot.y + (prev_y * scale) as f32,
                );
                let dist = screen_pos.distance(pointer_pos);
                if dist < best_dist {
                    best_dist = dist;
                    best_node = Some(i);
                }
            }

            if let Some(node_idx) = best_node {
                // Compute parent pivot position
                let mut parent_x = 0.0f64;
                let mut parent_y = 0.0f64;
                for i in 0..node_idx {
                    let theta = app.params.angles_deg[i].to_radians();
                    parent_x += app.params.lengths[i] * theta.sin();
                    parent_y += app.params.lengths[i] * theta.cos();
                }
                let parent_screen = Pos2::new(
                    pivot.x + (parent_x * scale) as f32,
                    pivot.y + (parent_y * scale) as f32,
                );

                // Compute angle from parent to pointer
                let dx = pointer_pos.x - parent_screen.x;
                let dy = pointer_pos.y - parent_screen.y;
                let angle = (dx as f64).atan2(dy as f64).to_degrees();
                app.params.angles_deg[node_idx] = angle;
            }
        }
    }
}
```

- [ ] **Step 2: Verify it compiles**

Run: `cargo build -p pendulum-app`
Expected: Compiles successfully.

- [ ] **Step 3: Commit**

```bash
git add -A
git commit -m "feat(app): implement canvas rendering with trails and mouse drag"
```

---

### Task 7: Integration + Final Verification

**Files:**
- Modify: `crates/pendulum-app/src/main.rs` (already done)
- No new files

- [ ] **Step 1: Run full workspace build**

Run: `cargo build --workspace`
Expected: Compiles with no errors.

- [ ] **Step 2: Run all tests**

Run: `cargo test --workspace`
Expected: All tests pass.

- [ ] **Step 3: Run clippy**

Run: `cargo clippy --workspace -- -D warnings`
Expected: No warnings.

- [ ] **Step 4: Fix any clippy warnings**

Fix issues found (if any).

- [ ] **Step 5: Test launch (manual)**

Run: `cargo run -p pendulum-app`
Expected: Window opens with side panel and canvas. Set N=2, adjust angles, press 시작, observe motion.

- [ ] **Step 6: Verify JSON log output**

After running and resetting, check `logs/` directory for a `.json` file with correct format.

- [ ] **Step 7: Commit final adjustments (if any)**

```bash
git add -A
git commit -m "chore: final integration fixes and cleanup"
```

---

## Summary

| Task | Description | Estimated Time |
|------|-------------|---------------|
| 1 | Workspace scaffolding + README | 10 min |
| 2 | Lagrangian mechanics | 15 min |
| 3 | RK4 integrator | 10 min |
| 4 | JSON logger | 5 min |
| 5 | UI side panel + app state | 15 min |
| 6 | Canvas rendering + drag | 15 min |
| 7 | Integration + verification | 10 min |

**Total: ~80 minutes**
