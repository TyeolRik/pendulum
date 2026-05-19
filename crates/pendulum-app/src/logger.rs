//! JSON 로그 기록 모듈.
//!
//! 시뮬레이션 프레임마다 각 질점의 물리 좌표를 메모리 버퍼에 누적하고,
//! 시뮬레이션 종료 시 `logs/{YYYYmmDD-HHmmSS}.json` 파일로 flush한다.

use chrono::Local;
use serde_json::{json, Value};
use std::fs;
use std::io::Write;
use std::path::PathBuf;

/// JSON 로그 기록기.
///
/// 매 프레임의 질점 좌표를 메모리에 누적하고,
/// `flush()` 호출 시 전체를 JSON 파일로 출력한다.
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
        Ok(Self { buffer: Vec::new(), file_path })
    }

    pub fn record(&mut self, positions: &[(f64, f64)]) {
        let time = Local::now().format("%Y-%m-%dT%H:%M:%S%.3f").to_string();
        let mut entry = serde_json::Map::new();
        entry.insert("time".to_string(), json!(time));
        for (i, (x, y)) in positions.iter().enumerate() {
            entry.insert(format!("node{}", i + 1), json!([*x, *y]));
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

    pub fn record_count(&self) -> usize {
        self.buffer.len()
    }
}
