"""AI-Guided Neuro-Training Programs Engine (Python).

Implements 5 evidence-inspired self-regulation & wellness neurofeedback tracks
with 60s personal baseline capture, 65-75% auto-shaping operant conditioning,
artifact-gated rewards, pre/post check-ins, and persistent multi-week history.

Disclaimer: Experimental self-regulation & wellness training — not a medical
device and not intended to diagnose, treat, cure, or prevent any condition.
"""

from __future__ import annotations

import json
import time
from pathlib import Path
from typing import Any, Dict, List, Optional

PROGRAMS: Dict[str, Dict[str, Any]] = {
    "calm_stress_relief": {
        "id": "calm_stress_relief",
        "title": "Calm & Stress Relief",
        "subtitle": "Anxiety-Reduction Wellness · Alpha ↑ & High-Beta ↓",
        "biomarker": "Alpha / High-Beta Balance + HRV Coherence",
        "landmark": "Lotus Spirit Pond",
        "binaural_hz": 8.5,
        "breath": "478",
        "wellness_notice": "Wellness self-regulation track (non-medical). If you are experiencing severe anxiety or distress, call/text 988 (US) or visit findahelpline.com.",
    },
    "mood_uplift_faa": {
        "id": "mood_uplift_faa",
        "title": "Mood Uplift (FAA Balance)",
        "subtitle": "Emotional Balance · Frontal Alpha Asymmetry (AF8 − AF7) ↑",
        "biomarker": "Frontal Alpha Asymmetry (FAA) + HRV",
        "landmark": "Resonance Crystal Monolith",
        "binaural_hz": 9.5,
        "breath": "coherent",
        "wellness_notice": "Experimental FAA wellness training (non-medical). Not a substitute for clinical care for depression. Support: 988 (US) / findahelpline.com.",
    },
    "executive_function": {
        "id": "executive_function",
        "title": "Executive Function & Clarity",
        "subtitle": "Working Memory & Attention · Theta/Beta Ratio ↓ & SMR ↑",
        "biomarker": "Theta/Beta Ratio (TBR ↓) + Focus",
        "landmark": "Ancient Lantern Shrine",
        "binaural_hz": 14.5,
        "breath": "box",
        "wellness_notice": "Experimental cognitive attention training (non-medical).",
    },
    "deep_rest_sleep": {
        "id": "deep_rest_sleep",
        "title": "Deep Rest & Sleep Prep",
        "subtitle": "Wind-Down · Alpha → Theta Descent + HRV ↑",
        "biomarker": "Theta + Calm + HRV RMSSD",
        "landmark": "Whispering Wind Arch",
        "binaural_hz": 6.0,
        "breath": "478",
        "wellness_notice": "Relaxation & wind-down training (non-medical).",
    },
    "creative_flow": {
        "id": "creative_flow",
        "title": "Peak Flow & Creative Insight",
        "subtitle": "Lucid Alpha–Theta Crossover (Delta Guard)",
        "biomarker": "Alpha + Theta Crossover",
        "landmark": "Starlight Firefly Tree",
        "binaural_hz": 6.5,
        "breath": "coherent",
        "wellness_notice": "Creative neurofeedback exploration (non-medical).",
    },
}


def compute_program_score(program_id: str, frame: Dict[str, Any]) -> float:
    """Return a 0..100 composite biomarker score for the selected training track."""
    m = frame.get("metrics") or {}
    rel = (frame.get("bands") or {}).get("relative") or {}
    alpha = float(rel.get("alpha") or 0.0)
    theta = float(rel.get("theta") or 0.0)
    delta = float(rel.get("delta") or 0.0)
    high_beta = float(m.get("high_beta") or 0.0)
    faa = float(m.get("faa") or 0.0)
    tbr = float(m.get("tbr") or 1.5)
    focus = float(m.get("focus") or 0.0)
    calm = float(m.get("calm") or 0.0)
    hrv_coh = float(m.get("hrv_coherence") or 50.0)

    if program_id == "mood_uplift_faa":
        # FAA typically in [-0.6, +0.6]; center 0.0 -> 50, +0.25 -> ~75
        faa_scaled = max(0.0, min(100.0, 50.0 + faa * 100.0))
        return round(0.55 * faa_scaled + 0.25 * min(100.0, alpha * 2.2) + 0.20 * hrv_coh, 1)

    if program_id == "executive_function":
        # Lower TBR (e.g. 0.6..1.2) -> higher score; guard against high_beta strain (>22%)
        tbr_score = max(0.0, min(100.0, 100.0 - tbr * 28.0))
        strain_pen = max(0.0, (high_beta - 22.0) * 1.5)
        return round(max(0.0, min(100.0, 0.50 * tbr_score + 0.50 * focus - strain_pen)), 1)

    if program_id == "deep_rest_sleep":
        return round(max(0.0, min(100.0, 0.45 * min(100.0, theta * 2.6) + 0.35 * calm + 0.20 * hrv_coh)), 1)

    if program_id == "creative_flow":
        drowsy_pen = max(0.0, (delta - 35.0) * 1.8)
        crossover = min(100.0, (alpha + theta) * 1.35)
        return round(max(0.0, min(100.0, crossover - drowsy_pen)), 1)

    # Default: calm_stress_relief
    hb_relief = max(0.0, min(100.0, 100.0 - high_beta * 2.4))
    return round(max(0.0, min(100.0, 0.40 * min(100.0, alpha * 2.3) + 0.35 * hb_relief + 0.25 * hrv_coh)), 1)


