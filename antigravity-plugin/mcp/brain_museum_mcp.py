#!/usr/bin/env python3
"""Zero-dependency stdio JSON-RPC 2.0 MCP Server for Brain Museum Studio.

Connects Antigravity (or any MCP client) to a running Brain Museum Studio
instance (Rust or Python backend) over localhost HTTP (`BRAIN_MUSEUM_URL`,
default `http://127.0.0.1:8765`).

All parameter adjustments route through `/api/ai/adjust`, which enforces
deterministic server-side safety clamps and writes to the timestamped audit log.
"""

from __future__ import annotations

import json
import os
import sys
import urllib.error
import urllib.request
from typing import Any, Dict, List

BASE_URL = os.environ.get("BRAIN_MUSEUM_URL", "http://127.0.0.1:8765").rstrip("/")

TOOLS: List[Dict[str, Any]] = [
    {
        "name": "brain_get_telemetry",
        "description": "Read live Brain Museum Studio EEG/PPG/HRV telemetry summary, device status, active goal protocol, and current actuators.",
        "inputSchema": {"type": "object", "properties": {}},
    },
    {
        "name": "brain_set_protocol",
        "description": "Configure the Closed-Loop AI Neuro-Coach goal protocol (deep_alpha_stillness, theta_creativity, sustained_smr_focus, hrv_recovery, or custom_research), custom researcher prompt, and auto-cycle state.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "enabled": {"type": "boolean"},
                "goal": {"type": "string"},
                "custom_goal": {"type": "string"},
                "interval_sec": {"type": "number"},
            },
        },
    },
    {
        "name": "brain_adjust_training",
        "description": "Safely apply clamped real-time neurofeedback adjustments to Binaural Beats, Breath Pacer, Neuro Lab Focus Threshold, Matrix Mode, or Arcade Speed, logged to the scientific audit trail.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "binaural_beat_hz": {"type": "number", "description": "1.5 to 40.0 Hz (clamped max +-2.5 Hz per step)"},
                "binaural_carrier_hz": {"type": "number", "description": "130 to 432 Hz (clamped max +-20 Hz per step)"},
                "breath_pattern": {"type": "string", "enum": ["coherent", "box", "478", "off"]},
                "lab_focus_threshold": {"type": "number", "description": "20 to 80 (clamped max +-5 per step)"},
                "matrix_protocol": {"type": "string", "enum": ["stillness", "ml_shift", "focus_lock"]},
                "matrix_glyphs": {"type": "string", "enum": ["katakana", "spanish", "binary", "math"]},
                "game_speed_scale": {"type": "number", "description": "0.75 to 1.30"},
                "cue": {"type": "string", "description": "Short supportive mindfulness/focus cue shown on screen"},
                "reasoning": {"type": "string", "description": "Scientific/coaching rationale recorded in the audit log"},
            },
        },
    },
    {
        "name": "brain_add_marker",
        "description": "Drop a timestamped experiment or meditation marker into the live EEG stream and active session recording.",
        "inputSchema": {
            "type": "object",
            "properties": {"label": {"type": "string"}},
            "required": ["label"],
        },
    },
    {
        "name": "brain_get_audit_log",
        "description": "Return the recent closed-loop AI/Antigravity intervention audit log and rolling telemetry summary.",
        "inputSchema": {"type": "object", "properties": {}},
    },
    {
        "name": "brain_start_training_program",
        "description": "Launch one of the 5 structured AI-guided neuro-training programs (calm_stress_relief, mood_uplift_faa, executive_function, deep_rest_sleep, creative_flow) with personal baseline and 65-75% auto-shaping.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "program_id": {
                    "type": "string",
                    "enum": ["calm_stress_relief", "mood_uplift_faa", "executive_function", "deep_rest_sleep", "creative_flow"],
                },
                "duration_min": {"type": "number", "description": "Session length in minutes (1, 5, 10, or 15)"},
            },
            "required": ["program_id"],
        },
    },
    {
        "name": "brain_get_training_history",
        "description": "Read the user's multi-week neuro-training history, subjective pre/post check-ins, and objective EEG/HRV biomarker deltas.",
        "inputSchema": {"type": "object", "properties": {}},
    },
]


def _http_json(path: str, method: str = "GET", body: Dict[str, Any] | None = None) -> Dict[str, Any]:
    data = json.dumps(body).encode("utf-8") if body is not None else None
    headers = {"Content-Type": "application/json"} if data is not None else {}
    req = urllib.request.Request(f"{BASE_URL}{path}", data=data, headers=headers, method=method)
    try:
        with urllib.request.urlopen(req, timeout=4.0) as resp:
            return json.loads(resp.read().decode("utf-8"))
    except urllib.error.URLError as exc:
        return {"error": f"Cannot reach Brain Museum Studio at {BASE_URL}: {exc}"}
    except Exception as exc:
        return {"error": str(exc)}


def handle_tool_call(name: str, args: Dict[str, Any]) -> Dict[str, Any]:
    if name == "brain_get_telemetry":
        return _http_json("/api/status")
    if name == "brain_set_protocol":
        return _http_json("/api/ai/config", "POST", args)
    if name == "brain_adjust_training":
        payload = dict(args)
        payload["source"] = "antigravity_mcp"
        return _http_json("/api/ai/adjust", "POST", payload)
    if name == "brain_add_marker":
        return _http_json("/api/marker", "POST", {"label": str(args.get("label", "Marker"))})
    if name == "brain_get_audit_log":
        return _http_json("/api/ai/status")
    if name == "brain_start_training_program":
        return _http_json("/api/trainer/start", "POST", args)
    if name == "brain_get_training_history":
        return _http_json("/api/trainer/history")
    return {"error": f"Unknown tool: {name}"}


def handle_request(msg: Dict[str, Any]) -> Dict[str, Any] | None:
    method = msg.get("method")
    req_id = msg.get("id")
    params = msg.get("params") or {}

    if method == "initialize":
        return {
            "jsonrpc": "2.0",
            "id": req_id,
            "result": {
                "protocolVersion": "2024-11-05",
                "capabilities": {"tools": {}},
                "serverInfo": {"name": "brain-museum-studio", "version": "0.1.3-beta"},
            },
        }
    if method == "notifications/initialized":
        return None
    if method == "tools/list":
        return {"jsonrpc": "2.0", "id": req_id, "result": {"tools": TOOLS}}
    if method == "tools/call":
        tool_name = params.get("name", "")
        tool_args = params.get("arguments") or {}
        res = handle_tool_call(tool_name, tool_args)
        return {
            "jsonrpc": "2.0",
            "id": req_id,
            "result": {"content": [{"type": "text", "text": json.dumps(res, indent=2)}]},
        }
    if req_id is not None:
        return {
            "jsonrpc": "2.0",
            "id": req_id,
            "error": {"code": -32601, "message": f"Method not found: {method}"},
        }
    return None


def main() -> None:
    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        try:
            msg = json.loads(line)
        except json.JSONDecodeError:
            continue
        reply = handle_request(msg)
        if reply is not None:
            sys.stdout.write(json.dumps(reply) + "\n")
            sys.stdout.flush()


if __name__ == "__main__":
    main()
