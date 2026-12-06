"""Zero-dependency standard EDF (European Data Format) exporter for 4-ch Muse EEG CSVs.

Produces valid 16-bit integer EDF files directly readable by MNE-Python, EEGLAB,
EDFbrowser, and standard clinical/research EEG toolkits.
"""

from __future__ import annotations

import csv
import struct
from datetime import datetime
from pathlib import Path
from typing import List, Tuple

CHANNELS = ("TP9", "AF7", "AF8", "TP10")
SAMPLE_RATE = 256
PHYS_MIN = -1000.0
PHYS_MAX = 1000.0
DIG_MIN = -32768
DIG_MAX = 32767


def _pad(text: str, width: int) -> bytes:
    raw = text.encode("ascii", errors="replace")[:width]
    return raw.ljust(width, b" ")


def _scale_uv_to_i16(uv: float) -> int:
    clamped = max(PHYS_MIN, min(PHYS_MAX, uv))
    norm = (clamped - PHYS_MIN) / (PHYS_MAX - PHYS_MIN)
    val = int(round(DIG_MIN + norm * (DIG_MAX - DIG_MIN)))
    return max(DIG_MIN, min(DIG_MAX, val))


def build_edf_bytes(rows: List[Tuple[float, float, float, float]], recording_label: str = "BrainMuseumStudio") -> bytes:
    """Build a valid 1-second-record EDF binary from aligned `(TP9, AF7, AF8, TP10)` uV rows."""
    ns = len(CHANNELS)
    n_records = max(1, (len(rows) + SAMPLE_RATE - 1) // SAMPLE_RATE)
    padded_len = n_records * SAMPLE_RATE

    # Pad final partial second with zeros so every EDF data record is exactly 256 samples
    ch_data: List[List[int]] = [[] for _ in range(ns)]
    for i in range(padded_len):
        vals = rows[i] if i < len(rows) else (0.0, 0.0, 0.0, 0.0)
        for c in range(ns):
            ch_data[c].append(_scale_uv_to_i16(vals[c]))

    now = datetime.now()
    header_bytes = 256 + ns * 256

    hdr = bytearray()
    hdr += _pad("0", 8)  # version
    hdr += _pad("X X X BrainMuseumUser", 80)  # patient ID
    hdr += _pad(f"Startdate {now.strftime('%d-%b-%Y').upper()} {recording_label}", 80)
    hdr += _pad(now.strftime("%d.%m.%y"), 8)
    hdr += _pad(now.strftime("%H.%M.%S"), 8)
    hdr += _pad(str(header_bytes), 8)
    hdr += _pad("", 44)  # reserved
    hdr += _pad(str(n_records), 8)
    hdr += _pad("1", 8)  # duration of each data record in seconds
    hdr += _pad(str(ns), 4)

    # Per-signal header fields (each field repeats for all ns signals)
    for ch in CHANNELS:
        hdr += _pad(f"EEG {ch}", 16)
    for _ in CHANNELS:
        hdr += _pad("Muse dry electrode", 80)
    for _ in CHANNELS:
        hdr += _pad("uV", 8)
    for _ in CHANNELS:
        hdr += _pad(f"{PHYS_MIN:.1f}", 8)
    for _ in CHANNELS:
        hdr += _pad(f"{PHYS_MAX:.1f}", 8)
    for _ in CHANNELS:
        hdr += _pad(str(DIG_MIN), 8)
    for _ in CHANNELS:
        hdr += _pad(str(DIG_MAX), 8)
    for _ in CHANNELS:
        hdr += _pad("BP:1-45Hz", 80)
    for _ in CHANNELS:
        hdr += _pad(str(SAMPLE_RATE), 8)
    for _ in CHANNELS:
        hdr += _pad("", 32)

    assert len(hdr) == header_bytes

    body = bytearray()
    for rec in range(n_records):
        start = rec * SAMPLE_RATE
        end = start + SAMPLE_RATE
        for c in range(ns):
            body += struct.pack(f"<{SAMPLE_RATE}h", *ch_data[c][start:end])

    return bytes(hdr) + bytes(body)


def csv_file_to_edf_bytes(csv_path: Path) -> bytes:
    """Read a Brain Museum Studio EEG CSV recording and convert to EDF bytes."""
    rows: List[Tuple[float, float, float, float]] = []
    with csv_path.open("r", encoding="utf-8") as fh:
        reader = csv.reader(fh)
        next(reader, None)  # skip header
        for parts in reader:
            if len(parts) >= 5:
                try:
                    rows.append((float(parts[1]), float(parts[2]), float(parts[3]), float(parts[4])))
                except ValueError:
                    continue
    return build_edf_bytes(rows, recording_label=csv_path.stem)
