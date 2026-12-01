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
