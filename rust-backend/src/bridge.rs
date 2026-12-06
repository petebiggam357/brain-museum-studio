//! Zero-dependency OSC 1.0 UDP Bridge matching Brain Museum Studio's OSC schema.

use std::net::UdpSocket;

use serde::Serialize;

#[derive(Clone, Debug)]
pub enum OscArg {
    Int(i32),
    Float(f32),
    Str(String),
}

fn osc_pad(s: &str) -> Vec<u8> {
    let mut b = s.as_bytes().to_vec();
    b.push(0);
    while b.len() % 4 != 0 {
        b.push(0);
    }
    b
}

pub fn encode_osc_message(address: &str, args: &[OscArg]) -> Vec<u8> {
    let mut out = osc_pad(address);
    let mut tags = String::from(",");
    for a in args {
        match a {
            OscArg::Int(_) => tags.push('i'),
            OscArg::Float(_) => tags.push('f'),
            OscArg::Str(_) => tags.push('s'),
        }
    }
    out.extend_from_slice(&osc_pad(&tags));
    for a in args {
        match a {
            OscArg::Int(v) => out.extend_from_slice(&v.to_be_bytes()),
            OscArg::Float(v) => out.extend_from_slice(&v.to_be_bytes()),
            OscArg::Str(s) => out.extend_from_slice(&osc_pad(s)),
        }
    }
    out
}

/// Decode an incoming OSC 1.0 packet for `/muse/eeg` containing 4 big-endian floats `(TP9, AF7, AF8, TP10)`.
pub fn decode_osc_eeg_packet(data: &[u8]) -> Option<[f64; 4]> {
    let nul = data.iter().position(|&b| b == 0)?;
    let addr = std::str::from_utf8(&data[..nul]).ok()?;
    if addr != "/muse/eeg" {
        return None;
    }
    let tag_start = (nul + 4) & !3;
    if tag_start >= data.len() {
        return None;
    }
    let tag_nul = data[tag_start..].iter().position(|&b| b == 0)? + tag_start;
    let tags = std::str::from_utf8(&data[tag_start..tag_nul]).ok()?;
    if !tags.starts_with(",ffff") {
        return None;
    }
    let arg_start = (tag_nul + 4) & !3;
    if arg_start + 16 > data.len() {
        return None;
    }
    let mut vals = [0.0_f64; 4];
    for i in 0..4 {
        let off = arg_start + i * 4;
        vals[i] = f32::from_be_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]]) as f64;
    }
    Some(vals)
}

#[derive(Clone, Debug, Serialize)]
pub struct OscStatus {
    pub enabled: bool,
    pub host: String,
    pub port: u16,
    pub packets_sent: u64,
}

pub struct OscBridge {
    pub enabled: bool,
    pub host: String,
    pub port: u16,
    pub packets_sent: u64,
    sock: Option<UdpSocket>,
}

impl OscBridge {
    pub fn new() -> Self {
        let sock = UdpSocket::bind("0.0.0.0:0").ok();
        Self {
            enabled: false,
            host: "127.0.0.1".to_string(),
            port: 5000,
            packets_sent: 0,
            sock,
        }
    }

    pub fn configure(&mut self, host: String, port: u16, enabled: bool) {
        self.host = host;
        self.port = port;
        self.enabled = enabled;
    }

    pub fn status(&self) -> OscStatus {
        OscStatus {
            enabled: self.enabled,
            host: self.host.clone(),
            port: self.port,
            packets_sent: self.packets_sent,
        }
    }

    pub fn send(&mut self, address: &str, args: &[OscArg]) {
        if let Some(sock) = &self.sock {
            let pkt = encode_osc_message(address, args);
            let target = format!("{}:{}", self.host, self.port);
            if sock.send_to(&pkt, &target).is_ok() {
                self.packets_sent += 1;
            }
        }
    }

    pub fn broadcast_frame(&mut self, frame: &serde_json::Value) {
        if !self.enabled {
            return;
        }
        if let Some(rel) = frame.get("bands").and_then(|b| b.get("relative")).and_then(|r| r.as_object()) {
            for (band, val) in rel {
                if let Some(v) = val.as_f64() {
                    self.send(
                        &format!("/muse/elements/{band}_relative"),
                        &[OscArg::Float((v / 100.0) as f32)],
                    );
                }
            }
        }
        if let Some(m) = frame.get("metrics") {
            if let Some(f) = m.get("focus").and_then(|v| v.as_f64()) {
                self.send("/muse/metrics/focus", &[OscArg::Float((f / 100.0) as f32)]);
            }
            if let Some(c) = m.get("calm").and_then(|v| v.as_f64()) {
                self.send("/muse/metrics/calm", &[OscArg::Float((c / 100.0) as f32)]);
            }
            if let Some(bpm) = m.get("heart_rate_bpm").and_then(|v| v.as_f64()) {
                self.send("/muse/ppg/bpm", &[OscArg::Float(bpm as f32)]);
            }
            if let Some(rmssd) = m.get("hrv_rmssd_ms").and_then(|v| v.as_f64()) {
                self.send("/muse/ppg/hrv_rmssd", &[OscArg::Float(rmssd as f32)]);
            }
            if let Some(coh) = m.get("hrv_coherence").and_then(|v| v.as_f64()) {
                self.send("/muse/ppg/coherence", &[OscArg::Float((coh / 100.0) as f32)]);
            }
        }
        if let Some(events) = frame.get("events").and_then(|e| e.as_array()) {
            for ev in events {
                if let Some(k) = ev.get("kind").and_then(|v| v.as_str()) {
                    self.send(&format!("/muse/elements/{k}"), &[OscArg::Int(1)]);
                }
            }
        }
        if let Some(ml) = frame.get("ml_prediction").and_then(|m| m.as_object()) {
            if let (Some(lbl), Some(conf)) = (
                ml.get("label").and_then(|v| v.as_str()),
                ml.get("confidence").and_then(|v| v.as_f64()),
            ) {
                self.send("/muse/ml/state", &[OscArg::Str(lbl.to_string()), OscArg::Float(conf as f32)]);
            }
        }
    }
}
