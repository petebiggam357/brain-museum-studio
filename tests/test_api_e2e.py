"""End-to-end API & DSP integration tests for Brain Museum Studio."""

from __future__ import annotations

import asyncio
import math

import numpy as np

from muse2_studio.dsp import SignalProcessor
from muse2_studio.protocol import EEG_SAMPLE_RATE
from muse2_studio.server import (
    FilterConfigRequest,
    MatrixNarrateRequest,
    api_filters,
    api_matrix_narrate,
    api_status,
    api_system_info,
)


def test_artifact_rejection_suppresses_blink_spike_in_fft() -> None:
    dsp = SignalProcessor()
    t = np.arange(512) / EEG_SAMPLE_RATE
    alpha_wave = 25.0 * np.sin(2 * math.pi * 10.0 * t)
    # Inject a huge 500 uV blink artifact into samples 100..115
    spiked = alpha_wave.copy()
    spiked[100:115] += 500.0

    for ch in ("TP9", "AF7", "AF8", "TP10"):
        dsp.push_eeg(ch, spiked.tolist())

    frame = dsp.drain_frame()
    assert frame["filters"]["artifact_rejection"] is True
    assert frame["metrics"]["artifact_pct"] > 0.0
    # Alpha should still remain clearly dominant despite the 500 uV spike!
    assert frame["bands"]["relative"]["alpha"] > 35.0


def test_server_endpoints_e2e() -> None:
    async def _run() -> None:
        st = await api_status()
        assert {"device", "recording", "filters", "osc", "bci", "ml", "lab", "profiles"}.issubset(st.keys())

        flt = await api_filters(FilterConfigRequest(artifact_rejection=False))
        assert flt["artifact_rejection"] is False
        await api_filters(FilterConfigRequest(artifact_rejection=True))

        sys_info = await api_system_info()
        assert "version" in sys_info and "platform" in sys_info

        for lang in ("en", "es", "ja"):
            cue = await api_matrix_narrate(MatrixNarrateRequest(focus=60, calm=70, language=lang, use_ollama=False))
            assert cue["language"] == lang and len(cue["cue"]) > 5

    asyncio.run(_run())


def test_ai_coach_safety_clamps_and_endpoints() -> None:
    from muse2_studio.ai_coach import AiCoachConfig, clamp_action
    from muse2_studio.server import api_ai_adjust, api_ai_config, api_ai_log_csv, api_ai_status, api_ai_step

    clamped = clamp_action(
        {
            "binaural_beat_hz": 250.0,
            "binaural_carrier_hz": 900.0,
            "breath_pattern": "not_a_pattern",
            "lab_focus_threshold": 99.0,
            "game_speed_scale": 9.0,
        },
        {"binaural_beat_hz": 10.0, "binaural_carrier_hz": 216.0, "lab_focus_threshold": 50.0},
        AiCoachConfig(),
    )
    assert clamped["binaural_beat_hz"] == 12.5
    assert clamped["binaural_carrier_hz"] == 236.0
    assert "breath_pattern" not in clamped
    assert clamped["lab_focus_threshold"] == 55.0
    assert clamped["game_speed_scale"] == 1.30

    async def _run() -> None:
        cfg = await api_ai_config({"goal": "deep_alpha_stillness", "provider": "builtin", "enabled": False})
        assert cfg["config"]["goal"] == "deep_alpha_stillness"
        dec = await api_ai_step()
        assert dec["source"] == "builtin"
        adj = await api_ai_adjust({"binaural_beat_hz": 7.83, "cue": "Test cue", "source": "antigravity_mcp"})
        assert adj["source"] == "antigravity_mcp"
        st = await api_ai_status()
        assert st["decision_seq"] >= 2
        csv_resp = await api_ai_log_csv()
        assert "binaural_beat_hz" in csv_resp.body.decode("utf-8")

    asyncio.run(_run())


def test_edf_export_and_osc_eeg_decode() -> None:
    from muse2_studio.bridge import decode_osc_eeg_packet, encode_osc_message
    from muse2_studio.edf import build_edf_bytes

    edf_bytes = build_edf_bytes([(10.0, -5.0, 2.5, 15.0)] * 300, recording_label="UnitTest")
    assert len(edf_bytes) == (256 + 4 * 256) + (2 * 4 * 256 * 2)
    assert edf_bytes[:8] == b"0       "

    pkt = encode_osc_message("/muse/eeg", 12.5, -8.25, 4.0, 19.0)
    vals = decode_osc_eeg_packet(pkt)
    assert vals is not None
    assert abs(vals[0] - 12.5) < 1e-4 and abs(vals[1] + 8.25) < 1e-4


