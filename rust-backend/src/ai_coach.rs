//! Closed-Loop Adaptive AI Neuro-Coach & Researcher Protocol Engine (Rust).
//!
//! Aggregates rolling 10–15s EEG/PPG/HRV/ML telemetry windows and computes
//! strictly safety-clamped parameter updates for Binaural Beats, Breath Pacing,
//! Neuro Lab Focus Threshold, Matrix Neurofeedback Mode, and Arcade Speed.

use std::collections::VecDeque;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

fn now_sec() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AiCoachConfig {
    pub enabled: bool,
    pub goal: String,
    pub custom_goal: String,
    pub provider: String, // "auto" | "builtin" | "ollama" | "openai_compat"
    pub model: String,
    pub base_url: String,
    #[serde(skip_serializing)]
    pub api_key: String,
    pub interval_sec: f64,
    pub allow_binaural: bool,
    pub allow_breath: bool,
    pub allow_lab_threshold: bool,
    pub allow_matrix: bool,
    pub allow_game: bool,
}

impl Default for AiCoachConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            goal: "deep_alpha_stillness".into(),
            custom_goal: String::new(),
            provider: "auto".into(),
            model: "llama3.2:1b".into(),
            base_url: "http://127.0.0.1:11434".into(),
            api_key: String::new(),
            interval_sec: 12.0,
            allow_binaural: true,
            allow_breath: true,
            allow_lab_threshold: true,
            allow_matrix: true,
            allow_game: true,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ActuatorState {
    pub binaural_beat_hz: f64,
    pub binaural_carrier_hz: f64,
    pub breath_pattern: String,
    pub lab_focus_threshold: f64,
    pub matrix_protocol: String,
    pub matrix_glyphs: String,
    pub game_speed_scale: f64,
}

