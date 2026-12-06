"""Closed-Loop Adaptive AI Neuro-Coach & Researcher Protocol Engine (Python).

Reads rolling 10-15s telemetry windows and safely computes clamped real-time
adjustments for Binaural Beats, Breath Pacing, Neuro Lab Focus Threshold,
Matrix Neurofeedback Mode, and Arcade Dynamic Difficulty.

Providers:
- ``auto``: Local Ollama (127.0.0.1:11434) if reachable -> Built-In Adaptive Heuristic fallback
- ``builtin``: 100% offline deterministic neuro-controller (<1 ms)
- ``ollama``: Local Ollama HTTP API
- ``openai_compat``: Any OpenAI-compatible /v1/chat/completions endpoint
"""

from __future__ import annotations

import csv
import io
import json
import time
import urllib.request
from collections import deque
from dataclasses import dataclass, field
from typing import Any, Deque, Dict, List, Optional

GOALS: Dict[str, Dict[str, str]] = {
    "deep_alpha_stillness": {
        "name": "Deep Alpha Stillness",
        "description": "Maximize Alpha (8-13 Hz) & HRV coherence; guide binaural beat toward 7.83-10 Hz and Coherent 5.5s breathing.",
    },
    "theta_creativity": {
        "name": "Theta Creativity Crossover",
        "description": "Cultivate 5.5-7.5 Hz Theta/Alpha border while preventing Delta drowsiness.",
    },
    "sustained_smr_focus": {
        "name": "Sustained SMR Focus",
        "description": "Auto-shape Neuro Lab Focus threshold and steady Beta/SMR attention without high-Beta strain.",
    },
    "hrv_recovery": {
        "name": "Parasympathetic HRV Recovery",
        "description": "Prioritize HRV RMSSD & Heart Coherence with 4-7-8 / Coherent breathing and soothing audio.",
    },
    "custom_research": {
        "name": "Custom Researcher Protocol",
        "description": "Follow a custom neuroscientist or self-experimentation goal prompt within strict safety bounds.",
    },
}

VALID_BREATH = {"coherent", "box", "478", "off"}
VALID_MATRIX_PROTO = {"stillness", "ml_shift", "focus_lock"}
VALID_MATRIX_GLYPHS = {"katakana", "spanish", "binary", "math"}


@dataclass
class AiCoachConfig:
    enabled: bool = False
    goal: str = "deep_alpha_stillness"
    custom_goal: str = ""
    provider: str = "auto"  # auto | builtin | ollama | openai_compat
    model: str = "llama3.2:1b"
    base_url: str = "http://127.0.0.1:11434"
    api_key: str = ""
    interval_sec: float = 12.0
    allow_binaural: bool = True
    allow_breath: bool = True
    allow_lab_threshold: bool = True
    allow_matrix: bool = True
    allow_game: bool = True

    def public_dict(self) -> Dict[str, Any]:
        return {
            "enabled": self.enabled,
            "goal": self.goal,
            "custom_goal": self.custom_goal,
            "provider": self.provider,
            "model": self.model,
            "base_url": self.base_url,
            "has_api_key": bool(self.api_key),
            "interval_sec": self.interval_sec,
            "allow_binaural": self.allow_binaural,
            "allow_breath": self.allow_breath,
            "allow_lab_threshold": self.allow_lab_threshold,
            "allow_matrix": self.allow_matrix,
            "allow_game": self.allow_game,
        }