def test_antigravity_mcp_server_handshake_and_tools() -> None:
    import importlib.util
    from pathlib import Path

    mcp_path = Path(__file__).resolve().parent.parent / "antigravity-plugin" / "mcp" / "brain_museum_mcp.py"
    spec = importlib.util.spec_from_file_location("brain_museum_mcp", mcp_path)
    assert spec and spec.loader
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)

    init = mod.handle_request({"jsonrpc": "2.0", "id": 1, "method": "initialize"})
    assert init["result"]["serverInfo"]["name"] == "brain-museum-studio"

    listed = mod.handle_request({"jsonrpc": "2.0", "id": 2, "method": "tools/list"})
    names = {t["name"] for t in listed["result"]["tools"]}
    assert {
        "brain_get_telemetry",
        "brain_set_protocol",
        "brain_adjust_training",
        "brain_add_marker",
        "brain_get_audit_log",
        "brain_start_training_program",
        "brain_get_training_history",
    }.issubset(names)


def test_neuro_trainer_biomarkers_and_lifecycle() -> None:
    from muse2_studio.server import (
        api_trainer_history,
        api_trainer_pathway,
        api_trainer_post_checkin,
        api_trainer_start,
        api_trainer_status,
        api_trainer_stop,
    )

    dsp = SignalProcessor()
    t = np.arange(512) / EEG_SAMPLE_RATE
    for ch, amp in (("TP9", 18.0), ("AF7", 14.0), ("AF8", 30.0), ("TP10", 20.0)):
        dsp.push_eeg(ch, (amp * np.sin(2 * math.pi * 10.0 * t)).tolist())
    frame = dsp.drain_frame()
    assert "faa" in frame["metrics"] and "tbr" in frame["metrics"] and "high_beta" in frame["metrics"]

    async def _run() -> None:
        st = await api_trainer_start({"program_id": "mood_uplift_faa", "duration_min": 1.0})
        assert st["live"]["phase"] == "baseline"
        pw = await api_trainer_pathway()
        assert pw["pathways_activated"] >= 1
        stopped = await api_trainer_stop()
        assert stopped["live"]["phase"] == "complete"
        await api_trainer_post_checkin({"calm": 5, "mood": 5, "clarity": 4, "note": "Great focus"})
        hist = await api_trainer_history()
        assert len(hist["history"]) >= 1
        st2 = await api_trainer_status()
        assert len(st2["programs"]) == 5

    asyncio.run(_run())


def test_analytics_overview_and_report_html() -> None:
    from muse2_studio.server import api_analytics_overview, api_analytics_report

    async def _run() -> None:
        ov = await api_analytics_overview()
        assert {"total_sessions", "total_minutes", "total_pathways", "avg_reward_rate_pct", "by_program"}.issubset(ov.keys())
        rep = await api_analytics_report()
        html_txt = rep.body.decode("utf-8")
        assert "Neuro-Training Progress Report" in html_txt and "Print / Save PDF" in html_txt

    asyncio.run(_run())


def test_static_parallax_and_clean_ui_routes() -> None:
    from pathlib import Path
    from muse2_studio.server import STATIC_DIR, index

    async def _run() -> None:
        root_resp = await index()
        html_txt = Path(root_resp.path).read_text(encoding="utf-8")
        assert 'id="cover-stage"' in html_txt
        assert 'class="card-eyebrow"' not in html_txt
        assert 'id="game-eyebrow"' in html_txt

    asyncio.run(_run())

    for rel in (
        "assets/parallax/cover-scene.webp",
        "assets/parallax/cover-fox-mid.webp",
        "assets/parallax/cover-flora-near.webp",
        "parallax.js",
        "icon.png",
    ):
        asset_path = STATIC_DIR / rel
        assert asset_path.is_file(), f"Missing static asset {asset_path}"
        assert asset_path.stat().st_size > 500

    css_txt = (STATIC_DIR / "style.css").read_text(encoding="utf-8")
    assert "transition: all" not in css_txt
    assert "prefers-reduced-motion" in css_txt
