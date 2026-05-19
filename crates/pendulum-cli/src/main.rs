//! # pendulum-cli
//!
//! N중진자 headless 시뮬레이션 → JSON 로그 생성기.
//!
//! GUI 없이 터미널에서 실행하여 시뮬레이션 좌표를 JSON 파일로 출력한다.
//! 좌표 표현은 decimal(십진수), hex(16진수), binary(이진수) 선택 가능.
//!
//! ```bash
//! cargo run -p pendulum-cli -- --n 10 --time 100 --dt 0.01 --digits binary
//! ```

use clap::{Parser, ValueEnum};
use chrono::Local;
use pendulum_physics::{PendulumSystem, State, positions};
use pendulum_physics::integrator::step;
use serde_json::{json, Value};
use std::fs;
use std::io::Write;
use std::path::PathBuf;

/// 좌표 출력 형식.
#[derive(ValueEnum, Clone, Copy)]
enum Digits {
    Decimal,
    Hex,
    Binary,
}

#[derive(Parser)]
#[command(name = "pendulum-cli", about = "N-pendulum simulation to JSON log")]
struct Args {
    /// Number of nodes (1-20)
    #[arg(long)]
    n: usize,
    /// Simulation time in seconds
    #[arg(long, default_value_t = 100.0)]
    time: f64,
    /// Time step in seconds
    #[arg(long, default_value_t = 0.01)]
    dt: f64,
    /// Rod lengths in cm, comma-separated
    #[arg(long, value_delimiter = ',')]
    lengths: Option<Vec<f64>>,
    /// Masses in kg, comma-separated
    #[arg(long, value_delimiter = ',')]
    masses: Option<Vec<f64>>,
    /// Initial angles in degrees, comma-separated
    #[arg(long, value_delimiter = ',')]
    angles: Option<Vec<f64>>,
    /// Output file path
    #[arg(long)]
    output: Option<PathBuf>,
    /// Coordinate format
    #[arg(long, value_enum, default_value_t = Digits::Decimal)]
    digits: Digits,
}

/// f64 값을 지정된 형식으로 변환한다.
fn format_coord(v: f64, digits: Digits) -> Value {
    match digits {
        Digits::Decimal => json!(v),
        Digits::Hex => json!(format!("{:016x}", v.to_bits())),
        Digits::Binary => json!(format!("{:064b}", v.to_bits())),
    }
}

fn main() {
    let args = Args::parse();
    let n = args.n;
    assert!(n >= 1 && n <= 20, "n must be 1-20");

    let lengths = args.lengths.unwrap_or_else(|| vec![100.0; n]);
    let masses = args.masses.unwrap_or_else(|| vec![1.0; n]);
    let angles_deg = args.angles.unwrap_or_else(|| vec![90.0; n]);

    assert_eq!(lengths.len(), n, "lengths count must match n");
    assert_eq!(masses.len(), n, "masses count must match n");
    assert_eq!(angles_deg.len(), n, "angles count must match n");

    let system = PendulumSystem::new(lengths, masses);
    let mut state = State {
        theta: angles_deg.iter().map(|a| a.to_radians()).collect(),
        omega: vec![0.0; n],
    };

    let steps = (args.time / args.dt).round() as usize;
    let mut buffer: Vec<Value> = Vec::with_capacity(steps);
    let mut t = 0.0;

    eprintln!("Simulating {n}-pendulum for {}s, dt={}s ({steps} steps)...", args.time, args.dt);

    for _ in 0..steps {
        state = step(&system, &state, args.dt);
        t += args.dt;
        let pts = positions(&system, &state);

        let mut entry = serde_json::Map::new();
        entry.insert("time".to_string(), json!((t * 1000.0).round() / 1000.0));
        for (i, &(x, y)) in pts.iter().enumerate() {
            let key = format!("node{}", i + 1);
            entry.insert(key, json!([format_coord(x, args.digits), format_coord(y, args.digits)]));
        }
        buffer.push(Value::Object(entry));
    }

    let output_path = args.output.unwrap_or_else(|| {
        fs::create_dir_all("logs").unwrap();
        PathBuf::from(format!("logs/{}.json", Local::now().format("%Y%m%d-%H%M%S")))
    });

    let json = serde_json::to_string(&buffer).unwrap();
    let mut file = fs::File::create(&output_path).unwrap();
    file.write_all(json.as_bytes()).unwrap();

    eprintln!("Done. {} records written to {}", buffer.len(), output_path.display());
}
