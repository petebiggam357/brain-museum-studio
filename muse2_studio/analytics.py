"""Longitudinal Brain Analytics & Printable Report Generator (Python)."""

from __future__ import annotations

import html
from datetime import datetime
from typing import Any, Dict, List


def build_overview(history: List[Dict[str, Any]], recordings: List[Dict[str, Any]]) -> Dict[str, Any]:
    """Compute longitudinal session metrics and per-program breakdowns."""
    total_sessions = len(history)
    total_sec = sum(float(h.get("duration_sec") or 0.0) for h in history)
    total_minutes = round(total_sec / 60.0, 1)
    total_pathways = sum(int(h.get("pathways_activated") or 0) for h in history)

    if total_sessions > 0:
        avg_reward = round(sum(float(h.get("reward_rate_pct") or 0.0) for h in history) / total_sessions, 1)
        avg_delta = round(sum(float(h.get("delta_score") or 0.0) for h in history) / total_sessions, 1)
    else:
        avg_reward = 0.0
        avg_delta = 0.0

    calm_gains: List[float] = []
    mood_gains: List[float] = []
    clarity_gains: List[float] = []
    by_program: Dict[str, Dict[str, Any]] = {}

    for h in history:
        pid = str(h.get("program_id") or "calm_stress_relief")
        title = str(h.get("program_title") or pid)
        entry = by_program.setdefault(
            pid,
            {
                "program_id": pid,
                "program_title": title,
                "sessions": 0,
                "minutes": 0.0,
                "avg_reward_rate_pct": 0.0,
                "avg_delta_score": 0.0,
                "pathways": 0,
                "_reward_sum": 0.0,
                "_delta_sum": 0.0,
            },
        )
        entry["sessions"] += 1
        entry["minutes"] = round(entry["minutes"] + float(h.get("duration_sec") or 0.0) / 60.0, 1)
        entry["pathways"] += int(h.get("pathways_activated") or 0)
        entry["_reward_sum"] += float(h.get("reward_rate_pct") or 0.0)
        entry["_delta_sum"] += float(h.get("delta_score") or 0.0)

        pre = h.get("pre_checkin")
        post = h.get("post_checkin")
        if isinstance(pre, dict) and isinstance(post, dict):
            calm_gains.append(float(post.get("calm", 3)) - float(pre.get("calm", 3)))
            mood_gains.append(float(post.get("mood", 3)) - float(pre.get("mood", 3)))
            clarity_gains.append(float(post.get("clarity", 3)) - float(pre.get("clarity", 3)))

    for p in by_program.values():
        n = max(1, p["sessions"])
        p["avg_reward_rate_pct"] = round(p.pop("_reward_sum") / n, 1)
        p["avg_delta_score"] = round(p.pop("_delta_sum") / n, 1)

    return {
        "total_sessions": total_sessions,
        "total_minutes": total_minutes,
        "total_pathways": total_pathways,
        "total_recordings": len(recordings),
        "avg_reward_rate_pct": avg_reward,
        "avg_delta_score": avg_delta,
        "avg_calm_gain": round(sum(calm_gains) / len(calm_gains), 2) if calm_gains else None,
        "avg_mood_gain": round(sum(mood_gains) / len(mood_gains), 2) if mood_gains else None,
        "avg_clarity_gain": round(sum(clarity_gains) / len(clarity_gains), 2) if clarity_gains else None,
        "by_program": by_program,
        "recent_sessions": list(history[-30:])[::-1],
    }


def _fmt_gain(v: Any) -> str:
    if v is None:
        return "—"
    return f"{'+' if float(v) >= 0 else ''}{v}"


