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
