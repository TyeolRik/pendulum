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

    let system = PendulumSystem::new(lengths, masses);
    let mut state = State {
        theta: angles_deg.iter().map(|a| a.to_radians()).collect(),
        omega: vec![0.0; n],
    };

    let stdout = io::stdout().lock();
    let mut out = BufWriter::new(stdout);
    let mut prev_coords: Vec<(f64, f64)> = Vec::new();
    let mut bit_buf: u64 = 0;
    let mut bit_count: u32 = 0;

    let mut flush_bits = |buf: &mut u64, count: &mut u32, out: &mut BufWriter<_>| -> bool {
        while *count >= 8 {
            *count -= 8;
            let byte = (*buf >> *count) as u8;
            if out.write_all(&[byte]).is_err() {
                return false; // SIGPIPE
            }
            *buf &= (1u64 << *count) - 1;
        }
        true
    };

    loop {
        state = step(&system, &state, args.dt);
        let pts = positions(&system, &state);

        match args.mode {
            Mode::Mantissa => {
                for &nd in &nodes {
                    let (x, y) = pts[nd - 1];
                    // f64: sign(1) + exponent(11) + mantissa(52)
                    // Lower 32 bits of mantissa are most chaotic
                    for val in [x, y] {
                        let bits = val.to_bits();
                        let chunk = (bits & 0xFFFFFFFF) as u32;
                        bit_buf = (bit_buf << 32) | chunk as u64;
                        bit_count += 32;
                        if !flush_bits(&mut bit_buf, &mut bit_count, &mut out) {
                            return;
                        }
                    }
                }
            }
            Mode::Xor => {
                if prev_coords.is_empty() {
                    prev_coords = pts;
                    continue;
                }
                for &nd in &nodes {
                    let (cx, cy) = pts[nd - 1];
                    let (px, py) = prev_coords[nd - 1];
                    let xor_x = cx.to_bits() ^ px.to_bits();
                    let xor_y = cy.to_bits() ^ py.to_bits();
                    for xor_val in [xor_x, xor_y] {
                        // Output all 64 bits
                        // Split into two 32-bit pushes to avoid overflow
                        let hi = (xor_val >> 32) as u32;
                        let lo = xor_val as u32;
                        bit_buf = (bit_buf << 32) | hi as u64;
                        bit_count += 32;
                        if !flush_bits(&mut bit_buf, &mut bit_count, &mut out) {
                            return;
                        }
                        bit_buf = (bit_buf << 32) | lo as u64;
                        bit_count += 32;
                        if !flush_bits(&mut bit_buf, &mut bit_count, &mut out) {
                            return;
                        }
                    }
                }
                prev_coords = pts;
            }
        }
    }
}
