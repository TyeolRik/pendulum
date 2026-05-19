//! # pendulum-prng
//!
//! N중진자 카오스 궤적 기반 PRNG 실험 도구.
//!
//! 물리 시뮬레이션을 실시간 실행하면서 좌표에서 비트를 추출하여
//! raw bytes를 stdout으로 끝없이 출력한다. `cat /dev/urandom`처럼 동작.
//!
//! PractRand나 dieharder에 파이프하여 랜덤성 검증 가능:
//! ```bash
//! ./pendulum-prng --n 10 --mode mantissa | practrand-RNG_test stdin
//! ```
//!
//! ## 추출 모드
//! - **mantissa**: f64 하위 32비트 추출 (가수부의 가장 불안정한 영역)
//! - **xor**: 연속 프레임 간 좌표의 비트 XOR (차분 기반)
//!
//! ## 비트맵 생성
//! ```bash
//! ./pendulum-prng --n 10 --mode mantissa --bitmap output.png
//! ```
//! 512×512 RGB PNG를 생성. 3바이트(R,G,B)가 한 픽셀.

use clap::{Parser, ValueEnum};
use pendulum_physics::{PendulumSystem, State, positions};
use pendulum_physics::integrator::step;
use std::io::{self, Write, BufWriter};

/// 비트 추출 모드.
#[derive(ValueEnum, Clone, Copy)]
enum Mode {
    /// f64 하위 32비트(가수부 끝부분) 추출
    Mantissa,
    /// 연속 프레임 간 XOR (전체 64비트)
    Xor,
}

#[derive(Parser)]
#[command(name = "pendulum-prng", about = "PRNG from N-pendulum chaos — outputs raw bytes to stdout")]
struct Args {
    #[arg(long)]
    n: usize,
    #[arg(long, value_enum, default_value_t = Mode::Mantissa)]
    mode: Mode,
    /// Node indices to extract from (1-indexed, comma-separated). Default: last node.
    #[arg(long, value_delimiter = ',')]
    node: Option<Vec<usize>>,
    #[arg(long, value_delimiter = ',')]
    lengths: Option<Vec<f64>>,
    #[arg(long, value_delimiter = ',')]
    masses: Option<Vec<f64>>,
    #[arg(long, value_delimiter = ',')]
    angles: Option<Vec<f64>>,
    #[arg(long, default_value_t = 0.001)]
    dt: f64,
    /// 비트맵 출력 경로. 지정 시 512×512 RGB PNG 생성 후 종료.
    #[arg(long)]
    bitmap: Option<String>,
}

/// 시뮬레이션에서 raw bytes를 추출하는 제너레이터.
struct ByteGen {
    system: PendulumSystem,
    state: State,
    dt: f64,
    mode: Mode,
    nodes: Vec<usize>,
    prev_coords: Vec<(f64, f64)>,
}

impl ByteGen {
    fn new(system: PendulumSystem, state: State, dt: f64, mode: Mode, nodes: Vec<usize>) -> Self {
        Self { system, state, dt, mode, nodes, prev_coords: Vec::new() }
    }

    fn fill(&mut self, out: &mut Vec<u8>, need: usize) {
        while out.len() < need {
            self.state = step(&self.system, &self.state, self.dt);
            let pts = positions(&self.system, &self.state);

            match self.mode {
                Mode::Mantissa => {
                    for &nd in &self.nodes {
                        let (x, y) = pts[nd - 1];
                        for val in [x, y] {
                            let bits = val.to_bits();
                            let chunk = (bits & 0xFFFFFFFF) as u32;
                            out.extend_from_slice(&chunk.to_be_bytes());
                        }
                    }
                }
                Mode::Xor => {
                    if self.prev_coords.is_empty() {
                        self.prev_coords = pts;
                        continue;
                    }
                    for &nd in &self.nodes {
                        let (cx, cy) = pts[nd - 1];
                        let (px, py) = self.prev_coords[nd - 1];
                        for xor_val in [cx.to_bits() ^ px.to_bits(), cy.to_bits() ^ py.to_bits()] {
                            out.extend_from_slice(&xor_val.to_be_bytes());
                        }
                    }
                    self.prev_coords = pts;
                }
            }
        }
    }
}

fn main() {
    let args = Args::parse();
    let n = args.n;
    assert!(n >= 1 && n <= 20, "n must be 1-20");

    let lengths = args.lengths.unwrap_or_else(|| vec![100.0; n]);
    let masses = args.masses.unwrap_or_else(|| vec![1.0; n]);
    let angles_deg = args.angles.unwrap_or_else(|| vec![90.0; n]);

    let nodes: Vec<usize> = args.node.unwrap_or_else(|| vec![n]);
    for &nd in &nodes {
        assert!(nd >= 1 && nd <= n, "node must be 1-{n}");
    }

    let system = PendulumSystem::new(lengths.clone(), masses.clone());
    let state = State {
        theta: angles_deg.iter().map(|a| a.to_radians()).collect(),
        omega: vec![0.0; n],
    };

    if let Some(path) = args.bitmap {
        generate_bitmap(system, state, args.dt, args.mode, nodes, &path);
    } else {
        stream_stdout(system, state, args.dt, args.mode, nodes);
    }
}

/// 512×512 RGB PNG 생성.
fn generate_bitmap(system: PendulumSystem, state: State, dt: f64, mode: Mode, nodes: Vec<usize>, path: &str) {
    const SIZE: u32 = 512;
    let need = (SIZE * SIZE * 3) as usize; // RGB: 3 bytes per pixel

    let mut gen = ByteGen::new(system, state, dt, mode, nodes);
    let mut bytes = Vec::with_capacity(need);
    gen.fill(&mut bytes, need);

    let img = image::RgbImage::from_fn(SIZE, SIZE, |x, y| {
        let idx = ((y * SIZE + x) * 3) as usize;
        image::Rgb([bytes[idx], bytes[idx + 1], bytes[idx + 2]])
    });

    img.save(path).expect("Failed to save PNG");
    eprintln!("Saved {SIZE}×{SIZE} RGB bitmap to {path}");
}

/// 기존 동작: raw bytes를 stdout으로 무한 출력.
fn stream_stdout(system: PendulumSystem, state: State, dt: f64, mode: Mode, nodes: Vec<usize>) {
    let mut gen = ByteGen::new(system, state, dt, mode, nodes);
    let stdout = io::stdout().lock();
    let mut out = BufWriter::new(stdout);

    let mut chunk = Vec::with_capacity(8192);
    loop {
        chunk.clear();
        gen.fill(&mut chunk, 8192);
        if out.write_all(&chunk).is_err() {
            return; // SIGPIPE
        }
    }
}