class NeuroTrainerEngine:
    """Manages structured 3-phase neuro-training sessions with 65-75% auto-shaping."""

    def __init__(self, history_path: Path) -> None:
        self.history_path = history_path
        self.history_path.parent.mkdir(parents=True, exist_ok=True)
        self.history: List[Dict[str, Any]] = self._load_history()

        self.phase: str = "idle"  # idle | baseline | training | cooldown | complete
        self.program_id: str = "calm_stress_relief"
        self.duration_sec: float = 600.0
        self.baseline_sec: float = 60.0
        self.cooldown_sec: float = 30.0
        self.phase_start_ts: float = 0.0
        self.session_start_ts: float = 0.0

        self.baseline_samples: List[float] = []
        self.baseline_mean: float = 50.0
        self.target_threshold: float = 54.0
        self.live_score: float = 0.0
        self.in_reward: bool = False
        self.artifact_paused: bool = False

        self.training_samples: List[float] = []
        self.reward_hits: int = 0
        self.reward_total: int = 0
        self.recent_hits: int = 0
        self.recent_total: int = 0
        self.last_shape_ts: float = 0.0
        self.pathways_activated: int = 0
        self.cue: str = "Select a training track to begin."
        self.pre_checkin: Dict[str, Any] = {"calm": 3, "mood": 3, "clarity": 3}
        self.last_completed: Optional[Dict[str, Any]] = None

    def _load_history(self) -> List[Dict[str, Any]]:
        if self.history_path.exists():
            try:
                data = json.loads(self.history_path.read_text(encoding="utf-8"))
                if isinstance(data, list):
                    return data
            except Exception:
                pass
        return []

    def _save_history(self) -> None:
        try:
            self.history_path.write_text(json.dumps(self.history[-100:], indent=2), encoding="utf-8")
        except Exception:
            pass

    def start(
        self,
        program_id: str = "calm_stress_relief",
        duration_min: float = 10.0,
        pre_checkin: Optional[Dict[str, Any]] = None,
    ) -> Dict[str, Any]:
        if program_id not in PROGRAMS:
            program_id = "calm_stress_relief"
        now = time.time()
        self.program_id = program_id
        self.duration_sec = max(60.0, min(1800.0, float(duration_min) * 60.0))
        # Fast 15s baseline / 10s cooldown when running 1-min Demo so users can test full cycle quickly
        self.baseline_sec = 15.0 if self.duration_sec <= 90.0 else 60.0
        self.cooldown_sec = 10.0 if self.duration_sec <= 90.0 else 30.0
        self.phase = "baseline"
        self.phase_start_ts = now
        self.session_start_ts = now
        self.last_shape_ts = now

        self.baseline_samples = []
        self.training_samples = []
        self.baseline_mean = 50.0
        self.target_threshold = 54.0
        self.reward_hits = 0
        self.reward_total = 0
        self.recent_hits = 0
        self.recent_total = 0
        self.pathways_activated = 0
        self.in_reward = False
        self.artifact_paused = False
        self.pre_checkin = dict(pre_checkin or {"calm": 3, "mood": 3, "clarity": 3})
        self.cue = f"Measuring your personal baseline ({int(self.baseline_sec)}s) — sit comfortably and breathe naturally."
        return self.status()

    def record_pathway(self) -> Dict[str, Any]:
        self.pathways_activated += 1
        return {"pathways_activated": self.pathways_activated}

    def stop(self) -> Dict[str, Any]:
        if self.phase in ("baseline", "training", "cooldown"):
            self._finalize_session()
        return self.status()

    def save_post_checkin(self, checkin: Dict[str, Any]) -> Dict[str, Any]:
        if self.last_completed is not None:
            self.last_completed["post_checkin"] = {
                "calm": int(checkin.get("calm", 3)),
                "mood": int(checkin.get("mood", 3)),
                "clarity": int(checkin.get("clarity", 3)),
                "note": str(checkin.get("note", ""))[:200],
            }
            if self.history and self.history[-1].get("id") == self.last_completed.get("id"):
                self.history[-1] = self.last_completed
                self._save_history()
        return self.status()

    def _finalize_session(self) -> None:
        now = time.time()
        dur = round(max(1.0, now - self.session_start_ts), 1)
        avg_score = round(sum(self.training_samples) / len(self.training_samples), 1) if self.training_samples else round(self.baseline_mean, 1)
        delta = round(avg_score - self.baseline_mean, 1)
        reward_rate = round(100.0 * self.reward_hits / self.reward_total, 1) if self.reward_total > 0 else 0.0
        prog = PROGRAMS[self.program_id]
        sign = "+" if delta >= 0 else ""
        debrief = (
            f"Completed {prog['title']} ({int(dur)}s). Biomarker shifted {sign}{delta} vs today's baseline "
            f"({self.baseline_mean:.1f} → {avg_score:.1f}) with {reward_rate:.0f}% operant reward rate "
            f"and {self.pathways_activated} forest pathways activated."
        )
        entry = {
            "id": f"train_{int(now)}",
            "ts": round(now, 1),
            "program_id": self.program_id,
            "program_title": prog["title"],
            "duration_sec": dur,
            "baseline_score": round(self.baseline_mean, 1),
            "session_avg_score": avg_score,
            "delta_score": delta,
            "reward_rate_pct": reward_rate,
            "pathways_activated": self.pathways_activated,
            "pre_checkin": self.pre_checkin,
            "post_checkin": None,
            "debrief": debrief,
        }
        self.last_completed = entry
        self.history.append(entry)
        self._save_history()
        self.phase = "complete"
        self.in_reward = False
        self.cue = debrief

    def step(self, frame: Dict[str, Any]) -> Dict[str, Any]:
        score = compute_program_score(self.program_id, frame)
        self.live_score = score
        if self.phase in ("idle", "complete"):
            return self.live_payload()

        now = time.time()
        art = float((frame.get("metrics") or {}).get("artifact_pct") or 0.0)
        self.artifact_paused = art > 15.0

        if self.phase == "baseline":
            if not self.artifact_paused:
                self.baseline_samples.append(score)
            if (now - self.phase_start_ts) >= self.baseline_sec:
                if self.baseline_samples:
                    self.baseline_mean = round(sum(self.baseline_samples) / len(self.baseline_samples), 1)
                self.target_threshold = round(max(20.0, min(85.0, self.baseline_mean + 3.0)), 1)
                self.phase = "training"
                self.phase_start_ts = now
                self.last_shape_ts = now
                self.cue = f"Baseline locked ({self.baseline_mean:.0f}). Concentrate gently to charge forest landmarks!"

        elif self.phase == "training":
            train_dur = max(20.0, self.duration_sec - self.baseline_sec - self.cooldown_sec)
            if not self.artifact_paused:
                self.training_samples.append(score)
                self.reward_total += 1
                self.recent_total += 1
                self.in_reward = score >= self.target_threshold
                if self.in_reward:
                    self.reward_hits += 1
                    self.recent_hits += 1
            else:
                self.in_reward = False

            # Auto-Shaping every 15s toward 65-75% optimal operant reward rate
            if (now - self.last_shape_ts) >= 15.0 and self.recent_total >= 20:
                recent_rate = 100.0 * self.recent_hits / self.recent_total
                if recent_rate > 78.0:
                    self.target_threshold = round(min(88.0, self.target_threshold + 2.5), 1)
                    self.cue = f"Strong mastery ({recent_rate:.0f}%) — nudging target up to {self.target_threshold:.0f} to deepen neuroplasticity."
                elif recent_rate < 58.0:
                    self.target_threshold = round(max(18.0, self.target_threshold - 2.5), 1)
                    self.cue = f"Easing target to {self.target_threshold:.0f} — soften your breath and let the reward ring glow."
                else:
                    self.cue = f"Optimal 65–75% neuroplasticity zone ({recent_rate:.0f}%) — keep flowing steadily."
                self.recent_hits = 0
                self.recent_total = 0
                self.last_shape_ts = now

            if (now - self.phase_start_ts) >= train_dur:
                self.phase = "cooldown"
                self.phase_start_ts = now
                self.in_reward = False
                self.cue = "Cool-down integration — take 3 slow breaths and notice how your mind feels."

        elif self.phase == "cooldown":
            if (now - self.phase_start_ts) >= self.cooldown_sec:
                self._finalize_session()

        return self.live_payload()

    def live_payload(self) -> Dict[str, Any]:
        now = time.time()
        elapsed = max(0.0, now - self.session_start_ts) if self.phase not in ("idle", "complete") else 0.0
        remaining = max(0.0, self.duration_sec - elapsed) if self.phase not in ("idle", "complete") else 0.0
        reward_rate = round(100.0 * self.reward_hits / self.reward_total, 1) if self.reward_total > 0 else 0.0
        return {
            "phase": self.phase,
            "program_id": self.program_id,
            "program_title": PROGRAMS[self.program_id]["title"],
            "remaining_sec": round(remaining, 1),
            "baseline_mean": round(self.baseline_mean, 1),
            "target_threshold": round(self.target_threshold, 1),
            "live_score": round(self.live_score, 1),
            "delta_vs_baseline": round(self.live_score - self.baseline_mean, 1),
            "in_reward": self.in_reward,
            "artifact_paused": self.artifact_paused,
            "reward_rate_pct": reward_rate,
            "pathways_activated": self.pathways_activated,
            "cue": self.cue,
            "last_completed": self.last_completed,
        }

    def status(self) -> Dict[str, Any]:
        return {
            "programs": list(PROGRAMS.values()),
            "live": self.live_payload(),
            "history": self.history[-20:],
        }
