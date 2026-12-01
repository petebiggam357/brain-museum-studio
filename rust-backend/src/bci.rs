//! Safe/Armed BCI Trigger Engine (`config/bci_rules.json`).

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::bridge::{OscArg, OscBridge};
use crate::dsp::DetectedEvent;

fn now_sec() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

fn has_bin(name: &str) -> bool {
    Command::new("which")
        .arg(name)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BciRule {
    pub id: String,
    pub trigger: String,
    pub action_type: String,
    pub target: String,
    pub cooldown_sec: f64,
    pub enabled: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct BciHistoryEntry {
    pub ts: f64,
    pub trigger: String,
    pub action_type: String,
    pub result: String,
}

pub struct BciEngine {
    path: PathBuf,
    pub armed: bool,
    pub rules: Vec<BciRule>,
    pub history: Vec<BciHistoryEntry>,
    last_fired: HashMap<String, f64>,
    pub has_playerctl: bool,
    pub has_xdotool: bool,
}

impl BciEngine {
    pub fn new(path: PathBuf) -> Self {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let mut rules = Vec::new();
        if let Ok(txt) = fs::read_to_string(&path) {
            if let Ok(loaded) = serde_json::from_str::<Vec<BciRule>>(&txt) {
                rules = loaded;
            }
        }
        Self {
            path,
            armed: false,
            rules,
            history: Vec::new(),
            last_fired: HashMap::new(),
            has_playerctl: has_bin("playerctl"),
            has_xdotool: has_bin("xdotool"),
        }
    }

    fn save(&self) {
        if let Ok(json) = serde_json::to_string_pretty(&self.rules) {
            let _ = fs::write(&self.path, json);
        }
    }

    pub fn upsert_rule(&mut self, mut rule: BciRule) {
        if rule.id.is_empty() {
            rule.id = format!("rule_{}", (now_sec() * 1000.0) as u64);
        }
        if let Some(existing) = self.rules.iter_mut().find(|r| r.id == rule.id) {
            *existing = rule;
        } else {
            self.rules.push(rule);
        }
        self.save();
    }

    pub fn delete_rule(&mut self, id: &str) {
        self.rules.retain(|r| r.id != id);
        self.save();
    }

    pub fn execute_rule(&mut self, rule: &BciRule, osc: &mut OscBridge, force: bool) -> BciHistoryEntry {
        let result = if !self.armed && !force {
            "DRY-RUN (SAFE)".to_string()
        } else {
            match rule.action_type.as_str() {
                "osc" => {
                    let addr = if rule.target.is_empty() {
                        format!("/muse/bci/{}", rule.trigger)
                    } else {
                        rule.target.clone()
                    };
                    osc.send(&addr, &[OscArg::Int(1)]);
                    format!("OSC {addr}")
                }
                "media_play_pause" => {
                    let ok = Command::new("playerctl").arg("play-pause").status().is_ok();
                    if ok { "playerctl play-pause".into() } else { "playerctl unavailable".into() }
                }
                "media_next" => {
                    let ok = Command::new("playerctl").arg("next").status().is_ok();
                    if ok { "playerctl next".into() } else { "playerctl unavailable".into() }
                }
                "keystroke" => {
                    let key = if rule.target.is_empty() { "space" } else { &rule.target };
                    let ok = Command::new("xdotool").args(["key", key]).status().is_ok();
                    if ok { format!("key {key}") } else { "xdotool unavailable".into() }
                }
                "webhook" => {
                    if !rule.target.is_empty() {
                        let url = rule.target.clone();
                        tokio::spawn(async move {
                            let _ = reqwest::Client::new().post(url).send().await;
                        });
                        "webhook dispatched".into()
                    } else {
                        "empty webhook url".into()
                    }
                }
                _ => "unknown action".into(),
            }
        };

        let entry = BciHistoryEntry {
            ts: now_sec(),
            trigger: rule.trigger.clone(),
            action_type: rule.action_type.clone(),
            result,
        };
        self.history.insert(0, entry.clone());
        self.history.truncate(30);
        entry
    }

    pub fn process_events(&mut self, events: &[DetectedEvent], osc: &mut OscBridge) -> Vec<BciHistoryEntry> {
        let mut fired = Vec::new();
        let now = now_sec();
        let rules_snapshot = self.rules.clone();
        for ev in events {
            for rule in &rules_snapshot {
                if !rule.enabled || rule.trigger != ev.kind {
                    continue;
                }
                let prev = self.last_fired.get(&rule.id).copied().unwrap_or(0.0);
                if (now - prev) < rule.cooldown_sec {
                    continue;
                }
                self.last_fired.insert(rule.id.clone(), now);
                fired.push(self.execute_rule(rule, osc, false));
            }
        }
        fired
    }

    pub fn status(&self) -> serde_json::Value {
        serde_json::json!({
            "armed": self.armed,
            "rules": self.rules,
            "history": self.history,
            "capabilities": {
                "playerctl": self.has_playerctl,
                "xdotool": self.has_xdotool,
            }
        })
    }
}
