//! Muse 2 / Muse S / Muse 2016 BLE GATT UUIDs and binary packet decoders.

use uuid::{uuid, Uuid};

pub const EEG_SAMPLE_RATE: f64 = 256.0;
pub const PPG_SAMPLE_RATE: f64 = 64.0;
#[allow(dead_code)]
pub const IMU_SAMPLE_RATE: f64 = 52.0;

#[allow(dead_code)]
pub const MUSE_SERVICE_UUID: Uuid = uuid!("0000fe8d-0000-1000-8000-00805f9b34fb");
pub const CONTROL_CHAR_UUID: Uuid = uuid!("273e0001-4c4d-454d-96be-f03bac821358");
pub const TELEMETRY_CHAR_UUID: Uuid = uuid!("273e000b-4c4d-454d-96be-f03bac821358");
pub const GYRO_CHAR_UUID: Uuid = uuid!("273e0009-4c4d-454d-96be-f03bac821358");
pub const ACCEL_CHAR_UUID: Uuid = uuid!("273e000a-4c4d-454d-96be-f03bac821358");

pub const EEG_TP9_UUID: Uuid = uuid!("273e0003-4c4d-454d-96be-f03bac821358");
pub const EEG_AF7_UUID: Uuid = uuid!("273e0004-4c4d-454d-96be-f03bac821358");
pub const EEG_AF8_UUID: Uuid = uuid!("273e0005-4c4d-454d-96be-f03bac821358");
pub const EEG_TP10_UUID: Uuid = uuid!("273e0006-4c4d-454d-96be-f03bac821358");

pub const PPG_IR_UUID: Uuid = uuid!("273e0010-4c4d-454d-96be-f03bac821358");

pub const EEG_CHANNELS: [&str; 4] = ["TP9", "AF7", "AF8", "TP10"];
pub const EEG_SCALE_UV: f64 = 0.48828125; // 1000.0 / 2048.0
pub const ACCEL_SCALE_G: f64 = 0.0000610352;
pub const GYRO_SCALE_DPS: f64 = 0.0074768;

/// Encode a Muse ASCII control command (e.g. "h", "p50", "d", "k") as `[len, bytes..., '\n']`.
pub fn encode_command(cmd: &str) -> Vec<u8> {
    let mut payload = cmd.as_bytes().to_vec();
    payload.push(b'\n');
    let mut out = Vec::with_capacity(payload.len() + 1);
    out.push(payload.len() as u8);
    out.extend_from_slice(&payload);
    out
}

/// Decode a 20-byte Muse EEG BLE notification into `(packet_index, [12 samples in uV])`.
pub fn decode_eeg_packet(data: &[u8]) -> Option<(u16, Vec<f64>)> {
    if data.len() < 20 {
        return None;
    }
    let idx = u16::from_be_bytes([data[0], data[1]]);
    let mut samples = Vec::with_capacity(12);
    let mut i = 2;
    while i + 2 < 20 {
        let b0 = data[i] as u16;
        let b1 = data[i + 1] as u16;
        let b2 = data[i + 2] as u16;
        let s0 = (b0 << 4) | (b1 >> 4);
        let s1 = ((b1 & 0x0f) << 8) | b2;
        samples.push((s0 as f64 - 2048.0) * EEG_SCALE_UV);
        samples.push((s1 as f64 - 2048.0) * EEG_SCALE_UV);
        i += 3;
    }
    Some((idx, samples))
}

/// Decode a 20-byte Muse optical PPG packet into `(packet_index, [6 24-bit samples])`.
pub fn decode_ppg_packet(data: &[u8]) -> Option<(u16, Vec<f64>)> {
    if data.len() < 20 {
        return None;
    }
    let idx = u16::from_be_bytes([data[0], data[1]]);
    let mut samples = Vec::with_capacity(6);
    let mut i = 2;
    while i + 2 < 20 {
        let val = ((data[i] as u32) << 16) | ((data[i + 1] as u32) << 8) | (data[i + 2] as u32);
        samples.push(val as f64);
        i += 3;
    }
    Some((idx, samples))
}

/// Decode a 20-byte Muse IMU (accel or gyro) packet into 3 `(x, y, z)` samples.
pub fn decode_imu_packet(data: &[u8], scale: f64) -> Option<(u16, Vec<(f64, f64, f64)>)> {
    if data.len() < 20 {
        return None;
    }
    let idx = u16::from_be_bytes([data[0], data[1]]);
    let mut out = Vec::with_capacity(3);
    for s in 0..3 {
        let off = 2 + s * 6;
        let x = i16::from_be_bytes([data[off], data[off + 1]]) as f64 * scale;
        let y = i16::from_be_bytes([data[off + 2], data[off + 3]]) as f64 * scale;
        let z = i16::from_be_bytes([data[off + 4], data[off + 5]]) as f64 * scale;
        out.push((x, y, z));
    }
    Some((idx, out))
}

/// Decode a Muse telemetry packet into battery percentage `0.0..100.0`.
pub fn decode_telemetry_battery(data: &[u8]) -> Option<f64> {
    if data.len() < 4 {
        return None;
    }
    let raw = u16::from_be_bytes([data[2], data[3]]) as f64;
    Some((raw / 512.0).clamp(0.0, 100.0))
}

pub fn eeg_channel_for_uuid(u: Uuid) -> Option<&'static str> {
    if u == EEG_TP9_UUID {
        Some("TP9")
    } else if u == EEG_AF7_UUID {
        Some("AF7")
    } else if u == EEG_AF8_UUID {
        Some("AF8")
    } else if u == EEG_TP10_UUID {
        Some("TP10")
    } else {
        None
    }
}
