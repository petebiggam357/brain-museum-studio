//! Real-time pure-Rust DSP for Muse 2 / Muse S EEG & PPG.
//!
//! Includes:
//! - Stateful Biquad IIR Notch (60/50 Hz) + 1–45 Hz Bandpass filters
//! - Real-time MAD-thresholded, ±6-sample padded Blink/EMG Artifact Gate
//! - 512-sample Hann-windowed FFT (`rustfft`) for 5 frequency bands + 1–45 Hz spectrum
//! - 6-pair cross-channel coherence & Frontal Alpha Asymmetry
//! - Optical PPG Heart Rate (BPM), HRV (RMSSD ms), and Heart Coherence (%)
//! - Blink, Double-Blink, Jaw-Clench, and Head-Tilt gesture detection

use std::collections::{HashMap, VecDeque};
use std::f64::consts::PI;
use std::time::{SystemTime, UNIX_EPOCH};

use rustfft::{num_complex::Complex, FftPlanner};
use serde::{Deserialize, Serialize};

use crate::protocol::{EEG_CHANNELS, EEG_SAMPLE_RATE, PPG_SAMPLE_RATE};

pub const EEG_WIN: usize = 512;
pub const PPG_WIN: usize = 512;

const BANDS: [(&str, f64, f64); 5] = [
    ("delta", 1.0, 4.0),
    ("theta", 4.0, 8.0),
    ("alpha", 8.0, 13.0),
    ("beta", 13.0, 30.0),
    ("gamma", 30.0, 44.0),
];

const COH_PAIRS: [(&str, &str, &str); 6] = [
    ("AF7_AF8", "AF7", "AF8"),
    ("TP9_TP10", "TP9", "TP10"),
    ("AF7_TP9", "AF7", "TP9"),
    ("AF8_TP10", "AF8", "TP10"),
    ("AF7_TP10", "AF7", "TP10"),
    ("AF8_TP9", "AF8", "TP9"),
];

fn now_sec() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

#[derive(Clone, Debug)]
struct Biquad {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    z1: f64,
    z2: f64,
}

