//! Longitudinal Brain Analytics & Printable Report Generator (Rust).

use std::collections::HashMap;

use chrono::{DateTime, Local};
use serde::Serialize;

use crate::recorder::RecordingSummary;
use crate::trainer::TrainingHistoryEntry;

#[derive(Clone, Debug, Serialize)]
pub struct ProgramBreakdown {
    pub program_id: String,
    pub program_title: String,
    pub sessions: usize,
    pub minutes: f64,
    pub avg_reward_rate_pct: f64,
    pub avg_delta_score: f64,
    pub pathways: u32,
}

#[derive(Clone, Debug, Serialize)]
pub struct AnalyticsOverview {
    pub total_sessions: usize,
    pub total_minutes: f64,
    pub total_pathways: u32,
    pub total_recordings: usize,
    pub avg_reward_rate_pct: f64,
    pub avg_delta_score: f64,
    pub avg_calm_gain: Option<f64>,
    pub avg_mood_gain: Option<f64>,
    pub avg_clarity_gain: Option<f64>,
    pub by_program: HashMap<String, ProgramBreakdown>,
    pub recent_sessions: Vec<TrainingHistoryEntry>,
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn build_overview(history: &[TrainingHistoryEntry], recordings: &[RecordingSummary]) -> AnalyticsOverview {
    let total_sessions = history.len();
    let total_sec: f64 = history.iter().map(|h| h.duration_sec).sum();
    let total_minutes = round1(total_sec / 60.0);
    let total_pathways: u32 = history.iter().map(|h| h.pathways_activated).sum();

    let (avg_reward_rate_pct, avg_delta_score) = if total_sessions > 0 {
        let r_sum: f64 = history.iter().map(|h| h.reward_rate_pct).sum();
        let d_sum: f64 = history.iter().map(|h| h.delta_score).sum();
        (round1(r_sum / total_sessions as f64), round1(d_sum / total_sessions as f64))
    } else {
        (0.0, 0.0)
    };

    let mut calm_gains = Vec::new();
    let mut mood_gains = Vec::new();
    let mut clarity_gains = Vec::new();

    struct Acc {
        title: String,
        sessions: usize,
        minutes: f64,
        reward_sum: f64,
        delta_sum: f64,
        pathways: u32,
    }
    let mut map: HashMap<String, Acc> = HashMap::new();

    for h in history {
        let entry = map.entry(h.program_id.clone()).or_insert_with(|| Acc {
            title: h.program_title.clone(),
            sessions: 0,
            minutes: 0.0,
            reward_sum: 0.0,
            delta_sum: 0.0,
            pathways: 0,
        });
        entry.sessions += 1;
        entry.minutes += h.duration_sec / 60.0;
        entry.reward_sum += h.reward_rate_pct;
        entry.delta_sum += h.delta_score;
        entry.pathways += h.pathways_activated;

        if let Some(post) = &h.post_checkin {
            calm_gains.push((post.calm - h.pre_checkin.calm) as f64);
            mood_gains.push((post.mood - h.pre_checkin.mood) as f64);
            clarity_gains.push((post.clarity - h.pre_checkin.clarity) as f64);
        }
    }

    let mut by_program = HashMap::new();
    for (pid, acc) in map {
        let n = acc.sessions.max(1) as f64;
        by_program.insert(
            pid.clone(),
            ProgramBreakdown {
                program_id: pid,
                program_title: acc.title,
                sessions: acc.sessions,
                minutes: round1(acc.minutes),
                avg_reward_rate_pct: round1(acc.reward_sum / n),
                avg_delta_score: round1(acc.delta_sum / n),
                pathways: acc.pathways,
            },
        );
    }

    let avg_opt = |v: Vec<f64>| {
        (!v.is_empty()).then(|| round2(v.iter().sum::<f64>() / v.len() as f64))
    };

    let start = history.len().saturating_sub(30);
    let mut recent: Vec<TrainingHistoryEntry> = history[start..].to_vec();
    recent.reverse();

    AnalyticsOverview {
        total_sessions,
        total_minutes,
        total_pathways,
        total_recordings: recordings.len(),
        avg_reward_rate_pct,
        avg_delta_score,
        avg_calm_gain: avg_opt(calm_gains),
        avg_mood_gain: avg_opt(mood_gains),
        avg_clarity_gain: avg_opt(clarity_gains),
        by_program,
        recent_sessions: recent,
    }
}

fn fmt_gain(g: Option<f64>) -> String {
    match g {
        Some(v) => format!("{}{v:.2}", if v >= 0.0 { "+" } else { "" }),
        None => "—".into(),
    }
}

fn fmt_ts(ts: f64) -> String {
    let secs = ts as i64;
    DateTime::from_timestamp(secs, 0)
        .map(|dt| dt.with_timezone(&Local).format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_else(|| "—".into())
}

pub fn render_printable_report_html(ov: &AnalyticsOverview) -> String {
    let now_str = Local::now().format("%Y-%m-%d %H:%M").to_string();
    let mut prog_rows = String::new();
    let mut progs: Vec<&ProgramBreakdown> = ov.by_program.values().collect();
    progs.sort_by(|a, b| b.sessions.cmp(&a.sessions));
    for p in progs {
        let sign = if p.avg_delta_score >= 0.0 { "+" } else { "" };
        prog_rows.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td>{:.1} min</td><td>{:.1}%</td><td>{sign}{:.1}</td><td>{}</td></tr>\n",
            html_escape(&p.program_title),
            p.sessions,
            p.minutes,
            p.avg_reward_rate_pct,
            p.avg_delta_score,
            p.pathways
        ));
    }
    if prog_rows.is_empty() {
        prog_rows.push_str("<tr><td colspan=\"6\" class=\"empty\">No completed training sessions yet.</td></tr>");
    }