def clamp_action(
    raw: Dict[str, Any],
    current_state: Dict[str, Any],
    cfg: AiCoachConfig,
) -> Dict[str, Any]:
    """Deterministically clamp every AI/MCP-proposed actuator parameter."""
    out: Dict[str, Any] = {}

    if cfg.allow_binaural and raw.get("binaural_beat_hz") is not None:
        try:
            cur = float(current_state.get("binaural_beat_hz", 10.0))
            prop = float(raw["binaural_beat_hz"])
            stepped = max(cur - 2.5, min(cur + 2.5, prop))
            out["binaural_beat_hz"] = round(max(1.5, min(40.0, stepped)), 2)
        except (TypeError, ValueError):
            pass

    if cfg.allow_binaural and raw.get("binaural_carrier_hz") is not None:
        try:
            cur = float(current_state.get("binaural_carrier_hz", 216.0))
            prop = float(raw["binaural_carrier_hz"])
            stepped = max(cur - 20.0, min(cur + 20.0, prop))
            out["binaural_carrier_hz"] = round(max(130.0, min(432.0, stepped)), 1)
        except (TypeError, ValueError):
            pass

    if cfg.allow_breath and isinstance(raw.get("breath_pattern"), str):
        bp = raw["breath_pattern"].strip().lower()
        if bp in VALID_BREATH:
            out["breath_pattern"] = bp

    if cfg.allow_lab_threshold and raw.get("lab_focus_threshold") is not None:
        try:
            cur = float(current_state.get("lab_focus_threshold", 50.0))
            prop = float(raw["lab_focus_threshold"])
            stepped = max(cur - 5.0, min(cur + 5.0, prop))
            out["lab_focus_threshold"] = round(max(20.0, min(80.0, stepped)), 1)
        except (TypeError, ValueError):
            pass

    if cfg.allow_matrix and isinstance(raw.get("matrix_protocol"), str):
        mp = raw["matrix_protocol"].strip().lower()
        if mp in VALID_MATRIX_PROTO:
            out["matrix_protocol"] = mp

    if cfg.allow_matrix and isinstance(raw.get("matrix_glyphs"), str):
        mg = raw["matrix_glyphs"].strip().lower()
        if mg in VALID_MATRIX_GLYPHS:
            out["matrix_glyphs"] = mg

    if cfg.allow_game and raw.get("game_speed_scale") is not None:
        try:
            prop = float(raw["game_speed_scale"])
            out["game_speed_scale"] = round(max(0.75, min(1.30, prop)), 2)
        except (TypeError, ValueError):
            pass

    cue = raw.get("cue")
    if isinstance(cue, str) and cue.strip():
        out["cue"] = cue.strip()[:160]

    reasoning = raw.get("reasoning")
    if isinstance(reasoning, str) and reasoning.strip():
        out["reasoning"] = reasoning.strip()[:280]

    return out


