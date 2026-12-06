//! Zero-dependency standard EDF (European Data Format) exporter for 4-ch Muse EEG CSVs.
//!
//! Produces valid 16-bit integer `.edf` files directly openable in MNE-Python, EEGLAB,
//! and EDFbrowser.

use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use chrono::Local;

const CHANNELS: [&str; 4] = ["TP9", "AF7", "AF8", "TP10"];
const SAMPLE_RATE: usize = 256;
const PHYS_MIN: f64 = -1000.0;
const PHYS_MAX: f64 = 1000.0;
const DIG_MIN: i16 = -32768;
const DIG_MAX: i16 = 32767;

fn pad_ascii(s: &str, width: usize) -> Vec<u8> {
    let mut out: Vec<u8> = s
        .bytes()
        .map(|b| if b.is_ascii() { b } else { b'?' })
        .take(width)
        .collect();
    out.resize(width, b' ');
    out
}

fn uv_to_i16(uv: f64) -> i16 {
    let c = uv.clamp(PHYS_MIN, PHYS_MAX);
    let norm = (c - PHYS_MIN) / (PHYS_MAX - PHYS_MIN);
    let val = (DIG_MIN as f64 + norm * (DIG_MAX as f64 - DIG_MIN as f64)).round();
    val.clamp(DIG_MIN as f64, DIG_MAX as f64) as i16
}

pub fn build_edf_bytes(rows: &[[f64; 4]], recording_label: &str) -> Vec<u8> {
    let ns = CHANNELS.len();
    let n_records = ((rows.len() + SAMPLE_RATE - 1) / SAMPLE_RATE).max(1);
    let padded_len = n_records * SAMPLE_RATE;

    let mut ch_data: [Vec<i16>; 4] = [
        Vec::with_capacity(padded_len),
        Vec::with_capacity(padded_len),
        Vec::with_capacity(padded_len),
        Vec::with_capacity(padded_len),
    ];
    for i in 0..padded_len {
        let vals = if i < rows.len() { rows[i] } else { [0.0; 4] };
        for c in 0..ns {
            ch_data[c].push(uv_to_i16(vals[c]));
        }
    }

    let now = Local::now();
    let header_bytes = 256 + ns * 256;
    let mut out = Vec::with_capacity(header_bytes + padded_len * ns * 2);

    out.extend_from_slice(&pad_ascii("0", 8));
    out.extend_from_slice(&pad_ascii("X X X BrainMuseumUser", 80));
    out.extend_from_slice(&pad_ascii(
        &format!("Startdate {} {}", now.format("%d-%b-%Y").to_string().to_uppercase(), recording_label),
        80,
    ));
    out.extend_from_slice(&pad_ascii(&now.format("%d.%m.%y").to_string(), 8));
    out.extend_from_slice(&pad_ascii(&now.format("%H.%M.%S").to_string(), 8));
    out.extend_from_slice(&pad_ascii(&header_bytes.to_string(), 8));
    out.extend_from_slice(&pad_ascii("", 44));
    out.extend_from_slice(&pad_ascii(&n_records.to_string(), 8));
    out.extend_from_slice(&pad_ascii("1", 8));
    out.extend_from_slice(&pad_ascii(&ns.to_string(), 4));

    for ch in CHANNELS { out.extend_from_slice(&pad_ascii(&format!("EEG {ch}"), 16)); }
    for _ in CHANNELS { out.extend_from_slice(&pad_ascii("Muse dry electrode", 80)); }
    for _ in CHANNELS { out.extend_from_slice(&pad_ascii("uV", 8)); }
    for _ in CHANNELS { out.extend_from_slice(&pad_ascii(&format!("{PHYS_MIN:.1}"), 8)); }
    for _ in CHANNELS { out.extend_from_slice(&pad_ascii(&format!("{PHYS_MAX:.1}"), 8)); }
    for _ in CHANNELS { out.extend_from_slice(&pad_ascii(&DIG_MIN.to_string(), 8)); }
    for _ in CHANNELS { out.extend_from_slice(&pad_ascii(&DIG_MAX.to_string(), 8)); }
    for _ in CHANNELS { out.extend_from_slice(&pad_ascii("BP:1-45Hz", 80)); }
    for _ in CHANNELS { out.extend_from_slice(&pad_ascii(&SAMPLE_RATE.to_string(), 8)); }
    for _ in CHANNELS { out.extend_from_slice(&pad_ascii("", 32)); }

    debug_assert_eq!(out.len(), header_bytes);

    for rec in 0..n_records {
        let start = rec * SAMPLE_RATE;
        let end = start + SAMPLE_RATE;
        for c in 0..ns {
            for &sample in &ch_data[c][start..end] {
                out.extend_from_slice(&sample.to_le_bytes());
            }
        }
    }
    out
}

pub fn csv_file_to_edf_bytes(csv_path: &Path) -> Result<Vec<u8>, String> {
    let file = File::open(csv_path).map_err(|e| format!("Cannot open CSV: {e}"))?;
    let mut rows: Vec<[f64; 4]> = Vec::new();
    for line in BufReader::new(file).lines().skip(1).flatten() {
        let parts: Vec<&str> = line.split(',').collect();
        if parts.len() >= 5 {
            if let (Ok(a), Ok(b), Ok(c), Ok(d)) = (
                parts[1].trim().parse::<f64>(),
                parts[2].trim().parse::<f64>(),
                parts[3].trim().parse::<f64>(),
                parts[4].trim().parse::<f64>(),
            ) {
                rows.push([a, b, c, d]);
            }
        }
    }
    let stem = csv_path.file_stem().and_then(|s| s.to_str()).unwrap_or("BrainMuseumStudio");
    Ok(build_edf_bytes(&rows, stem))
}
