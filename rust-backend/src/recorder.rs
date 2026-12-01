//! Aligned 4-Channel EEG CSV + JSON Session Recorder.

use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::Local;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RecordingSummary {
    pub session_id: String,
    pub csv_file: String,
    pub summary_file: String,
    pub duration_sec: f64,
    pub samples: usize,
}

pub struct SessionRecorder {
    pub dir: PathBuf,
    pub active: bool,
    session_id: String,
    csv_name: String,
    writer: Option<BufWriter<File>>,
    start_ts: f64,
    samples: usize,
    latest_row: [f64; 4],
}

fn now_sec() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

impl SessionRecorder {
    pub fn new(dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&dir);
        Self {
            dir,
            active: false,
            session_id: String::new(),
            csv_name: String::new(),
            writer: None,
            start_ts: 0.0,
            samples: 0,
            latest_row: [0.0; 4],
        }
    }

    pub fn start(&mut self, label: &str) -> Result<serde_json::Value, String> {
        let clean: String = label
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
            .collect();
        let slug = if clean.is_empty() { "brain_session".to_string() } else { clean };
        let stamp = Local::now().format("%Y%m%d_%H%M%S");
        self.session_id = format!("{stamp}_{slug}");
        self.csv_name = format!("{}.csv", self.session_id);
        let csv_path = self.dir.join(&self.csv_name);
        let file = File::create(&csv_path).map_err(|e| e.to_string())?;
        let mut w = BufWriter::new(file);
        let _ = writeln!(w, "timestamp,TP9,AF7,AF8,TP10");
        self.writer = Some(w);
        self.active = true;
        self.start_ts = now_sec();
        self.samples = 0;
        Ok(self.status())
    }

    pub fn write_eeg(&mut self, ch: &str, samples: &[f64]) {
        if !self.active {
            return;
        }
        let idx = match ch {
            "TP9" => 0,
            "AF7" => 1,
            "AF8" => 2,
            "TP10" => 3,
            _ => return,
        };
        let ts = now_sec();
        if let Some(w) = &mut self.writer {
            for &v in samples {
                self.latest_row[idx] = v;
                if idx == 3 {
                    let _ = writeln!(
                        w,
                        "{:.6},{:.3},{:.3},{:.3},{:.3}",
                        ts,
                        self.latest_row[0],
                        self.latest_row[1],
                        self.latest_row[2],
                        self.latest_row[3]
                    );
                    self.samples += 1;
                }
            }
        }
    }

    pub fn stop(&mut self) -> serde_json::Value {
        if !self.active {
            return self.status();
        }
        if let Some(mut w) = self.writer.take() {
            let _ = w.flush();
        }
        let dur = ((now_sec() - self.start_ts).max(0.0) * 100.0).round() / 100.0;
        let summary_name = format!("{}.json", self.session_id);
        let summary = RecordingSummary {
            session_id: self.session_id.clone(),
            csv_file: self.csv_name.clone(),
            summary_file: summary_name.clone(),
            duration_sec: dur,
            samples: self.samples,
        };
        if let Ok(json) = serde_json::to_string_pretty(&summary) {
            let _ = fs::write(self.dir.join(summary_name), json);
        }
        self.active = false;
        self.status()
    }

    pub fn status(&self) -> serde_json::Value {
        let dur = if self.active {
            ((now_sec() - self.start_ts).max(0.0) * 10.0).round() / 10.0
        } else {
            0.0
        };
        serde_json::json!({
            "active": self.active,
            "session_id": self.session_id,
            "duration_sec": dur,
            "samples": self.samples,
        })
    }

    pub fn list(&self) -> Vec<RecordingSummary> {
        let mut out = Vec::new();
        if let Ok(entries) = fs::read_dir(&self.dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.extension().and_then(|e| e.to_str()) == Some("json") {
                    if let Ok(txt) = fs::read_to_string(&p) {
                        if let Ok(sum) = serde_json::from_str::<RecordingSummary>(&txt) {
                            out.push(sum);
                        }
                    }
                }
            }
        }
        out.sort_by(|a, b| b.session_id.cmp(&a.session_id));
        out
    }
}
