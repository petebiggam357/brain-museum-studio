//! Unified Muse 2 / Muse S / Muse 2016 BLE (`btleplug`), Simulator & CSV Replay Manager.

use std::f64::consts::PI;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use btleplug::api::{Central, Manager as _, Peripheral as _, ScanFilter, WriteType};
use btleplug::platform::Manager;
use futures::StreamExt;
use rand::{Rng, SeedableRng};
use serde::Serialize;
use tokio::sync::watch;

use crate::dsp::SignalProcessor;
use crate::protocol::{
    decode_eeg_packet, decode_imu_packet, decode_ppg_packet, decode_telemetry_battery,
    eeg_channel_for_uuid, encode_command, ACCEL_CHAR_UUID, ACCEL_SCALE_G, CONTROL_CHAR_UUID,
    EEG_AF7_UUID, EEG_AF8_UUID, EEG_CHANNELS, EEG_SAMPLE_RATE, EEG_TP10_UUID, EEG_TP9_UUID,
    GYRO_CHAR_UUID, GYRO_SCALE_DPS, PPG_IR_UUID, PPG_SAMPLE_RATE, TELEMETRY_CHAR_UUID,
};
use crate::recorder::SessionRecorder;

#[derive(Clone, Debug, Serialize)]
pub struct ScannedDevice {
    pub address: String,
    pub name: String,
    pub rssi: i16,
}

#[derive(Clone, Debug, Serialize)]
pub struct DeviceStatus {
    pub connected: bool,
    pub mode: String, // "disconnected" | "simulator" | "ble" | "replay"
    pub device_name: String,
    pub device_address: String,
    pub sim_state: String,
}

pub struct MuseDeviceManager {
    pub status: Arc<Mutex<DeviceStatus>>,
    sim_state: Arc<Mutex<String>>,
    pending_sim_event: Arc<Mutex<Option<String>>>,
    stop_tx: Mutex<Option<watch::Sender<bool>>>,
}

impl MuseDeviceManager {
    pub fn new() -> Self {
        Self {
            status: Arc::new(Mutex::new(DeviceStatus {
                connected: false,
                mode: "disconnected".into(),
                device_name: "Disconnected".into(),
                device_address: String::new(),
                sim_state: "calm".into(),
            })),
            sim_state: Arc::new(Mutex::new("calm".into())),
            pending_sim_event: Arc::new(Mutex::new(None)),
            stop_tx: Mutex::new(None),
        }
    }

    pub fn get_status(&self) -> DeviceStatus {
        self.status.lock().unwrap().clone()
    }

    pub fn set_sim_state(&self, state: String) {
        *self.sim_state.lock().unwrap() = state.clone();
        self.status.lock().unwrap().sim_state = state;
    }

    pub fn inject_sim_event(&self, kind: String) {
        *self.pending_sim_event.lock().unwrap() = Some(kind);
    }

    pub fn disconnect(&self) {
        if let Some(tx) = self.stop_tx.lock().unwrap().take() {
            let _ = tx.send(true);
        }
        let mut st = self.status.lock().unwrap();
        st.connected = false;
        st.mode = "disconnected".into();
        st.device_name = "Disconnected".into();
        st.device_address.clear();
    }

    pub async fn scan_ble(timeout_sec: u64) -> Result<Vec<ScannedDevice>, String> {
        let manager = Manager::new().await.map_err(|e| format!("BLE manager error: {e}"))?;
        let adapters = manager.adapters().await.map_err(|e| format!("BLE adapters error: {e}"))?;
        let adapter = adapters
            .into_iter()
            .next()
            .ok_or_else(|| "No Bluetooth LE adapter found".to_string())?;
        adapter
            .start_scan(ScanFilter::default())
            .await
            .map_err(|e| format!("BLE scan error: {e}"))?;
        tokio::time::sleep(Duration::from_secs(timeout_sec.clamp(2, 10))).await;
        let _ = adapter.stop_scan().await;

        let peripherals = adapter.peripherals().await.map_err(|e| e.to_string())?;
        let mut found = Vec::new();
        for p in peripherals {
            if let Ok(Some(props)) = p.properties().await {
                let name = props.local_name.unwrap_or_default();
                if name.to_lowercase().contains("muse") {
                    found.push(ScannedDevice {
                        address: props.address.to_string(),
                        name,
                        rssi: props.rssi.unwrap_or(-60),
                    });
                }
            }
        }
        Ok(found)
    }