impl Default for ActuatorState {
    fn default() -> Self {
        Self {
            binaural_beat_hz: 10.0,
            binaural_carrier_hz: 216.0,
            breath_pattern: "coherent".into(),
            lab_focus_threshold: 50.0,
            matrix_protocol: "stillness".into(),
            matrix_glyphs: "katakana".into(),
            game_speed_scale: 1.0,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AdaptiveAction {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub binaural_beat_hz: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub binaural_carrier_hz: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub breath_pattern: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lab_focus_threshold: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub matrix_protocol: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub matrix_glyphs: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub game_speed_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cue: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TelemetrySample {
    pub focus: f64,
    pub calm: f64,
    pub delta: f64,
    pub theta: f64,
    pub alpha: f64,
    pub beta: f64,
    pub gamma: f64,
    pub hrv_rmssd_ms: Option<f64>,
    pub hrv_coherence: Option<f64>,
    pub artifact_pct: f64,
    pub in_zone: bool,
    pub streak_sec: f64,
    pub ml_label: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct TelemetrySummary {
    pub samples: usize,
    pub focus: f64,
    pub calm: f64,
    pub delta: f64,
    pub theta: f64,
    pub alpha: f64,
    pub beta: f64,
    pub gamma: f64,
    pub hrv_rmssd_ms: Option<f64>,
    pub hrv_coherence: Option<f64>,
    pub artifact_pct: f64,
    pub in_zone_pct: f64,
    pub streak_sec: f64,
    pub ml_label: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct AiDecision {
    pub seq: u64,
    pub ts: f64,
    pub goal: String,
    pub source: String,
    pub telemetry: TelemetrySummary,
    pub action: AdaptiveAction,
}

pub fn clamp_action(raw: &AdaptiveAction, cur: &ActuatorState, cfg: &AiCoachConfig) -> AdaptiveAction {
    let mut out = AdaptiveAction::default();

    if cfg.allow_binaural {
        if let Some(p) = raw.binaural_beat_hz {
            let stepped = p.clamp(cur.binaural_beat_hz - 2.5, cur.binaural_beat_hz + 2.5);
            out.binaural_beat_hz = Some((stepped.clamp(1.5, 40.0) * 100.0).round() / 100.0);
        }
        if let Some(c) = raw.binaural_carrier_hz {
            let stepped = c.clamp(cur.binaural_carrier_hz - 20.0, cur.binaural_carrier_hz + 20.0);
            out.binaural_carrier_hz = Some((stepped.clamp(130.0, 432.0) * 10.0).round() / 10.0);
        }
    }

    if cfg.allow_breath {
        if let Some(bp) = &raw.breath_pattern {
            let low = bp.trim().to_lowercase();
            if matches!(low.as_str(), "coherent" | "box" | "478" | "off") {
                out.breath_pattern = Some(low);
            }
        }
    }

    if cfg.allow_lab_threshold {
        if let Some(t) = raw.lab_focus_threshold {
            let stepped = t.clamp(cur.lab_focus_threshold - 5.0, cur.lab_focus_threshold + 5.0);
            out.lab_focus_threshold = Some((stepped.clamp(20.0, 80.0) * 10.0).round() / 10.0);
        }
    }

    if cfg.allow_matrix {
        if let Some(mp) = &raw.matrix_protocol {
            let low = mp.trim().to_lowercase();
            if matches!(low.as_str(), "stillness" | "ml_shift" | "focus_lock") {
                out.matrix_protocol = Some(low);
            }
        }
        if let Some(mg) = &raw.matrix_glyphs {
            let low = mg.trim().to_lowercase();
            if matches!(low.as_str(), "katakana" | "spanish" | "binary" | "math") {
                out.matrix_glyphs = Some(low);
            }
        }
    }

    if cfg.allow_game {
        if let Some(s) = raw.game_speed_scale {
            out.game_speed_scale = Some((s.clamp(0.75, 1.30) * 100.0).round() / 100.0);
        }
    }

    if let Some(cue) = &raw.cue {
        let trimmed = cue.trim();
        if !trimmed.is_empty() {
            out.cue = Some(trimmed.chars().take(160).collect());
        }
    }
    if let Some(r) = &raw.reasoning {
        let trimmed = r.trim();
        if !trimmed.is_empty() {
            out.reasoning = Some(trimmed.chars().take(280).collect());
        }
    }

    out
}

pub struct AiCoachEngine {
    pub config: AiCoachConfig,
    pub actuators: ActuatorState,
    window: VecDeque<TelemetrySample>,
    audit_log: VecDeque<AiDecision>,
    pub last_step_ts: f64,
    pub latest_decision: Option<AiDecision>,
    pub decision_seq: u64,
}

impl AiCoachEngine {
    pub fn new() -> Self {
        Self {
            config: AiCoachConfig::default(),
            actuators: ActuatorState::default(),
            window: VecDeque::with_capacity(300),
            audit_log: VecDeque::with_capacity(200),
            last_step_ts: 0.0,
            latest_decision: None,
            decision_seq: 0,
        }
    }

    pub fn push_telemetry(&mut self, sample: TelemetrySample, lab_threshold: f64) {
        self.actuators.lab_focus_threshold = lab_threshold;
        if self.window.len() >= 300 {
            self.window.pop_front();
        }
        self.window.push_back(sample);
    }

    pub fn summarize_window(&self) -> TelemetrySummary {
        let n = self.window.len();
        if n == 0 {
            return TelemetrySummary {
                samples: 0,
                focus: 0.0,
                calm: 0.0,
                delta: 0.0,
                theta: 0.0,
                alpha: 0.0,
                beta: 0.0,
                gamma: 0.0,
                hrv_rmssd_ms: None,
                hrv_coherence: None,
                artifact_pct: 0.0,
                in_zone_pct: 0.0,
                streak_sec: 0.0,
                ml_label: String::new(),
            };
        }
        let nf = n as f64;
        let round1 = |v: f64| (v * 10.0).round() / 10.0;
        let avg = |f: fn(&TelemetrySample) -> f64| round1(self.window.iter().map(f).sum::<f64>() / nf);

        let hrvs: Vec<f64> = self.window.iter().filter_map(|s| s.hrv_rmssd_ms).collect();
        let cohs: Vec<f64> = self.window.iter().filter_map(|s| s.hrv_coherence).collect();
        let in_zone_cnt = self.window.iter().filter(|s| s.in_zone).count();
        let last = self.window.back().unwrap();

        TelemetrySummary {
            samples: n,
            focus: avg(|s| s.focus),
            calm: avg(|s| s.calm),
            delta: avg(|s| s.delta),
            theta: avg(|s| s.theta),
            alpha: avg(|s| s.alpha),
            beta: avg(|s| s.beta),
            gamma: avg(|s| s.gamma),
            hrv_rmssd_ms: (!hrvs.is_empty()).then(|| round1(hrvs.iter().sum::<f64>() / hrvs.len() as f64)),
            hrv_coherence: (!cohs.is_empty()).then(|| round1(cohs.iter().sum::<f64>() / cohs.len() as f64)),
            artifact_pct: avg(|s| s.artifact_pct),
            in_zone_pct: round1(100.0 * in_zone_cnt as f64 / nf),
            streak_sec: round1(last.streak_sec),
            ml_label: last.ml_label.clone(),
        }
    }

    pub fn heuristic_decide(&self, s: &TelemetrySummary) -> AdaptiveAction {
        let cur_beat = self.actuators.binaural_beat_hz;
        let cur_thr = self.actuators.lab_focus_threshold;

        match self.config.goal.as_str() {
            "theta_creativity" => {
                if s.delta > 35.0 {
                    let b = (cur_beat + 1.2).min(8.5);
                    AdaptiveAction {
                        binaural_beat_hz: Some(b),
                        breath_pattern: Some("box".into()),
                        matrix_protocol: Some("stillness".into()),
                        cue: Some("Delta rising — gently brighten attention to stay on the Theta border.".into()),
                        reasoning: Some(format!("Delta={}% exceeded 35% drowsiness guard; nudged beat to {:.2} Hz.", s.delta, b)),
                        ..Default::default()
                    }
                } else {
                    let b = if s.theta < 25.0 { (cur_beat - 0.8).max(5.8) } else { 6.2 };
                    AdaptiveAction {
                        binaural_beat_hz: Some(b),
                        breath_pattern: Some("coherent".into()),
                        matrix_protocol: Some("stillness".into()),
                        cue: Some("Let images drift freely — resting near the 6 Hz Theta crossover.".into()),
                        reasoning: Some(format!("Theta={}%, Alpha={}%; guiding beat to {:.2} Hz.", s.theta, s.alpha, b)),
                        ..Default::default()
                    }
                }
            }
            "sustained_smr_focus" => {
                if s.in_zone_pct > 75.0 {
                    let thr = cur_thr + 2.0;
                    AdaptiveAction {
                        binaural_beat_hz: Some(14.5),
                        lab_focus_threshold: Some(thr),
                        matrix_protocol: Some("focus_lock".into()),
                        game_speed_scale: Some(1.12),
                        cue: Some("Strong focus streak — raising your challenge threshold slightly.".into()),
                        reasoning: Some(format!("In-zone {}% > 75%; shaping threshold {:.0} -> {:.0}.", s.in_zone_pct, cur_thr, thr)),
                        ..Default::default()
                    }
                } else if s.in_zone_pct < 25.0 {
                    let thr = cur_thr - 3.0;
                    AdaptiveAction {
                        binaural_beat_hz: Some(13.5),
                        lab_focus_threshold: Some(thr),
                        matrix_protocol: Some("focus_lock".into()),
                        game_speed_scale: Some(0.90),
                        cue: Some("Reset shoulders and breathe — easing threshold so you can lock back in.".into()),
                        reasoning: Some(format!("In-zone {}% < 25% (Focus={}); easing threshold {:.0} -> {:.0}.", s.in_zone_pct, s.focus, cur_thr, thr)),
                        ..Default::default()
                    }
                } else {
                    AdaptiveAction {
                        binaural_beat_hz: Some(14.0),
                        lab_focus_threshold: Some(cur_thr),
                        matrix_protocol: Some("focus_lock".into()),
                        game_speed_scale: Some(1.0),
                        cue: Some("Clean SMR focus zone — hold steady without jaw tension.".into()),
                        reasoning: Some(format!("Focus={}, Beta={}%, in-zone={}%; holding optimal band.", s.focus, s.beta, s.in_zone_pct)),
                        ..Default::default()
                    }
                }
            }
            "hrv_recovery" => {
                let coh = s.hrv_coherence.unwrap_or(50.0);
                let breath = if coh < 45.0 { "478" } else { "coherent" };
                AdaptiveAction {
                    binaural_beat_hz: Some(7.83),
                    binaural_carrier_hz: Some(174.0),
                    breath_pattern: Some(breath.into()),
                    matrix_protocol: Some("stillness".into()),
                    cue: Some("Lengthen your exhale — let heart rhythm and breath synchronize.".into()),
                    reasoning: Some(format!("HRV coherence={}%; pairing Schumann 7.83 Hz with '{breath}' breathing.", coh)),
                    ..Default::default()
                }
            }
            _ => {
                if s.beta > 28.0 || s.calm < 35.0 {
                    let b = (cur_beat - 1.0).max(7.83);
                    AdaptiveAction {
                        binaural_beat_hz: Some(b),
                        breath_pattern: Some("478".into()),
                        matrix_protocol: Some("stillness".into()),
                        game_speed_scale: Some(0.88),
                        cue: Some("Busy Beta detected — exhale slowly and let the falling code slow down.".into()),
                        reasoning: Some(format!("Beta={}%, Calm={}; guiding beat toward {:.2} Hz with 4-7-8 breath.", s.beta, s.calm, b)),
                        ..Default::default()
                    }
                } else {
                    let b = if s.alpha >= 32.0 { 7.83 } else { 9.5 };
                    AdaptiveAction {
                        binaural_beat_hz: Some(b),
                        breath_pattern: Some("coherent".into()),
                        matrix_protocol: Some("stillness".into()),
                        game_speed_scale: Some(1.0),
                        cue: Some("Luminous Alpha stillness — rest effortlessly in the rhythm.".into()),
                        reasoning: Some(format!("Alpha={}%, Calm={}; stabilizing at {:.2} Hz.", s.alpha, s.calm, b)),
                        ..Default::default()
                    }
                }
            }
        }
    }

    pub fn record_decision(&mut self, summary: TelemetrySummary, raw: &AdaptiveAction, source: &str) -> AiDecision {
        let clamped = clamp_action(raw, &self.actuators, &self.config);
        if let Some(v) = clamped.binaural_beat_hz { self.actuators.binaural_beat_hz = v; }
        if let Some(v) = clamped.binaural_carrier_hz { self.actuators.binaural_carrier_hz = v; }
        if let Some(v) = &clamped.breath_pattern { self.actuators.breath_pattern = v.clone(); }
        if let Some(v) = clamped.lab_focus_threshold { self.actuators.lab_focus_threshold = v; }
        if let Some(v) = &clamped.matrix_protocol { self.actuators.matrix_protocol = v.clone(); }
        if let Some(v) = &clamped.matrix_glyphs { self.actuators.matrix_glyphs = v.clone(); }
        if let Some(v) = clamped.game_speed_scale { self.actuators.game_speed_scale = v; }

        self.last_step_ts = now_sec();
        self.decision_seq += 1;
        let dec = AiDecision {
            seq: self.decision_seq,
            ts: (self.last_step_ts * 1000.0).round() / 1000.0,
            goal: self.config.goal.clone(),
            source: source.to_string(),
            telemetry: summary,
            action: clamped,
        };
        self.latest_decision = Some(dec.clone());
        if self.audit_log.len() >= 200 {
            self.audit_log.pop_back();
        }
        self.audit_log.push_front(dec.clone());
        dec
    }

    pub fn is_auto_due(&self) -> bool {
        self.config.enabled && (now_sec() - self.last_step_ts) >= self.config.interval_sec
    }

    pub fn export_audit_csv(&self) -> String {
        let mut out = String::from("seq,timestamp,goal,source,focus,calm,alpha,theta,beta,hrv_rmssd_ms,binaural_beat_hz,breath_pattern,lab_focus_threshold,cue,reasoning\n");
        for d in self.audit_log.iter().rev() {
            let hrv = d.telemetry.hrv_rmssd_ms.map(|v| v.to_string()).unwrap_or_default();
            let beat = d.action.binaural_beat_hz.map(|v| v.to_string()).unwrap_or_default();
            let breath = d.action.breath_pattern.clone().unwrap_or_default();
            let thr = d.action.lab_focus_threshold.map(|v| v.to_string()).unwrap_or_default();
            let cue = d.action.cue.clone().unwrap_or_default().replace('"', "'");
            let reason = d.action.reasoning.clone().unwrap_or_default().replace('"', "'");
            out.push_str(&format!(
                "{},{},{},{},{},{},{},{},{},{},{},{},{},\"{}\",\"{}\"\n",
                d.seq, d.ts, d.goal, d.source, d.telemetry.focus, d.telemetry.calm,
                d.telemetry.alpha, d.telemetry.theta, d.telemetry.beta, hrv,
                beat, breath, thr, cue, reason
            ));
        }
        out
    }

    pub fn status_json(&self) -> serde_json::Value {
        let log_slice: Vec<&AiDecision> = self.audit_log.iter().take(25).collect();
        serde_json::json!({
            "config": {
                "enabled": self.config.enabled,
                "goal": self.config.goal,
                "custom_goal": self.config.custom_goal,
                "provider": self.config.provider,
                "model": self.config.model,
                "base_url": self.config.base_url,
                "has_api_key": !self.config.api_key.is_empty(),
                "interval_sec": self.config.interval_sec,
                "allow_binaural": self.config.allow_binaural,
                "allow_breath": self.config.allow_breath,
                "allow_lab_threshold": self.config.allow_lab_threshold,
                "allow_matrix": self.config.allow_matrix,
                "allow_game": self.config.allow_game,
            },
            "actuators": self.actuators,
            "telemetry_summary": self.summarize_window(),
            "latest_decision": self.latest_decision,
            "decision_seq": self.decision_seq,
            "audit_log": log_slice,
        })
    }
}

/// Optional async LLM call (Ollama or OpenAI-compatible). Returns `None` on offline/timeout so caller falls back cleanly.
pub async fn call_llm_provider(
    cfg: &AiCoachConfig,
    actuators: &ActuatorState,
    summary: &TelemetrySummary,
) -> Option<(AdaptiveAction, &'static str)> {
    if cfg.provider == "builtin" {
        return None;
    }

    let sys_prompt = "You are a closed-loop EEG neurofeedback controller. Reply ONLY with JSON containing any of: binaural_beat_hz (1.5-40), binaural_carrier_hz (130-432), breath_pattern (coherent|box|478|off), lab_focus_threshold (20-80), matrix_protocol (stillness|ml_shift|focus_lock), matrix_glyphs (katakana|spanish|binary|math), game_speed_scale (0.75-1.3), cue (<=12 words), reasoning (1 sentence).";
    let user_data = serde_json::json!({
        "goal": cfg.goal,
        "custom_goal": cfg.custom_goal,
        "actuators": actuators,
        "telemetry": summary,
    });

    let client = reqwest::Client::new();

    if cfg.provider == "ollama" || cfg.provider == "auto" {
        let base = if cfg.base_url.is_empty() { "http://127.0.0.1:11434" } else { cfg.base_url.trim_end_matches('/') };
        let model = if cfg.model.is_empty() { "llama3.2:1b" } else { &cfg.model };
        if let Ok(resp) = client
            .post(format!("{base}/api/generate"))
            .json(&serde_json::json!({
                "model": model,
                "prompt": format!("{sys_prompt}\nDATA: {user_data}\nJSON:"),
                "format": "json",
                "stream": false,
            }))
            .timeout(Duration::from_secs(3))
            .send()
            .await
        {
            if let Ok(val) = resp.json::<serde_json::Value>().await {
                if let Some(txt) = val.get("response").and_then(|v| v.as_str()) {
                    if let Ok(act) = serde_json::from_str::<AdaptiveAction>(txt) {
                        return Some((act, "ollama"));
                    }
                }
            }
        }
        if cfg.provider == "ollama" {
            return None;
        }
    }

    if cfg.provider == "openai_compat" {
        let base = if cfg.base_url.is_empty() { "http://127.0.0.1:1234/v1" } else { cfg.base_url.trim_end_matches('/') };
        let model = if cfg.model.is_empty() { "gpt-4o-mini" } else { &cfg.model };
        let mut req = client
            .post(format!("{base}/chat/completions"))
            .json(&serde_json::json!({
                "model": model,
                "response_format": { "type": "json_object" },
                "messages": [
                    { "role": "system", "content": sys_prompt },
                    { "role": "user", "content": user_data.to_string() },
                ]
            }))
            .timeout(Duration::from_secs(6));
        if !cfg.api_key.is_empty() {
            req = req.bearer_auth(&cfg.api_key);
        }
        if let Ok(resp) = req.send().await {
            if let Ok(val) = resp.json::<serde_json::Value>().await {
                if let Some(txt) = val["choices"][0]["message"]["content"].as_str() {
                    if let Ok(act) = serde_json::from_str::<AdaptiveAction>(txt) {
                        return Some((act, "openai_compat"));
                    }
                }
            }
        }
    }

    None
}
