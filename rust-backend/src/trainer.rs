//! AI-Guided Neuro-Training Programs Engine (Rust).
//!
//! 5 evidence-inspired self-regulation tracks with 60s personal baseline capture,
//! 65–75% auto-shaping operant conditioning, artifact-gated rewards, pre/post
//! check-ins, and persistent `config/training_history.json`.

use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

fn now_sec() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CheckIn {
    pub calm: i32,
    pub mood: i32,
    pub clarity: i32,
    #[serde(default)]
    pub note: String,
}

impl Default for CheckIn {
    fn default() -> Self {
        Self { calm: 3, mood: 3, clarity: 3, note: String::new() }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TrainingHistoryEntry {
    pub id: String,
    pub ts: f64,
    pub program_id: String,
    pub program_title: String,
    pub duration_sec: f64,
    pub baseline_score: f64,
    pub session_avg_score: f64,
    pub delta_score: f64,
    pub reward_rate_pct: f64,
    pub pathways_activated: u32,
    pub pre_checkin: CheckIn,
    pub post_checkin: Option<CheckIn>,
    pub debrief: String,
}

pub fn program_catalog() -> serde_json::Value {
    serde_json::json!([
        {
            "id": "calm_stress_relief",
            "title": "Calm & Stress Relief",
            "subtitle": "Anxiety-Reduction Wellness · Alpha ↑ & High-Beta ↓",
            "biomarker": "Alpha / High-Beta Balance + HRV Coherence",
            "landmark": "Lotus Spirit Pond",
            "binaural_hz": 8.5,
            "breath": "478",
            "wellness_notice": "Wellness self-regulation track (non-medical). If experiencing severe distress, call/text 988 (US) or visit findahelpline.com."
        },
        {
            "id": "mood_uplift_faa",
            "title": "Mood Uplift (FAA Balance)",
            "subtitle": "Emotional Balance · Frontal Alpha Asymmetry (AF8 − AF7) ↑",
            "biomarker": "Frontal Alpha Asymmetry (FAA) + HRV",
            "landmark": "Resonance Crystal Monolith",
            "binaural_hz": 9.5,
            "breath": "coherent",
            "wellness_notice": "Experimental FAA wellness training (non-medical). Not a substitute for clinical care. Support: 988 (US) / findahelpline.com."
        },
        {
            "id": "executive_function",
            "title": "Executive Function & Clarity",
            "subtitle": "Working Memory & Attention · Theta/Beta Ratio ↓ & SMR ↑",
            "biomarker": "Theta/Beta Ratio (TBR ↓) + Focus",
            "landmark": "Ancient Lantern Shrine",
            "binaural_hz": 14.5,
            "breath": "box",
            "wellness_notice": "Experimental cognitive attention training (non-medical)."
        },
        {
            "id": "deep_rest_sleep",
            "title": "Deep Rest & Sleep Prep",
            "subtitle": "Wind-Down · Alpha → Theta Descent + HRV ↑",
            "biomarker": "Theta + Calm + HRV RMSSD",
            "landmark": "Whispering Wind Arch",
            "binaural_hz": 6.0,
            "breath": "478",
            "wellness_notice": "Relaxation & wind-down training (non-medical)."
        },
        {
            "id": "creative_flow",
            "title": "Peak Flow & Creative Insight",
            "subtitle": "Lucid Alpha–Theta Crossover (Delta Guard)",
            "biomarker": "Alpha + Theta Crossover",
            "landmark": "Starlight Firefly Tree",
            "binaural_hz": 6.5,
            "breath": "coherent",
            "wellness_notice": "Creative neurofeedback exploration (non-medical)."
        }
    ])
}

fn program_title(id: &str) -> &'static str {
    match id {
        "mood_uplift_faa" => "Mood Uplift (FAA Balance)",
        "executive_function" => "Executive Function & Clarity",
        "deep_rest_sleep" => "Deep Rest & Sleep Prep",
        "creative_flow" => "Peak Flow & Creative Insight",
        _ => "Calm & Stress Relief",
    }
}

pub fn compute_program_score(program_id: &str, frame: &serde_json::Value) -> f64 {
    let m = &frame["metrics"];
    let rel = &frame["bands"]["relative"];
    let alpha = rel["alpha"].as_f64().unwrap_or(0.0);
    let theta = rel["theta"].as_f64().unwrap_or(0.0);
    let delta = rel["delta"].as_f64().unwrap_or(0.0);
    let high_beta = m["high_beta"].as_f64().unwrap_or(0.0);
    let faa = m["faa"].as_f64().unwrap_or(0.0);
    let tbr = m["tbr"].as_f64().unwrap_or(1.5);
    let focus = m["focus"].as_f64().unwrap_or(0.0);
    let calm = m["calm"].as_f64().unwrap_or(0.0);
    let hrv_coh = m["hrv_coherence"].as_f64().unwrap_or(50.0);

    let raw = match program_id {
        "mood_uplift_faa" => {
            let faa_scaled = (50.0 + faa * 100.0).clamp(0.0, 100.0);
            0.55 * faa_scaled + 0.25 * (alpha * 2.2).min(100.0) + 0.20 * hrv_coh
        }
        "executive_function" => {
            let tbr_score = (100.0 - tbr * 28.0).clamp(0.0, 100.0);
            let strain_pen = ((high_beta - 22.0) * 1.5).max(0.0);
            0.50 * tbr_score + 0.50 * focus - strain_pen
        }
        "deep_rest_sleep" => {
            0.45 * (theta * 2.6).min(100.0) + 0.35 * calm + 0.20 * hrv_coh
        }
        "creative_flow" => {
            let drowsy_pen = ((delta - 35.0) * 1.8).max(0.0);
            ((alpha + theta) * 1.35).min(100.0) - drowsy_pen
        }
        _ => {
            let hb_relief = (100.0 - high_beta * 2.4).clamp(0.0, 100.0);
            0.40 * (alpha * 2.3).min(100.0) + 0.35 * hb_relief + 0.25 * hrv_coh
        }
    };
    (raw.clamp(0.0, 100.0) * 10.0).round() / 10.0
}

pub struct NeuroTrainerEngine {
    history_path: PathBuf,
    pub history: Vec<TrainingHistoryEntry>,