def render_printable_report_html(overview: Dict[str, Any]) -> str:
    """Render a clean, self-contained printable HTML neuro-training report (Save as PDF ready)."""
    now_str = datetime.now().strftime("%Y-%m-%d %H:%M")
    prog_rows = []
    for p in (overview.get("by_program") or {}).values():
        sign = "+" if p["avg_delta_score"] >= 0 else ""
        prog_rows.append(
            f"<tr><td>{html.escape(str(p['program_title']))}</td>"
            f"<td>{p['sessions']}</td>"
            f"<td>{p['minutes']} min</td>"
            f"<td>{p['avg_reward_rate_pct']}%</td>"
            f"<td>{sign}{p['avg_delta_score']}</td>"
            f"<td>{p['pathways']}</td></tr>"
        )
    prog_tbody = "\n".join(prog_rows) or '<tr><td colspan="6" class="empty">No completed training sessions yet.</td></tr>'

    sess_rows = []
    for s in (overview.get("recent_sessions") or []):
        dt = datetime.fromtimestamp(float(s.get("ts") or 0.0)).strftime("%Y-%m-%d %H:%M") if s.get("ts") else "—"
        delta = float(s.get("delta_score") or 0.0)
        sign = "+" if delta >= 0 else ""
        sess_rows.append(
            f"<tr><td>{html.escape(dt)}</td>"
            f"<td>{html.escape(str(s.get('program_title') or s.get('program_id')))}</td>"
            f"<td>{round(float(s.get('duration_sec') or 0.0) / 60.0, 1)} min</td>"
            f"<td>{s.get('reward_rate_pct', 0)}%</td>"
            f"<td>{sign}{delta}</td>"
            f"<td>{s.get('pathways_activated', 0)}</td></tr>"
        )
    sess_tbody = "\n".join(sess_rows) or '<tr><td colspan="6" class="empty">Complete a guided training session in the Train tab to populate your log.</td></tr>'

    delta_top = overview.get("avg_delta_score", 0.0)
    delta_top_str = f"{'+' if delta_top >= 0 else ''}{delta_top}"

    return f"""<!DOCTYPE html>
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
        <div class="sub">Generated {html.escape(now_str)} · EEG Recordings Stored: {overview.get('total_recordings', 0)}</div>
      </div>
      <button class="btn-print" onclick="window.print()">Print / Save PDF</button>
    </div>

    <div class="kpis">
      <div class="kpi"><div class="kpi-lbl">Sessions Completed</div><div class="kpi-val">{overview.get('total_sessions', 0)}</div></div>
      <div class="kpi"><div class="kpi-lbl">Total Training Time</div><div class="kpi-val">{overview.get('total_minutes', 0)} min</div></div>
      <div class="kpi"><div class="kpi-lbl">Avg Reward Rate</div><div class="kpi-val">{overview.get('avg_reward_rate_pct', 0)}%</div></div>
      <div class="kpi"><div class="kpi-lbl">Avg Baseline Delta</div><div class="kpi-val">{delta_top_str}</div></div>
    </div>

    <div class="kpis">
      <div class="kpi"><div class="kpi-lbl">Forest Pathways Awakened</div><div class="kpi-val">{overview.get('total_pathways', 0)}</div></div>
      <div class="kpi"><div class="kpi-lbl">Check-In Calm Shift</div><div class="kpi-val">{_fmt_gain(overview.get('avg_calm_gain'))}</div></div>
      <div class="kpi"><div class="kpi-lbl">Check-In Mood Shift</div><div class="kpi-val">{_fmt_gain(overview.get('avg_mood_gain'))}</div></div>
      <div class="kpi"><div class="kpi-lbl">Check-In Clarity Shift</div><div class="kpi-val">{_fmt_gain(overview.get('avg_clarity_gain'))}</div></div>
    </div>

    <h2>Performance by Neuro-Training Track</h2>
    <table>
      <thead><tr><th>Track</th><th>Sessions</th><th>Time</th><th>Avg Reward %</th><th>Avg Delta</th><th>Pathways</th></tr></thead>
      <tbody>{prog_tbody}</tbody>
    </table>

    <h2>Recent Sessions (Last 30)</h2>
    <table>
      <thead><tr><th>Date</th><th>Track</th><th>Duration</th><th>Reward %</th><th>Delta</th><th>Pathways</th></tr></thead>
      <tbody>{sess_tbody}</tbody>
    </table>

    <div class="footer">
      <strong>Experimental Self-Regulation Notice:</strong> Brain Museum Studio is an experimental BCI, neurofeedback exploration, and wellness training toolkit. It is not a medical device and is not intended to diagnose, treat, cure, or prevent any disease or condition.
    </div>
  </div>
</body>
</html>
"""