impl Biquad {
    fn notch(freq: f64, fs: f64, q: f64) -> Self {
        let w0 = 2.0 * PI * freq / fs;
        let alpha = w0.sin() / (2.0 * q);
        let cos_w0 = w0.cos();
        let a0 = 1.0 + alpha;
        Self {
            b0: 1.0 / a0,
            b1: (-2.0 * cos_w0) / a0,
            b2: 1.0 / a0,
            a1: (-2.0 * cos_w0) / a0,
            a2: (1.0 - alpha) / a0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    fn highpass(freq: f64, fs: f64, q: f64) -> Self {
        let w0 = 2.0 * PI * freq / fs;
        let alpha = w0.sin() / (2.0 * q);
        let cos_w0 = w0.cos();
        let a0 = 1.0 + alpha;
        Self {
            b0: ((1.0 + cos_w0) / 2.0) / a0,
            b1: (-(1.0 + cos_w0)) / a0,
            b2: ((1.0 + cos_w0) / 2.0) / a0,
            a1: (-2.0 * cos_w0) / a0,
            a2: (1.0 - alpha) / a0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    fn lowpass(freq: f64, fs: f64, q: f64) -> Self {
        let w0 = 2.0 * PI * freq / fs;
        let alpha = w0.sin() / (2.0 * q);
        let cos_w0 = w0.cos();
        let a0 = 1.0 + alpha;
        Self {
            b0: ((1.0 - cos_w0) / 2.0) / a0,
            b1: (1.0 - cos_w0) / a0,
            b2: ((1.0 - cos_w0) / 2.0) / a0,
            a1: (-2.0 * cos_w0) / a0,
            a2: (1.0 - alpha) / a0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    #[inline]
    fn process(&mut self, x: f64) -> f64 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DetectedEvent {
    pub ts: f64,
    pub kind: String,
    pub label: String,
    pub confidence: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FilterConfig {
    pub notch_hz: Option<f64>,
    pub bandpass: bool,
    pub artifact_rejection: bool,
}

pub struct SignalProcessor {
    pub notch_hz: Option<f64>,
    pub bandpass: bool,
    pub artifact_rejection: bool,

    eeg_raw: HashMap<&'static str, VecDeque<f64>>,
    eeg_filt: HashMap<&'static str, VecDeque<f64>>,
    eeg_pending: HashMap<&'static str, Vec<f64>>,
    filters: HashMap<&'static str, Vec<Biquad>>,

    ppg_ir: VecDeque<f64>,
    ppg_pending: Vec<f64>,

    pub accel: (f64, f64, f64),
    pub gyro: (f64, f64, f64),
    pub battery_pct: Option<f64>,

    events: Vec<DetectedEvent>,
    last_blink_ts: f64,
    prev_blink_ts: f64,
    last_double_blink_ts: f64,
    last_jaw_ts: f64,
    last_tilt_ts: f64,

    hann: Vec<f64>,
    hann_power: f64,
    fft_planner: FftPlanner<f64>,

    pub latest_spectrum: Vec<f64>,
    pub latest_per_channel: HashMap<String, HashMap<String, f64>>,
    pub latest_coherence: HashMap<String, f64>,
    pub latest_artifact_pct: f64,
    pub latest_features: Option<Vec<f64>>,
    pub latest_hrv_rmssd: Option<f64>,
    pub latest_hrv_coherence: Option<f64>,
}

impl SignalProcessor {
    pub fn new() -> Self {
        let mut eeg_raw = HashMap::new();
        let mut eeg_filt = HashMap::new();
        let mut eeg_pending = HashMap::new();
        for ch in EEG_CHANNELS {
            eeg_raw.insert(ch, VecDeque::with_capacity(EEG_WIN + 32));
            eeg_filt.insert(ch, VecDeque::with_capacity(EEG_WIN + 32));
            eeg_pending.insert(ch, Vec::new());
        }

        let hann: Vec<f64> = (0..EEG_WIN)
            .map(|i| 0.5 * (1.0 - (2.0 * PI * i as f64 / (EEG_WIN - 1) as f64).cos()))
            .collect();
        let hann_power: f64 = hann.iter().map(|w| w * w).sum();

        let mut sp = Self {
            notch_hz: Some(60.0),
            bandpass: true,
            artifact_rejection: true,
            eeg_raw,
            eeg_filt,
            eeg_pending,
            filters: HashMap::new(),
            ppg_ir: VecDeque::with_capacity(PPG_WIN + 32),
            ppg_pending: Vec::new(),
            accel: (0.0, 0.0, 1.0),
            gyro: (0.0, 0.0, 0.0),
            battery_pct: None,
            events: Vec::new(),
            last_blink_ts: 0.0,
            prev_blink_ts: 0.0,
            last_double_blink_ts: 0.0,
            last_jaw_ts: 0.0,
            last_tilt_ts: 0.0,
            hann,
            hann_power,
            fft_planner: FftPlanner::new(),
            latest_spectrum: vec![-3.0; 45],
            latest_per_channel: HashMap::new(),
            latest_coherence: HashMap::new(),
            latest_artifact_pct: 0.0,
            latest_features: None,
            latest_hrv_rmssd: None,
            latest_hrv_coherence: None,
        };
        sp.rebuild_filters();
        sp
    }

    pub fn filter_config(&self) -> FilterConfig {
        FilterConfig {
            notch_hz: self.notch_hz,
            bandpass: self.bandpass,
            artifact_rejection: self.artifact_rejection,
        }
    }

    pub fn configure_filters(
        &mut self,
        notch_hz: Option<f64>,
        set_notch: bool,
        bandpass: Option<bool>,
        artifact_rejection: Option<bool>,
    ) {
        if set_notch {
            self.notch_hz = notch_hz.filter(|&f| f > 0.0);
        }
        if let Some(bp) = bandpass {
            self.bandpass = bp;
        }
        if let Some(ar) = artifact_rejection {
            self.artifact_rejection = ar;
        }
        self.rebuild_filters();
    }

    fn rebuild_filters(&mut self) {
        let mut map = HashMap::new();
        for ch in EEG_CHANNELS {
            let mut chain = Vec::new();
            if let Some(f0) = self.notch_hz {
                chain.push(Biquad::notch(f0, EEG_SAMPLE_RATE, 30.0));
            }
            if self.bandpass {
                let q = std::f64::consts::FRAC_1_SQRT_2;
                chain.push(Biquad::highpass(1.0, EEG_SAMPLE_RATE, q));
                chain.push(Biquad::lowpass(45.0, EEG_SAMPLE_RATE, q));
            }
            map.insert(ch, chain);
        }
        self.filters = map;
    }

    pub fn reset(&mut self) {
        for ch in EEG_CHANNELS {
            self.eeg_raw.get_mut(ch).unwrap().clear();
            self.eeg_filt.get_mut(ch).unwrap().clear();
            self.eeg_pending.get_mut(ch).unwrap().clear();
        }
        self.ppg_ir.clear();
        self.ppg_pending.clear();
        self.events.clear();
        self.latest_artifact_pct = 0.0;
        self.latest_features = None;
        self.rebuild_filters();
    }

    pub fn push_marker(&mut self, label: String) -> DetectedEvent {
        let ev = DetectedEvent {
            ts: now_sec(),
            kind: "marker".to_string(),
            label,
            confidence: 1.0,
        };
        self.events.push(ev.clone());
        ev
    }

    pub fn push_eeg(&mut self, channel: &'static str, samples: &[f64]) {
        let raw_buf = match self.eeg_raw.get_mut(channel) {
            Some(b) => b,
            None => return,
        };
        for &v in samples {
            if raw_buf.len() >= EEG_WIN {
                raw_buf.pop_front();
            }
            raw_buf.push_back(v);
        }

        let chain = self.filters.get_mut(channel).unwrap();
        let filt_buf = self.eeg_filt.get_mut(channel).unwrap();
        let pending = self.eeg_pending.get_mut(channel).unwrap();

        for &v in samples {
            let mut y = v;
            for bq in chain.iter_mut() {
                y = bq.process(y);
            }
            if filt_buf.len() >= EEG_WIN {
                filt_buf.pop_front();
            }
            filt_buf.push_back(y);
            pending.push(y);
        }

        // Blink & Double-Blink detection on frontal raw channels
        let now = now_sec();
        if (channel == "AF7" || channel == "AF8") && (now - self.last_blink_ts) > 0.35 {
            let rb = &self.eeg_raw[channel];
            if rb.len() >= 48 {
                let mut tail: Vec<f64> = rb.iter().rev().take(48).copied().collect();
                let med = median_in_place(&mut tail);
                let peak_dev = samples
                    .iter()
                    .map(|&v| (v - med).abs())
                    .fold(0.0_f64, f64::max);
                if peak_dev > 135.0 && peak_dev < 850.0 {
                    let gap = now - self.prev_blink_ts;
                    self.prev_blink_ts = self.last_blink_ts;
                    self.last_blink_ts = now;
                    self.events.push(DetectedEvent {
                        ts: now,
                        kind: "blink".to_string(),
                        label: format!("Eye Blink ({channel})"),
                        confidence: (peak_dev / 260.0).min(1.0),
                    });
                    if (0.30..=0.95).contains(&gap) && (now - self.last_double_blink_ts) > 1.2 {
                        self.last_double_blink_ts = now;
                        self.events.push(DetectedEvent {
                            ts: now,
                            kind: "double_blink".to_string(),
                            label: "Double Blink".to_string(),
                            confidence: 0.95,
                        });
                    }
                }
            }
        }
    }

    pub fn push_ppg(&mut self, samples: &[f64]) {
        for &v in samples {
            if self.ppg_ir.len() >= PPG_WIN {
                self.ppg_ir.pop_front();
            }
            self.ppg_ir.push_back(v);
            self.ppg_pending.push(v);
        }
    }

    pub fn push_accel(&mut self, samples: &[(f64, f64, f64)]) {
        if let Some(&last) = samples.last() {
            self.accel = last;
            let now = now_sec();
            if (now - self.last_tilt_ts) > 1.5 {
                if last.1 > 0.42 {
                    self.last_tilt_ts = now;
                    self.events.push(DetectedEvent {
                        ts: now,
                        kind: "head_tilt_right".to_string(),
                        label: "Head Tilt Right".to_string(),
                        confidence: last.1.min(1.0),
                    });
                } else if last.1 < -0.42 {
                    self.last_tilt_ts = now;
                    self.events.push(DetectedEvent {
                        ts: now,
                        kind: "head_tilt_left".to_string(),
                        label: "Head Tilt Left".to_string(),
                        confidence: last.1.abs().min(1.0),
                    });
                }
            }
        }
    }

    pub fn push_gyro(&mut self, samples: &[(f64, f64, f64)]) {
        if let Some(&last) = samples.last() {
            self.gyro = last;
        }
    }

    pub fn compute_band_powers(&mut self) -> (HashMap<String, f64>, HashMap<String, f64>) {
        let mut abs_acc: HashMap<&str, Vec<f64>> = BANDS.iter().map(|(b, _, _)| (*b, vec![])).collect();
        let mut rel_acc: HashMap<&str, Vec<f64>> = BANDS.iter().map(|(b, _, _)| (*b, vec![])).collect();
        let mut per_ch_rel: HashMap<String, HashMap<String, f64>> = HashMap::new();
        let mut ch_sigs: HashMap<&str, Vec<f64>> = HashMap::new();
        let mut psd_stack: Vec<Vec<f64>> = Vec::new();
        let mut high_emg: Vec<f64> = Vec::new();
        let mut artifact_ratios: Vec<f64> = Vec::new();

        let fft = self.fft_planner.plan_fft_forward(EEG_WIN);
        let n_bins = EEG_WIN / 2 + 1;
        let df = EEG_SAMPLE_RATE / EEG_WIN as f64;

        for ch in EEG_CHANNELS {
            let buf = &self.eeg_filt[ch];
            if buf.len() < EEG_WIN {
                continue;
            }
            let mut sig: Vec<f64> = buf.iter().copied().collect();
            let mean = sig.iter().sum::<f64>() / EEG_WIN as f64;
            for v in &mut sig {
                *v -= mean;
            }

            if self.artifact_rejection {
                let mut tmp = sig.clone();
                let med = median_in_place(&mut tmp);
                let mut devs: Vec<f64> = sig.iter().map(|v| (v - med).abs()).collect();
                let mut devs_sorted = devs.clone();
                let sigma = 1.4826 * median_in_place(&mut devs_sorted);
                let thresh = (3.8 * sigma).clamp(70.0, 130.0);
                let bad: Vec<bool> = devs.drain(..).map(|d| d > thresh).collect();
                let bad_cnt = bad.iter().filter(|&&b| b).count();
                if bad_cnt > 0 {
                    artifact_ratios.push(100.0 * bad_cnt as f64 / EEG_WIN as f64);
                    // Pad mask by ±6 samples (~23 ms) for filter ringing shoulders
                    let mut bad_pad = vec![false; EEG_WIN];
                    for (i, &is_bad) in bad.iter().enumerate() {
                        if is_bad {
                            let lo = i.saturating_sub(6);
                            let hi = (i + 6).min(EEG_WIN - 1);
                            for slot in &mut bad_pad[lo..=hi] {
                                *slot = true;
                            }
                        }
                    }
                    let good_idx: Vec<usize> = bad_pad
                        .iter()
                        .enumerate()
                        .filter_map(|(i, &b)| (!b).then_some(i))
                        .collect();
                    if good_idx.len() >= EEG_WIN / 4 {
                        for i in 0..EEG_WIN {
                            if bad_pad[i] {
                                sig[i] = linear_interp(i, &good_idx, &sig);
                            }
                        }
                        let m2 = sig.iter().sum::<f64>() / EEG_WIN as f64;
                        for v in &mut sig {
                            *v -= m2;
                        }
                    } else {
                        for v in &mut sig {
                            *v = v.clamp(med - 110.0, med + 110.0);
                        }
                    }
                } else {
                    artifact_ratios.push(0.0);
                }
            }

            ch_sigs.insert(ch, sig.clone());

            let mut complex: Vec<Complex<f64>> = sig
                .iter()
                .zip(self.hann.iter())
                .map(|(&s, &w)| Complex::new(s * w, 0.0))
                .collect();
            fft.process(&mut complex);

            let scale = 1.0 / (EEG_SAMPLE_RATE * self.hann_power);
            let psd: Vec<f64> = complex[..n_bins]
                .iter()
                .map(|c| c.norm_sqr() * scale)
                .collect();

            let total_power: f64 = psd
                .iter()
                .enumerate()
                .filter_map(|(k, &p)| {
                    let f = k as f64 * df;
                    (f >= 1.0 && f < 44.0).then_some(p)
                })
                .sum::<f64>()
                + 1e-12;

            let mut ch_rel = HashMap::new();
            for (bname, flo, fhi) in BANDS {
                let bp: f64 = psd
                    .iter()
                    .enumerate()
                    .filter_map(|(k, &p)| {
                        let f = k as f64 * df;
                        (f >= flo && f < fhi).then_some(p)
                    })
                    .sum::<f64>()
                    + 1e-12;
                abs_acc.get_mut(bname).unwrap().push(bp.log10());
                let rel_pct = 100.0 * bp / total_power;
                rel_acc.get_mut(bname).unwrap().push(rel_pct);
                ch_rel.insert(bname.to_string(), (rel_pct * 10.0).round() / 10.0);
            }
            per_ch_rel.insert(ch.to_string(), ch_rel);

            if ch == "TP9" || ch == "TP10" {
                let mut emg_sum = 0.0;
                let mut emg_n = 0;
                for (k, &p) in psd.iter().enumerate() {
                    let f = k as f64 * df;
                    if (35.0..=55.0).contains(&f) {
                        emg_sum += p;
                        emg_n += 1;
                    }
                }
                if emg_n > 0 {
                    high_emg.push(emg_sum / emg_n as f64);
                }
            }

            psd_stack.push(psd);
        }

        // 1..45 Hz spectrum bins (log10)
        if !psd_stack.is_empty() {
            let mut mean_psd = vec![0.0; n_bins];
            for p in &psd_stack {
                for (i, &v) in p.iter().enumerate() {
                    mean_psd[i] += v;
                }
            }
            for v in &mut mean_psd {
                *v /= psd_stack.len() as f64;
            }
            let mut bins = Vec::with_capacity(45);
            for hz in 1..=45 {
                let mut s = 0.0;
                let mut c = 0;
                for (k, &v) in mean_psd.iter().enumerate() {
                    let f = k as f64 * df;
                    if f >= (hz as f64 - 0.5) && f < (hz as f64 + 0.5) {
                        s += v;
                        c += 1;
                    }
                }
                let val = if c > 0 { (s / c as f64 + 1e-12).log10() } else { -3.0 };
                bins.push((val * 100.0).round() / 100.0);
            }
            self.latest_spectrum = bins;
        }

        // Jaw clench from temporal high-frequency EMG
        let now = now_sec();
        if !high_emg.is_empty() && (now - self.last_jaw_ts) > 1.0 {
            let avg_emg = high_emg.iter().sum::<f64>() / high_emg.len() as f64;
            if avg_emg > 18.0 {
                self.last_jaw_ts = now;
                self.events.push(DetectedEvent {
                    ts: now,
                    kind: "jaw_clench".to_string(),
                    label: "Jaw Clench (EMG)".to_string(),
                    confidence: (avg_emg / 60.0).min(1.0),
                });
            }
        }

        // Cross-channel coherence (normalized correlation^2)
        let mut coh = HashMap::new();
        for (key, c1, c2) in COH_PAIRS {
            if let (Some(s1), Some(s2)) = (ch_sigs.get(c1), ch_sigs.get(c2)) {
                let num: f64 = s1.iter().zip(s2.iter()).map(|(a, b)| a * b).sum();
                let d1: f64 = s1.iter().map(|a| a * a).sum::<f64>().sqrt();
                let d2: f64 = s2.iter().map(|b| b * b).sum::<f64>().sqrt();
                let r = (num / (d1 * d2 + 1e-12)).clamp(-1.0, 1.0);
                coh.insert(key.to_string(), ((r * r * 100.0) * 10.0).round() / 10.0);
            } else {
                coh.insert(key.to_string(), 0.0);
            }
        }
        self.latest_coherence = coh;
        self.latest_per_channel = per_ch_rel.clone();
        self.latest_artifact_pct = if artifact_ratios.is_empty() {
            0.0
        } else {
            ((artifact_ratios.iter().sum::<f64>() / artifact_ratios.len() as f64) * 10.0).round() / 10.0
        };

        let mut abs_out = HashMap::new();
        let mut rel_out = HashMap::new();
        for (bname, _, _) in BANDS {
            let a = &abs_acc[bname];
            let r = &rel_acc[bname];
            abs_out.insert(
                bname.to_string(),
                if a.is_empty() { 0.0 } else { ((a.iter().sum::<f64>() / a.len() as f64) * 1000.0).round() / 1000.0 },
            );
            rel_out.insert(
                bname.to_string(),
                if r.is_empty() { 0.0 } else { ((r.iter().sum::<f64>() / r.len() as f64) * 10.0).round() / 10.0 },
            );
        }

        // Build 24-feature ML vector when all 4 channels are ready
        if per_ch_rel.len() == 4 {
            let mut feats = Vec::with_capacity(24);
            for ch in EEG_CHANNELS {
                let m = &per_ch_rel[ch];
                for (b, _, _) in BANDS {
                    feats.push(*m.get(b).unwrap_or(&0.0));
                }
            }
            for ch in EEG_CHANNELS {
                let rms = self.channel_rms(ch);
                feats.push(rms);
            }
            self.latest_features = Some(feats);
        }

        (abs_out, rel_out)
    }

    pub fn channel_rms(&self, ch: &'static str) -> f64 {
        let buf = &self.eeg_filt[ch];
        if buf.len() < 32 {
            return 0.0;
        }
        let n = buf.len().min(128);
        let sq: f64 = buf.iter().rev().take(n).map(|v| v * v).sum();
        ((sq / n as f64).sqrt() * 10.0).round() / 10.0
    }

    pub fn contact_quality(&self) -> (HashMap<String, i32>, HashMap<String, f64>) {
        let mut q = HashMap::new();
        let mut rms_map = HashMap::new();
        for ch in EEG_CHANNELS {
            let rms = self.channel_rms(ch);
            rms_map.insert(ch.to_string(), rms);
            let grade = if rms < 1.5 || rms > 220.0 {
                0
            } else if rms <= 65.0 {
                3
            } else if rms <= 130.0 {
                2
            } else {
                1
            };
            q.insert(ch.to_string(), grade);
        }
        (q, rms_map)
    }

    pub fn compute_heart_rate(&mut self) -> Option<f64> {
        if self.ppg_ir.len() < 192 {
            return None;
        }
        let n = self.ppg_ir.len();
        let mean = self.ppg_ir.iter().sum::<f64>() / n as f64;
        let centered: Vec<f64> = self.ppg_ir.iter().map(|v| v - mean).collect();
        let std = (centered.iter().map(|v| v * v).sum::<f64>() / n as f64).sqrt();
        if std < 1e-6 {
            return None;
        }
        let thresh = 0.45 * std;
        let min_dist = (0.4 * PPG_SAMPLE_RATE) as usize; // <=150 BPM
        let mut peaks: Vec<usize> = Vec::new();
        for i in 1..(n - 1) {
            if centered[i] > thresh && centered[i] >= centered[i - 1] && centered[i] >= centered[i + 1] {
                if peaks.last().map(|&p| i - p >= min_dist).unwrap_or(true) {
                    peaks.push(i);
                }
            }
        }
        if peaks.len() < 3 {
            return None;
        }
        let ibis: Vec<f64> = peaks
            .windows(2)
            .map(|w| (w[1] - w[0]) as f64 / PPG_SAMPLE_RATE)
            .filter(|&dt| (0.35..=1.5).contains(&dt))
            .collect();
        if ibis.len() < 2 {
            return None;
        }
        let mean_ibi = ibis.iter().sum::<f64>() / ibis.len() as f64;
        let bpm = (60.0 / mean_ibi).clamp(40.0, 180.0);

        // RMSSD (ms) & Heart Coherence (%)
        let mut diff_sq = 0.0;
        for w in ibis.windows(2) {
            let d = (w[1] - w[0]) * 1000.0;
            diff_sq += d * d;
        }
        let rmssd = (diff_sq / (ibis.len() - 1) as f64).sqrt();
        self.latest_hrv_rmssd = Some((rmssd * 10.0).round() / 10.0);
        let coh = (100.0 * (1.0 - (rmssd - 45.0).abs() / 90.0)).clamp(10.0, 100.0);
        self.latest_hrv_coherence = Some((coh * 10.0).round() / 10.0);

        Some((bpm * 10.0).round() / 10.0)
    }

    pub fn drain_frame(&mut self) -> serde_json::Value {
        let (abs_b, rel_b) = self.compute_band_powers();
        let (quality, rms) = self.contact_quality();
        let bpm = self.compute_heart_rate();

        let alpha = *rel_b.get("alpha").unwrap_or(&0.0);
        let beta = *rel_b.get("beta").unwrap_or(&0.0);
        let theta = *rel_b.get("theta").unwrap_or(&0.0);
        let focus = ((beta / (alpha + theta + 1.0)) * 65.0).clamp(0.0, 100.0);
        let calm = ((alpha / (beta + 5.0)) * 55.0).clamp(0.0, 100.0);

        // Research biomarkers: Frontal Alpha Asymmetry (FAA), Theta/Beta Ratio (TBR), High-Beta (20-30 Hz)
        let af7_a = self.latest_per_channel.get("AF7").and_then(|m| m.get("alpha")).copied().unwrap_or(0.0);
        let af8_a = self.latest_per_channel.get("AF8").and_then(|m| m.get("alpha")).copied().unwrap_or(0.0);
        let faa = (((af8_a + 1.0).ln() - (af7_a + 1.0).ln()) * 1000.0).round() / 1000.0;
        let tbr = ((theta / beta.max(1.0)) * 100.0).round() / 100.0;
        let high_beta = if self.latest_spectrum.len() >= 30 {
            let lin: Vec<f64> = self.latest_spectrum[..44].iter().map(|&v| 10.0_f64.powf(v)).collect();
            let tot: f64 = lin.iter().sum::<f64>() + 1e-12;
            let hb: f64 = lin[19..30].iter().sum();
            ((100.0 * hb / tot) * 10.0).round() / 10.0
        } else {
            ((beta * 0.45) * 10.0).round() / 10.0
        };

        let mut eeg_out = serde_json::Map::new();
        for ch in EEG_CHANNELS {
            let chunk = std::mem::take(self.eeg_pending.get_mut(ch).unwrap());
            let rounded: Vec<f64> = chunk.into_iter().map(|v| (v * 100.0).round() / 100.0).collect();
            eeg_out.insert(ch.to_string(), serde_json::json!(rounded));
        }

        let ppg_chunk = std::mem::take(&mut self.ppg_pending);
        let events = std::mem::take(&mut self.events);

        serde_json::json!({
            "ts": now_sec(),
            "eeg": eeg_out,
            "ppg": ppg_chunk,
            "quality": quality,
            "rms": rms,
            "bands": {
                "absolute": abs_b,
                "relative": rel_b,
                "per_channel": self.latest_per_channel,
            },
            "spectrum": self.latest_spectrum,
            "coherence": self.latest_coherence,
            "metrics": {
                "focus": (focus * 10.0).round() / 10.0,
                "calm": (calm * 10.0).round() / 10.0,
                "heart_rate_bpm": bpm,
                "hrv_rmssd_ms": self.latest_hrv_rmssd,
                "hrv_coherence": self.latest_hrv_coherence,
                "battery_pct": self.battery_pct,
                "artifact_pct": self.latest_artifact_pct,
                "faa": faa,
                "tbr": tbr,
                "high_beta": high_beta,
            },
            "imu": {
                "accel": [self.accel.0, self.accel.1, self.accel.2],
                "gyro": [self.gyro.0, self.gyro.1, self.gyro.2],
            },
            "events": events,
            "filters": self.filter_config(),
        })
    }
}

fn median_in_place(vals: &mut [f64]) -> f64 {
    if vals.is_empty() {
        return 0.0;
    }
    vals.sort_by(|a, b| a.total_cmp(b));
    let mid = vals.len() / 2;
    if vals.len() % 2 == 1 {
        vals[mid]
    } else {
        0.5 * (vals[mid - 1] + vals[mid])
    }
}

fn linear_interp(idx: usize, good_idx: &[usize], sig: &[f64]) -> f64 {
    match good_idx.binary_search(&idx) {
        Ok(pos) => sig[good_idx[pos]],
        Err(pos) => {
            if pos == 0 {
                sig[good_idx[0]]
            } else if pos >= good_idx.len() {
                sig[*good_idx.last().unwrap()]
            } else {
                let x0 = good_idx[pos - 1];
                let x1 = good_idx[pos];
                let t = (idx - x0) as f64 / (x1 - x0) as f64;
                sig[x0] + t * (sig[x1] - sig[x0])
            }
        }
    }
}