    pub phase: String, // idle | baseline | training | cooldown | complete
    pub program_id: String,
    pub duration_sec: f64,
    pub baseline_sec: f64,
    pub cooldown_sec: f64,
    phase_start_ts: f64,
    session_start_ts: f64,

    baseline_samples: Vec<f64>,
    pub baseline_mean: f64,
    pub target_threshold: f64,
    pub live_score: f64,
    pub in_reward: bool,
    pub artifact_paused: bool,

    training_samples: Vec<f64>,
    reward_hits: u64,
    reward_total: u64,
    recent_hits: u64,
    recent_total: u64,
    last_shape_ts: f64,
    pub pathways_activated: u32,
    pub cue: String,
    pre_checkin: CheckIn,
    pub last_completed: Option<TrainingHistoryEntry>,
}

impl NeuroTrainerEngine {
    pub fn new(history_path: PathBuf) -> Self {
        if let Some(p) = history_path.parent() {
            let _ = fs::create_dir_all(p);
        }
        let history = fs::read_to_string(&history_path)
            .ok()
            .and_then(|t| serde_json::from_str::<Vec<TrainingHistoryEntry>>(&t).ok())
            .unwrap_or_default();

        Self {
            history_path,
            history,
            phase: "idle".into(),
            program_id: "calm_stress_relief".into(),
            duration_sec: 600.0,
            baseline_sec: 60.0,
            cooldown_sec: 30.0,
            phase_start_ts: 0.0,
            session_start_ts: 0.0,
            baseline_samples: Vec::new(),
            baseline_mean: 50.0,
            target_threshold: 54.0,
            live_score: 0.0,
            in_reward: false,
            artifact_paused: false,
            training_samples: Vec::new(),
            reward_hits: 0,
            reward_total: 0,
            recent_hits: 0,
            recent_total: 0,
            last_shape_ts: 0.0,
            pathways_activated: 0,
            cue: "Select a training track to begin.".into(),
            pre_checkin: CheckIn::default(),
            last_completed: None,
        }
    }

    fn save_history(&self) {
        let start = self.history.len().saturating_sub(100);
        if let Ok(json) = serde_json::to_string_pretty(&self.history[start..]) {
            let _ = fs::write(&self.history_path, json);
        }
    }