class AiCoachEngine:
    """Rolling-window closed-loop adaptive neurofeedback controller."""

    def __init__(self) -> None:
        self.config = AiCoachConfig()
        self._window: Deque[Dict[str, Any]] = deque(maxlen=300)  # ~15s at 20 FPS
        self._audit_log: Deque[Dict[str, Any]] = deque(maxlen=200)
        self.current_actuators: Dict[str, Any] = {
            "binaural_beat_hz": 10.0,
            "binaural_carrier_hz": 216.0,
            "breath_pattern": "coherent",
            "lab_focus_threshold": 50.0,
            "matrix_protocol": "stillness",
            "matrix_glyphs": "katakana",
            "game_speed_scale": 1.0,
        }
        self.last_step_ts: float = 0.0
        self.latest_decision: Optional[Dict[str, Any]] = None
        self.decision_seq: int = 0

    def configure(self, updates: Dict[str, Any]) -> Dict[str, Any]:
        for key in (
            "enabled",
            "goal",
            "custom_goal",
            "provider",
            "model",
            "base_url",
            "api_key",
            "allow_binaural",
            "allow_breath",
            "allow_lab_threshold",
            "allow_matrix",
            "allow_game",
        ):
            if key in updates and updates[key] is not None:
                setattr(self.config, key, updates[key])
        if "interval_sec" in updates and updates["interval_sec"] is not None:
            self.config.interval_sec = max(6.0, min(60.0, float(updates["interval_sec"])))
        if self.config.goal not in GOALS:
            self.config.goal = "deep_alpha_stillness"
        return self.status()

    def push_telemetry(self, frame: Dict[str, Any]) -> None:
        metrics = frame.get("metrics") or {}
        rel = (frame.get("bands") or {}).get("relative") or {}
        lab = frame.get("lab") or {}
        ml = frame.get("ml_prediction") or {}
        if "focus_threshold" in lab and lab["focus_threshold"] is not None:
            self.current_actuators["lab_focus_threshold"] = float(lab["focus_threshold"])

        self._window.append(
            {
                "ts": time.time(),
                "focus": float(metrics.get("focus") or 0.0),
                "calm": float(metrics.get("calm") or 0.0),
                "delta": float(rel.get("delta") or 0.0),
                "theta": float(rel.get("theta") or 0.0),
                "alpha": float(rel.get("alpha") or 0.0),
                "beta": float(rel.get("beta") or 0.0),
                "gamma": float(rel.get("gamma") or 0.0),
                "hrv_rmssd": metrics.get("hrv_rmssd_ms"),
                "hrv_coh": metrics.get("hrv_coherence"),
                "artifact_pct": float(metrics.get("artifact_pct") or 0.0),
                "in_zone": bool(lab.get("in_zone")),
                "streak_sec": float(lab.get("current_streak_sec") or 0.0),
                "ml_label": ml.get("label") or "",
            }
        )

    def summarize_window(self) -> Dict[str, Any]:
        if not self._window:
            return {
                "samples": 0,
                "focus": 0.0,
                "calm": 0.0,
                "delta": 0.0,
                "theta": 0.0,
                "alpha": 0.0,
                "beta": 0.0,
                "gamma": 0.0,
                "hrv_rmssd_ms": None,
                "hrv_coherence": None,
                "artifact_pct": 0.0,
                "in_zone_pct": 0.0,
                "streak_sec": 0.0,
                "ml_label": "",
            }
        rows = list(self._window)
        n = len(rows)
        avg = lambda k: round(sum(r[k] for r in rows) / n, 1)
        hrvs = [float(r["hrv_rmssd"]) for r in rows if r["hrv_rmssd"] is not None]
        cohs = [float(r["hrv_coh"]) for r in rows if r["hrv_coh"] is not None]
        return {
            "samples": n,
            "focus": avg("focus"),
            "calm": avg("calm"),
            "delta": avg("delta"),
            "theta": avg("theta"),
            "alpha": avg("alpha"),
            "beta": avg("beta"),
            "gamma": avg("gamma"),
            "hrv_rmssd_ms": round(sum(hrvs) / len(hrvs), 1) if hrvs else None,
            "hrv_coherence": round(sum(cohs) / len(cohs), 1) if cohs else None,
            "artifact_pct": avg("artifact_pct"),
            "in_zone_pct": round(100.0 * sum(1 for r in rows if r["in_zone"]) / n, 1),
            "streak_sec": round(rows[-1]["streak_sec"], 1),
            "ml_label": rows[-1]["ml_label"],
        }

    def _heuristic_decide(self, summary: Dict[str, Any]) -> Dict[str, Any]:
        goal = self.config.goal
        cur_beat = float(self.current_actuators.get("binaural_beat_hz", 10.0))
        cur_thr = float(self.current_actuators.get("lab_focus_threshold", 50.0))
        alpha = summary["alpha"]
        theta = summary["theta"]
        beta = summary["beta"]
        delta = summary["delta"]
        calm = summary["calm"]
        focus = summary["focus"]
        in_zone_pct = summary["in_zone_pct"]

        if goal == "theta_creativity":
            if delta > 35.0:
                target_beat = min(8.5, cur_beat + 1.2)
                return {
                    "binaural_beat_hz": target_beat,
                    "breath_pattern": "box",
                    "matrix_protocol": "stillness",
                    "cue": "Delta rising — gently brighten attention to stay on the Theta border.",
                    "reasoning": f"Delta={delta}% exceeded drowsiness guard (35%); nudged beat up to {target_beat:.2f} Hz.",
                }
            target_beat = max(5.8, cur_beat - 0.8) if theta < 25.0 else 6.2
            return {
                "binaural_beat_hz": target_beat,
                "breath_pattern": "coherent",
                "matrix_protocol": "stillness",
                "cue": "Let images drift freely — resting near the 6 Hz Theta crossover.",
                "reasoning": f"Theta={theta}%, Alpha={alpha}%; guiding binaural beat toward {target_beat:.2f} Hz.",
            }

        if goal == "sustained_smr_focus":
            if in_zone_pct > 75.0:
                new_thr = cur_thr + 2.0
                return {
                    "binaural_beat_hz": 14.5,
                    "lab_focus_threshold": new_thr,
                    "matrix_protocol": "focus_lock",
                    "game_speed_scale": 1.12,
                    "cue": "Strong focus streak — raising your challenge threshold slightly.",
                    "reasoning": f"In-zone {in_zone_pct}% > 75%; auto-shaping threshold {cur_thr:.0f} -> {new_thr:.0f}.",
                }
            if in_zone_pct < 25.0:
                new_thr = cur_thr - 3.0
                return {
                    "binaural_beat_hz": 13.5,
                    "lab_focus_threshold": new_thr,
                    "matrix_protocol": "focus_lock",
                    "game_speed_scale": 0.90,
                    "cue": "Reset shoulders and breathe — easing threshold so you can lock back in.",
                    "reasoning": f"In-zone {in_zone_pct}% < 25% (Focus={focus}); easing threshold {cur_thr:.0f} -> {new_thr:.0f}.",
                }
            return {
                "binaural_beat_hz": 14.0,
                "lab_focus_threshold": cur_thr,
                "matrix_protocol": "focus_lock",
                "game_speed_scale": 1.0,
                "cue": "Clean SMR focus zone — hold steady without jaw tension.",
                "reasoning": f"Focus={focus}, Beta={beta}%, in-zone={in_zone_pct}%; holding optimal training band.",
            }

        if goal == "hrv_recovery":
            coh = summary.get("hrv_coherence") or 50.0
            breath = "478" if coh < 45.0 else "coherent"
            return {
                "binaural_beat_hz": 7.83,
                "binaural_carrier_hz": 174.0,
                "breath_pattern": breath,
                "matrix_protocol": "stillness",
                "cue": "Lengthen your exhale — let heart rhythm and breath synchronize.",
                "reasoning": f"HRV coherence={coh}%; pairing Schumann 7.83 Hz with '{breath}' breath pacer.",
            }

        # Default: deep_alpha_stillness (and fallback for custom_research)
        if beta > 28.0 or calm < 35.0:
            target_beat = max(7.83, cur_beat - 1.0)
            return {
                "binaural_beat_hz": target_beat,
                "breath_pattern": "478",
                "matrix_protocol": "stillness",
                "game_speed_scale": 0.88,
                "cue": "Busy Beta detected — exhale slowly and let the falling code slow down.",
                "reasoning": f"Beta={beta}%, Calm={calm}; guiding beat toward {target_beat:.2f} Hz with 4-7-8 breath.",
            }
        target_beat = 7.83 if alpha >= 32.0 else 9.5
        return {
            "binaural_beat_hz": target_beat,
            "breath_pattern": "coherent",
            "matrix_protocol": "stillness",
            "game_speed_scale": 1.0,
            "cue": "Luminous Alpha stillness — rest effortlessly in the rhythm.",
            "reasoning": f"Alpha={alpha}%, Calm={calm}; stabilizing at {target_beat:.2f} Hz Schumann/Alpha resonance.",
        }

    def _call_llm(self, summary: Dict[str, Any]) -> Optional[tuple[Dict[str, Any], str]]:
        prov = self.config.provider
        if prov == "builtin":
            return None

        goal_desc = self.config.custom_goal.strip() or GOALS.get(self.config.goal, {}).get("description", "")
        sys_prompt = (
            "You are a closed-loop EEG neurofeedback controller. Respond ONLY with a compact JSON object "
            "containing any of: binaural_beat_hz (1.5-40), binaural_carrier_hz (130-432), "
            "breath_pattern (coherent|box|478|off), lab_focus_threshold (20-80), "
            "matrix_protocol (stillness|ml_shift|focus_lock), matrix_glyphs (katakana|spanish|binary|math), "
            "game_speed_scale (0.75-1.3), cue (short 12-word user cue), reasoning (1 sentence)."
        )
        user_prompt = json.dumps(
            {
                "goal": self.config.goal,
                "goal_description": goal_desc,
                "current_actuators": self.current_actuators,
                "telemetry_window": summary,
            }
        )

        # Try Ollama for 'ollama' or 'auto'
        if prov in ("ollama", "auto"):
            try:
                base = (self.config.base_url or "http://127.0.0.1:11434").rstrip("/")
                payload = json.dumps(
                    {
                        "model": self.config.model or "llama3.2:1b",
                        "prompt": f"{sys_prompt}\nDATA: {user_prompt}\nJSON:",
                        "format": "json",
                        "stream": False,
                    }
                ).encode("utf-8")
                req = urllib.request.Request(
                    f"{base}/api/generate",
                    data=payload,
                    headers={"Content-Type": "application/json"},
                )
                with urllib.request.urlopen(req, timeout=3.5) as resp:
                    body = json.loads(resp.read().decode("utf-8"))
                parsed = json.loads(body.get("response", "{}"))
                if isinstance(parsed, dict) and parsed:
                    return parsed, "ollama"
            except Exception:
                if prov == "ollama":
                    return None

        if prov == "openai_compat":
            try:
                base = (self.config.base_url or "http://127.0.0.1:1234/v1").rstrip("/")
                headers = {"Content-Type": "application/json"}
                if self.config.api_key:
                    headers["Authorization"] = f"Bearer {self.config.api_key}"
                payload = json.dumps(
                    {
                        "model": self.config.model or "gpt-4o-mini",
                        "response_format": {"type": "json_object"},
                        "messages": [
                            {"role": "system", "content": sys_prompt},
                            {"role": "user", "content": user_prompt},
                        ],
                    }
                ).encode("utf-8")
                req = urllib.request.Request(f"{base}/chat/completions", data=payload, headers=headers)
                with urllib.request.urlopen(req, timeout=6.0) as resp:
                    body = json.loads(resp.read().decode("utf-8"))
                content = body["choices"][0]["message"]["content"]
                parsed = json.loads(content)
                if isinstance(parsed, dict) and parsed:
                    return parsed, "openai_compat"
            except Exception:
                return None

        return None

    def apply_direct_adjustment(
        self,
        raw_action: Dict[str, Any],
        source: str = "antigravity_mcp",
    ) -> Dict[str, Any]:
        """Apply a clamped external adjustment (from Antigravity MCP or CLI)."""
        summary = self.summarize_window()
        clamped = clamp_action(raw_action, self.current_actuators, self.config)
        return self._record_decision(summary, clamped, source)

    def step(self) -> Dict[str, Any]:
        """Run one closed-loop evaluation cycle and return the clamped decision."""
        summary = self.summarize_window()
        llm_res = self._call_llm(summary)
        if llm_res is not None:
            raw, source = llm_res
        else:
            raw, source = self._heuristic_decide(summary), "builtin"

        clamped = clamp_action(raw, self.current_actuators, self.config)
        return self._record_decision(summary, clamped, source)

    def _record_decision(
        self,
        summary: Dict[str, Any],
        clamped: Dict[str, Any],
        source: str,
    ) -> Dict[str, Any]:
        for k in (
            "binaural_beat_hz",
            "binaural_carrier_hz",
            "breath_pattern",
            "lab_focus_threshold",
            "matrix_protocol",
            "matrix_glyphs",
            "game_speed_scale",
        ):
            if k in clamped:
                self.current_actuators[k] = clamped[k]

        self.last_step_ts = time.time()
        self.decision_seq += 1
        decision = {
            "seq": self.decision_seq,
            "ts": round(self.last_step_ts, 3),
            "goal": self.config.goal,
            "source": source,
            "telemetry": summary,
            "action": clamped,
        }
        self.latest_decision = decision
        self._audit_log.appendleft(decision)
        return decision

    def maybe_auto_step(self) -> Optional[Dict[str, Any]]:
        if not self.config.enabled:
            return None
        if (time.time() - self.last_step_ts) >= self.config.interval_sec:
            return self.step()
        return None

    def export_audit_csv(self) -> str:
        buf = io.StringIO()
        writer = csv.writer(buf)
        writer.writerow(
            [
                "seq",
                "timestamp",
                "goal",
                "source",
                "focus",
                "calm",
                "alpha",
                "theta",
                "beta",
                "hrv_rmssd_ms",
                "binaural_beat_hz",
                "breath_pattern",
                "lab_focus_threshold",
                "cue",
                "reasoning",
            ]
        )
        for row in reversed(self._audit_log):
            t = row.get("telemetry") or {}
            a = row.get("action") or {}
            writer.writerow(
                [
                    row.get("seq"),
                    row.get("ts"),
                    row.get("goal"),
                    row.get("source"),
                    t.get("focus"),
                    t.get("calm"),
                    t.get("alpha"),
                    t.get("theta"),
                    t.get("beta"),
                    t.get("hrv_rmssd_ms"),
                    a.get("binaural_beat_hz", ""),
                    a.get("breath_pattern", ""),
                    a.get("lab_focus_threshold", ""),
                    a.get("cue", ""),
                    a.get("reasoning", ""),
                ]
            )
        return buf.getvalue()

    def status(self) -> Dict[str, Any]:
        return {
            "config": self.config.public_dict(),
            "goals": GOALS,
            "actuators": dict(self.current_actuators),
            "telemetry_summary": self.summarize_window(),
            "latest_decision": self.latest_decision,
            "decision_seq": self.decision_seq,
            "audit_log": list(self._audit_log)[:25],
        }