    pub fn start_simulator(
        &self,
        dsp: Arc<Mutex<SignalProcessor>>,
        recorder: Arc<Mutex<SessionRecorder>>,
        initial_state: String,
    ) {
        self.disconnect();
        dsp.lock().unwrap().reset();
        self.set_sim_state(initial_state);
        {
            let mut st = self.status.lock().unwrap();
            st.connected = true;
            st.mode = "simulator".into();
            st.device_name = "Muse 2 (Simulator)".into();
            st.device_address = "SIM-MUSE-2".into();
        }
        let (tx, mut rx) = watch::channel(false);
        *self.stop_tx.lock().unwrap() = Some(tx);

        let sim_state = self.sim_state.clone();
        let pending_ev = self.pending_sim_event.clone();

        tokio::spawn(async move {
            let mut t_eeg = 0.0_f64;
            let mut t_ppg = 0.0_f64;
            let mut interval = tokio::time::interval(Duration::from_millis(47)); // ~12 samples @ 256 Hz
            let mut rng = rand::rngs::StdRng::from_entropy();

            loop {
                tokio::select! {
                    _ = rx.changed() => {
                        if *rx.borrow() { break; }
                    }
                    _ = interval.tick() => {
                        let state = sim_state.lock().unwrap().clone();
                        let ev = pending_ev.lock().unwrap().take();

                        let (a_amp, b_amp, th_amp) = match state.as_str() {
                            "focus" => (8.0, 26.0, 7.0),
                            "drowsy" => (10.0, 6.0, 28.0),
                            _ => (28.0, 8.0, 9.0),
                        };

                        let mut eeg_chunks: Vec<(&'static str, Vec<f64>)> = Vec::with_capacity(4);
                        for (c_idx, &ch) in EEG_CHANNELS.iter().enumerate() {
                            let phase = c_idx as f64 * 0.28;
                            let mut chunk = Vec::with_capacity(12);
                            for k in 0..12 {
                                let t = t_eeg + k as f64 / EEG_SAMPLE_RATE;
                                let mut v = a_amp * (2.0 * PI * 10.2 * t + phase).sin()
                                    + b_amp * (2.0 * PI * 20.5 * t + phase * 1.3).sin()
                                    + th_amp * (2.0 * PI * 6.0 * t + phase * 0.7).sin()
                                    + rng.gen_range(-4.0..4.0);
                                if ev.as_deref() == Some("blink") && (ch == "AF7" || ch == "AF8") && (3..=8).contains(&k) {
                                    v += 280.0;
                                }
                                if ev.as_deref() == Some("jaw") && (ch == "TP9" || ch == "TP10") {
                                    v += 75.0 * (2.0 * PI * 42.0 * t).sin();
                                }
                                chunk.push(v);
                            }
                            eeg_chunks.push((ch, chunk));
                        }
                        t_eeg += 12.0 / EEG_SAMPLE_RATE;

                        // 3 PPG samples per tick (~64 Hz)
                        let mut ppg_chunk = Vec::with_capacity(3);
                        for k in 0..3 {
                            let t = t_ppg + k as f64 / PPG_SAMPLE_RATE;
                            let beat = (t * 1.13).fract(); // ~68 BPM
                            let pulse = (-((beat - 0.18) / 0.06).powi(2)).exp()
                                + 0.35 * (-((beat - 0.36) / 0.09).powi(2)).exp();
                            ppg_chunk.push(50000.0 + 1800.0 * pulse + rng.gen_range(-25.0..25.0));
                        }
                        t_ppg += 3.0 / PPG_SAMPLE_RATE;

                        {
                            let mut d = dsp.lock().unwrap();
                            let mut rec = recorder.lock().unwrap();
                            for (ch, chunk) in &eeg_chunks {
                                d.push_eeg(ch, chunk);
                                rec.write_eeg(ch, chunk);
                            }
                            d.push_ppg(&ppg_chunk);
                            d.push_accel(&[(-0.02, 0.01, 0.99)]);
                            d.push_gyro(&[(0.0, 0.0, 0.0)]);
                            d.battery_pct = Some(89.0);
                        }
                    }
                }
            }
        });
    }

    pub async fn connect_ble(
        &self,
        address: String,
        name: String,
        dsp: Arc<Mutex<SignalProcessor>>,
        recorder: Arc<Mutex<SessionRecorder>>,
    ) -> Result<(), String> {
        self.disconnect();
        dsp.lock().unwrap().reset();

        let manager = Manager::new().await.map_err(|e| format!("BLE manager: {e}"))?;
        let adapters = manager.adapters().await.map_err(|e| e.to_string())?;
        let adapter = adapters
            .into_iter()
            .next()
            .ok_or_else(|| "No Bluetooth LE adapter found".to_string())?;

        // Find matching peripheral (scan briefly if cache is empty)
        let mut target = None;
        for _attempt in 0..2 {
            let list = adapter.peripherals().await.map_err(|e| e.to_string())?;
            for p in list {
                if let Ok(Some(props)) = p.properties().await {
                    if props.address.to_string().eq_ignore_ascii_case(&address) {
                        target = Some(p);
                        break;
                    }
                }
            }
            if target.is_some() {
                break;
            }
            let _ = adapter.start_scan(ScanFilter::default()).await;
            tokio::time::sleep(Duration::from_secs(3)).await;
            let _ = adapter.stop_scan().await;
        }

        let peripheral = target.ok_or_else(|| format!("Muse device {address} not found"))?;
        peripheral
            .connect()
            .await
            .map_err(|e| format!("BLE connect failed: {e}"))?;
        peripheral
            .discover_services()
            .await
            .map_err(|e| format!("GATT discover failed: {e}"))?;

        let chars = peripheral.characteristics();
        let ctrl = chars
            .iter()
            .find(|c| c.uuid == CONTROL_CHAR_UUID)
            .cloned()
            .ok_or_else(|| "Muse control characteristic not found".to_string())?;

        let sub_uuids = [
            EEG_TP9_UUID,
            EEG_AF7_UUID,
            EEG_AF8_UUID,
            EEG_TP10_UUID,
            PPG_IR_UUID,
            ACCEL_CHAR_UUID,
            GYRO_CHAR_UUID,
            TELEMETRY_CHAR_UUID,
        ];
        let mut has_ppg = false;
        for u in sub_uuids {
            if let Some(c) = chars.iter().find(|c| c.uuid == u) {
                if peripheral.subscribe(c).await.is_ok() && u == PPG_IR_UUID {
                    has_ppg = true;
                }
            }
        }

        // Send halt -> preset (p50 for Muse 2/S, p21 fallback for Muse 2016) -> resume
        let preset = if has_ppg { "p50" } else { "p21" };
        for cmd in ["h", preset, "d"] {
            let _ = peripheral
                .write(&ctrl, &encode_command(cmd), WriteType::WithoutResponse)
                .await;
            tokio::time::sleep(Duration::from_millis(60)).await;
        }

        {
            let mut st = self.status.lock().unwrap();
            st.connected = true;
            st.mode = "ble".into();
            st.device_name = if name.is_empty() { "Muse 2".into() } else { name };
            st.device_address = address;
        }

        let (tx, mut rx) = watch::channel(false);
        *self.stop_tx.lock().unwrap() = Some(tx);

        let status_arc = self.status.clone();
        tokio::spawn(async move {
            let mut notif_stream = match peripheral.notifications().await {
                Ok(s) => s,
                Err(_) => return,
            };
            let mut keep_alive = tokio::time::interval(Duration::from_secs(2));
            let mut last_packet = Instant::now();

            loop {
                tokio::select! {
                    _ = rx.changed() => {
                        if *rx.borrow() { break; }
                    }
                    _ = keep_alive.tick() => {
                        let _ = peripheral.write(&ctrl, &encode_command("k"), WriteType::WithoutResponse).await;
                        if last_packet.elapsed() > Duration::from_millis(3500) {
                            let _ = peripheral.write(&ctrl, &encode_command("d"), WriteType::WithoutResponse).await;
                            last_packet = Instant::now();
                        }
                    }
                    maybe_n = notif_stream.next() => {
                        let Some(n) = maybe_n else { break; };
                        last_packet = Instant::now();
                        if let Some(ch) = eeg_channel_for_uuid(n.uuid) {
                            if let Some((_idx, samples)) = decode_eeg_packet(&n.value) {
                                dsp.lock().unwrap().push_eeg(ch, &samples);
                                recorder.lock().unwrap().write_eeg(ch, &samples);
                            }
                        } else if n.uuid == PPG_IR_UUID {
                            if let Some((_idx, samples)) = decode_ppg_packet(&n.value) {
                                dsp.lock().unwrap().push_ppg(&samples);
                            }
                        } else if n.uuid == ACCEL_CHAR_UUID {
                            if let Some((_idx, samples)) = decode_imu_packet(&n.value, ACCEL_SCALE_G) {
                                dsp.lock().unwrap().push_accel(&samples);
                            }
                        } else if n.uuid == GYRO_CHAR_UUID {
                            if let Some((_idx, samples)) = decode_imu_packet(&n.value, GYRO_SCALE_DPS) {
                                dsp.lock().unwrap().push_gyro(&samples);
                            }
                        } else if n.uuid == TELEMETRY_CHAR_UUID {
                            if let Some(bat) = decode_telemetry_battery(&n.value) {
                                dsp.lock().unwrap().battery_pct = Some((bat * 10.0).round() / 10.0);
                            }
                        }
                    }
                }
            }
            let _ = peripheral.write(&ctrl, &encode_command("h"), WriteType::WithoutResponse).await;
            let _ = peripheral.disconnect().await;
            let mut st = status_arc.lock().unwrap();
            if st.mode == "ble" {
                st.connected = false;
                st.mode = "disconnected".into();
                st.device_name = "Disconnected".into();
            }
        });

        Ok(())
    }

    pub fn start_replay(
        &self,
        csv_path: PathBuf,
        speed: f64,
        dsp: Arc<Mutex<SignalProcessor>>,
    ) -> Result<(), String> {
        let file = File::open(&csv_path).map_err(|e| format!("Cannot open CSV: {e}"))?;
        let mut rows: Vec<[f64; 4]> = Vec::new();
        for line in BufReader::new(file).lines().skip(1).flatten() {
            let parts: Vec<&str> = line.split(',').collect();
            if parts.len() >= 5 {
                if let (Ok(tp9), Ok(af7), Ok(af8), Ok(tp10)) = (
                    parts[1].trim().parse::<f64>(),
                    parts[2].trim().parse::<f64>(),
                    parts[3].trim().parse::<f64>(),
                    parts[4].trim().parse::<f64>(),
                ) {
                    rows.push([tp9, af7, af8, tp10]);
                }
            }
        }
        if rows.is_empty() {
            return Err("CSV file contains no EEG samples".into());
        }

        self.disconnect();
        dsp.lock().unwrap().reset();
        let fname = csv_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("replay.csv")
            .to_string();
        {
            let mut st = self.status.lock().unwrap();
            st.connected = true;
            st.mode = "replay".into();
            st.device_name = format!("Replay: {fname}");
            st.device_address = fname;
        }

        let (tx, mut rx) = watch::channel(false);
        *self.stop_tx.lock().unwrap() = Some(tx);

        let tick_ms = ((12.0 / EEG_SAMPLE_RATE / speed.clamp(0.25, 4.0)) * 1000.0).max(8.0) as u64;
        tokio::spawn(async move {
            let mut idx = 0usize;
            let mut interval = tokio::time::interval(Duration::from_millis(tick_ms));
            loop {
                tokio::select! {
                    _ = rx.changed() => {
                        if *rx.borrow() { break; }
                    }
                    _ = interval.tick() => {
                        let mut ch_bufs: [Vec<f64>; 4] = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
                        for _ in 0..12 {
                            let row = rows[idx];
                            for c in 0..4 { ch_bufs[c].push(row[c]); }
                            idx = (idx + 1) % rows.len();
                        }
                        let mut d = dsp.lock().unwrap();
                        for c in 0..4 {
                            d.push_eeg(EEG_CHANNELS[c], &ch_bufs[c]);
                        }
                    }
                }
            }
        });

        Ok(())
    }
}