    pub fn start(&mut self, program_id: &str, duration_min: f64, pre_checkin: CheckIn) -> serde_json::Value {
        let valid = matches!(
            program_id,
            "calm_stress_relief" | "mood_uplift_faa" | "executive_function" | "deep_rest_sleep" | "creative_flow"
        );
        self.program_id = if valid { program_id.to_string() } else { "calm_stress_relief".into() };
        self.duration_sec = (duration_min * 60.0).clamp(60.0, 1800.0);
        self.baseline_sec = if self.duration_sec <= 90.0 { 15.0 } else { 60.0 };
        self.cooldown_sec = if self.duration_sec <= 90.0 { 10.0 } else { 30.0 };

        let now = now_sec();
        self.phase = "baseline".into();
        self.phase_start_ts = now;
        self.session_start_ts = now;
        self.last_shape_ts = now;
        self.baseline_samples.clear();
        self.training_samples.clear();
        self.baseline_mean = 50.0;
        self.target_threshold = 54.0;
        self.reward_hits = 0;
        self.reward_total = 0;
        self.recent_hits = 0;
        self.recent_total = 0;
        self.pathways_activated = 0;
        self.in_reward = false;
        self.artifact_paused = false;
        self.pre_checkin = pre_checkin;
        self.cue = format!(
            "Measuring your personal baseline ({:.0}s) — sit comfortably and breathe naturally.",
            self.baseline_sec
        );
        self.status_json()
    }

    pub fn record_pathway(&mut self) -> u32 {
        self.pathways_activated += 1;
        self.pathways_activated
    }

    pub fn stop(&mut self) -> serde_json::Value {
        if matches!(self.phase.as_str(), "baseline" | "training" | "cooldown") {
            self.finalize_session();
        }
        self.status_json()
    }

    pub fn save_post_checkin(&mut self, post: CheckIn) -> serde_json::Value {
        if let Some(last) = &mut self.last_completed {
            last.post_checkin = Some(post.clone());
            if let Some(h) = self.history.last_mut() {
                if h.id == last.id {
                    h.post_checkin = Some(post);
                }
            }
            self.save_history();
        }
        self.status_json()
    }

    fn finalize_session(&mut self) {
        let now = now_sec();
        let dur = ((now - self.session_start_ts).max(1.0) * 10.0).round() / 10.0;
        let avg = if self.training_samples.is_empty() {
            self.baseline_mean
        } else {
            ((self.training_samples.iter().sum::<f64>() / self.training_samples.len() as f64) * 10.0).round() / 10.0
        };
        let delta = ((avg - self.baseline_mean) * 10.0).round() / 10.0;
        let rate = if self.reward_total > 0 {
            ((100.0 * self.reward_hits as f64 / self.reward_total as f64) * 10.0).round() / 10.0
        } else {
            0.0
        };
        let title = program_title(&self.program_id);
        let sign = if delta >= 0.0 { "+" } else { "" };
        let debrief = format!(
            "Completed {title} ({:.0}s). Biomarker shifted {sign}{delta:.1} vs today's baseline ({:.1} → {avg:.1}) with {rate:.0}% reward rate and {} forest pathways activated.",
            dur, self.baseline_mean, self.pathways_activated
        );
        let entry = TrainingHistoryEntry {
            id: format!("train_{}", now as u64),
            ts: (now * 10.0).round() / 10.0,
            program_id: self.program_id.clone(),
            program_title: title.to_string(),
            duration_sec: dur,
            baseline_score: (self.baseline_mean * 10.0).round() / 10.0,
            session_avg_score: avg,
            delta_score: delta,
            reward_rate_pct: rate,
            pathways_activated: self.pathways_activated,
            pre_checkin: self.pre_checkin.clone(),
            post_checkin: None,
            debrief: debrief.clone(),
        };
        self.last_completed = Some(entry.clone());
        self.history.push(entry);
        self.save_history();
        self.phase = "complete".into();
        self.in_reward = false;
        self.cue = debrief;
    }