    let mut sess_rows = String::new();
    for s in &ov.recent_sessions {
        let sign = if s.delta_score >= 0.0 { "+" } else { "" };
        sess_rows.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td>{:.1} min</td><td>{:.1}%</td><td>{sign}{:.1}</td><td>{}</td></tr>\n",
            html_escape(&fmt_ts(s.ts)),
            html_escape(&s.program_title),
            s.duration_sec / 60.0,
            s.reward_rate_pct,
            s.delta_score,
            s.pathways_activated
        ));
    }
    if sess_rows.is_empty() {
        sess_rows.push_str("<tr><td colspan=\"6\" class=\"empty\">Complete a guided training session in the Train tab to populate your log.</td></tr>");
    }

    let delta_sign = if ov.avg_delta_score >= 0.0 { "+" } else { "" };

    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8" />
<title>Brain Museum Studio — Longitudinal Neuro-Training Report</title>
<style>
  :root {{ color-scheme: light; }}
  body {{ font-family: -apple-system, BlinkMacSystemFont, "Inter", "Segoe UI", Roboto, sans-serif; color: #111827; background: #f8fafc; margin: 0; padding: 32px; }}
  .sheet {{ max-width: 960px; margin: 0 auto; background: #ffffff; border: 1px solid #e2e8f0; border-radius: 16px; padding: 32px 36px; box-shadow: 0 8px 28px rgba(15, 23, 42, 0.06); }}
  .head {{ display: flex; justify-content: space-between; align-items: flex-start; gap: 16px; border-bottom: 1px solid #e2e8f0; padding-bottom: 18px; margin-bottom: 24px; }}
  .eyebrow {{ font-size: 12px; font-weight: 700; letter-spacing: 0.08em; text-transform: uppercase; color: #0071e3; }}
  h1 {{ margin: 4px 0 6px; font-size: 24px; letter-spacing: -0.02em; }}
  .sub {{ color: #475569; font-size: 13px; }}
  .btn-print {{ background: #0071e3; color: #fff; border: none; border-radius: 999px; padding: 10px 18px; font-weight: 600; cursor: pointer; font-size: 13px; }}
  .kpis {{ display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 12px; margin-bottom: 24px; }}
  .kpi {{ background: #f8fafc; border: 1px solid #e2e8f0; border-radius: 12px; padding: 14px; }}
  .kpi-lbl {{ font-size: 11px; text-transform: uppercase; letter-spacing: 0.06em; color: #64748b; font-weight: 600; }}
  .kpi-val {{ font-size: 22px; font-weight: 700; margin-top: 4px; color: #0f172a; }}
  h2 {{ font-size: 15px; margin: 22px 0 10px; color: #0f172a; }}
  table {{ width: 100%; border-collapse: collapse; font-size: 13px; }}
  th, td {{ text-align: left; padding: 9px 10px; border-bottom: 1px solid #e2e8f0; }}
  th {{ font-size: 11px; text-transform: uppercase; letter-spacing: 0.05em; color: #64748b; background: #f8fafc; }}
  .empty {{ text-align: center; color: #64748b; padding: 18px; }}
  .footer {{ margin-top: 26px; padding-top: 14px; border-top: 1px solid #e2e8f0; font-size: 12px; color: #64748b; }}
  @media print {{
    body {{ background: #fff; padding: 0; }}
    .sheet {{ border: none; box-shadow: none; padding: 0; }}
    .btn-print {{ display: none; }}
  }}
</style>
</head>
<body>
  <div class="sheet">
    <div class="head">
      <div>
        <div class="eyebrow">Brain Museum Studio · Longitudinal Analytics</div>
        <h1>Neuro-Training Progress Report</h1>
        <div class="sub">Generated {now} · EEG Recordings Stored: {recs}</div>
      </div>
      <button class="btn-print" onclick="window.print()">Print / Save PDF</button>
    </div>

    <div class="kpis">
      <div class="kpi"><div class="kpi-lbl">Sessions Completed</div><div class="kpi-val">{sessions}</div></div>
      <div class="kpi"><div class="kpi-lbl">Total Training Time</div><div class="kpi-val">{mins:.1} min</div></div>
      <div class="kpi"><div class="kpi-lbl">Avg Reward Rate</div><div class="kpi-val">{reward:.1}%</div></div>
      <div class="kpi"><div class="kpi-lbl">Avg Baseline Delta</div><div class="kpi-val">{delta_sign}{delta:.1}</div></div>
    </div>

    <div class="kpis">
      <div class="kpi"><div class="kpi-lbl">Forest Pathways Awakened</div><div class="kpi-val">{pathways}</div></div>
      <div class="kpi"><div class="kpi-lbl">Check-In Calm Shift</div><div class="kpi-val">{calm_g}</div></div>
      <div class="kpi"><div class="kpi-lbl">Check-In Mood Shift</div><div class="kpi-val">{mood_g}</div></div>
      <div class="kpi"><div class="kpi-lbl">Check-In Clarity Shift</div><div class="kpi-val">{clarity_g}</div></div>
    </div>

    <h2>Performance by Neuro-Training Track</h2>
    <table>
      <thead><tr><th>Track</th><th>Sessions</th><th>Time</th><th>Avg Reward %</th><th>Avg Delta</th><th>Pathways</th></tr></thead>
      <tbody>{prog_rows}</tbody>
    </table>

    <h2>Recent Sessions (Last 30)</h2>
    <table>
      <thead><tr><th>Date</th><th>Track</th><th>Duration</th><th>Reward %</th><th>Delta</th><th>Pathways</th></tr></thead>
      <tbody>{sess_rows}</tbody>
    </table>

    <div class="footer">
      <strong>Experimental Self-Regulation Notice:</strong> Brain Museum Studio is an experimental BCI, neurofeedback exploration, and wellness training toolkit. It is not a medical device and is not intended to diagnose, treat, cure, or prevent any disease or condition.
    </div>
  </div>
</body>
</html>
"#,
        now = html_escape(&now_str),
        recs = ov.total_recordings,
        sessions = ov.total_sessions,
        mins = ov.total_minutes,
        reward = ov.avg_reward_rate_pct,
        delta_sign = delta_sign,
        delta = ov.avg_delta_score,
        pathways = ov.total_pathways,
        calm_g = fmt_gain(ov.avg_calm_gain),
        mood_g = fmt_gain(ov.avg_mood_gain),
        clarity_g = fmt_gain(ov.avg_clarity_gain),
    )
}