    pub fn step(&mut self, frame: &serde_json::Value) -> serde_json::Value {
        let score = compute_program_score(&self.program_id, frame);
        self.live_score = score;
        if self.phase == "idle" || self.phase == "complete" {
            return self.live_json();
        }

        let now = now_sec();
        let art = frame["metrics"]["artifact_pct"].as_f64().unwrap_or(0.0);
        self.artifact_paused = art > 15.0;

        match self.phase.as_str() {
            "baseline" => {
                if !self.artifact_paused {
                    self.baseline_samples.push(score);
                }
                if (now - self.phase_start_ts) >= self.baseline_sec {
                    if !self.baseline_samples.is_empty() {
                        let m = self.baseline_samples.iter().sum::<f64>() / self.baseline_samples.len() as f64;
                        self.baseline_mean = (m * 10.0).round() / 10.0;
                    }
                    self.target_threshold = ((self.baseline_mean + 3.0).clamp(20.0, 85.0) * 10.0).round() / 10.0;
                    self.phase = "training".into();
                    self.phase_start_ts = now;
                    self.last_shape_ts = now;
                    self.cue = format!("Baseline locked ({:.0}). Concentrate gently to charge forest landmarks!", self.baseline_mean);
                }
            }
            "training" => {
                let train_dur = (self.duration_sec - self.baseline_sec - self.cooldown_sec).max(20.0);
                if !self.artifact_paused {
                    self.training_samples.push(score);
                    self.reward_total += 1;
                    self.recent_total += 1;
                    self.in_reward = score >= self.target_threshold;
                    if self.in_reward {
                        self.reward_hits += 1;
                        self.recent_hits += 1;
                    }
                } else {
                    self.in_reward = false;
                }

                // Auto-shaping every 15s toward 65-75% optimal reward rate
                if (now - self.last_shape_ts) >= 15.0 && self.recent_total >= 20 {
                    let rate = 100.0 * self.recent_hits as f64 / self.recent_total as f64;
                    if rate > 78.0 {
                        self.target_threshold = ((self.target_threshold + 2.5).min(88.0) * 10.0).round() / 10.0;
                        self.cue = format!("Strong mastery ({rate:.0}%) — nudging target up to {:.0} to deepen neuroplasticity.", self.target_threshold);
                    } else if rate < 58.0 {
                        self.target_threshold = ((self.target_threshold - 2.5).max(18.0) * 10.0).round() / 10.0;
                        self.cue = format!("Easing target to {:.0} — soften your breath and let the reward ring glow.", self.target_threshold);
                    } else {
                        self.cue = format!("Optimal 65–75% neuroplasticity zone ({rate:.0}%) — keep flowing steadily.");
                    }
                    self.recent_hits = 0;
                    self.recent_total = 0;
                    self.last_shape_ts = now;
                }

                if (now - self.phase_start_ts) >= train_dur {
                    self.phase = "cooldown".into();
                    self.phase_start_ts = now;
                    self.in_reward = false;
                    self.cue = "Cool-down integration — take 3 slow breaths and notice how your mind feels.".into();
                }
            }
            "cooldown" => {
                if (now - self.phase_start_ts) >= self.cooldown_sec {
                    self.finalize_session();
                }
            }
            _ => {}
        }

        self.live_json()
    }

    pub fn live_json(&self) -> serde_json::Value {
        let active = self.phase != "idle" && self.phase != "complete";
        let elapsed = if active { (now_sec() - self.session_start_ts).max(0.0) } else { 0.0 };
        let remaining = if active { (self.duration_sec - elapsed).max(0.0) } else { 0.0 };
        let rate = if self.reward_total > 0 {
            ((100.0 * self.reward_hits as f64 / self.reward_total as f64) * 10.0).round() / 10.0
        } else {
            0.0
        };
        serde_json::json!({
            "phase": self.phase,
            "program_id": self.program_id,
            "program_title": program_title(&self.program_id),
            "remaining_sec": (remaining * 10.0).round() / 10.0,
            "baseline_mean": (self.baseline_mean * 10.0).round() / 10.0,
            "target_threshold": (self.target_threshold * 10.0).round() / 10.0,
            "live_score": (self.live_score * 10.0).round() / 10.0,
            "delta_vs_baseline": ((self.live_score - self.baseline_mean) * 10.0).round() / 10.0,
            "in_reward": self.in_reward,
            "artifact_paused": self.artifact_paused,
            "reward_rate_pct": rate,
            "pathways_activated": self.pathways_activated,
            "cue": self.cue,
            "last_completed": self.last_completed,
        })
    }

    pub fn status_json(&self) -> serde_json::Value {
        let start = self.history.len().saturating_sub(20);
        serde_json::json!({
            "programs": program_catalog(),
            "live": self.live_json(),
            "history": &self.history[start..],
        })
    }
}
