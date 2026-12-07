//! Axum REST API + 20 FPS WebSocket Server + Embedded HiDPI Frontend (`rust-embed`).

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, State};
use axum::http::{header, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use rust_embed::Embed;
use serde::Deserialize;
use tokio::sync::broadcast;

use crate::ai_coach::{call_llm_provider, AdaptiveAction, AiCoachEngine, TelemetrySample};
use crate::analytics::{build_overview, render_printable_report_html};
use crate::bci::{BciEngine, BciRule};
use crate::bridge::{decode_osc_eeg_packet, OscBridge};
use crate::device::MuseDeviceManager;
use crate::dsp::{DetectedEvent, SignalProcessor};
use crate::edf::csv_file_to_edf_bytes;
use crate::ml::PersonalStateClassifier;
use crate::neuro_lab::NeuroLabEngine;
use crate::profiles::ProfileManager;
use crate::protocol::EEG_CHANNELS;
use crate::recorder::SessionRecorder;
use crate::trainer::{CheckIn, NeuroTrainerEngine};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Embed)]
#[folder = "../muse2_studio/static/"]
struct StaticAssets;

pub struct AppState {
    pub dsp: Arc<Mutex<SignalProcessor>>,
    pub device: Arc<MuseDeviceManager>,
    pub recorder: Arc<Mutex<SessionRecorder>>,
    pub osc: Arc<Mutex<OscBridge>>,
    pub bci: Arc<Mutex<BciEngine>>,
    pub ml: Arc<Mutex<PersonalStateClassifier>>,
    pub profiles: Arc<Mutex<ProfileManager>>,
    pub lab: Arc<Mutex<NeuroLabEngine>>,
    pub ai_coach: Arc<Mutex<AiCoachEngine>>,
    pub trainer: Arc<Mutex<NeuroTrainerEngine>>,
    pub osc_input_stop: Mutex<Option<tokio::sync::watch::Sender<bool>>>,
    pub osc_input_state: Arc<Mutex<(bool, u16, u64)>>,
    pub ws_tx: broadcast::Sender<String>,
}

impl AppState {
    pub fn new(data_root: PathBuf) -> Arc<Self> {
        let profiles = ProfileManager::new(data_root.join("config/profiles.json"));
        let active = profiles.active();
        let mut lab = NeuroLabEngine::new();
        lab.focus_baseline = active.focus_baseline;
        lab.calm_baseline = active.calm_baseline;
        lab.focus_threshold = active.focus_threshold;
        lab.calibrated = active.calibrated;

        let (ws_tx, _) = broadcast::channel(64);
        Arc::new(Self {
            dsp: Arc::new(Mutex::new(SignalProcessor::new())),
            device: Arc::new(MuseDeviceManager::new()),
            recorder: Arc::new(Mutex::new(SessionRecorder::new(data_root.join("recordings")))),
            osc: Arc::new(Mutex::new(OscBridge::new())),
            bci: Arc::new(Mutex::new(BciEngine::new(data_root.join("config/bci_rules.json")))),
            ml: Arc::new(Mutex::new(PersonalStateClassifier::new(data_root.join("models")))),
            profiles: Arc::new(Mutex::new(profiles)),
            lab: Arc::new(Mutex::new(lab)),
            ai_coach: Arc::new(Mutex::new(AiCoachEngine::new())),
            trainer: Arc::new(Mutex::new(NeuroTrainerEngine::new(data_root.join("config/training_history.json")))),
            osc_input_stop: Mutex::new(None),
            osc_input_state: Arc::new(Mutex::new((false, 5001, 0))),
            ws_tx,
        })
    }

    pub fn spawn_broadcaster(self: &Arc<Self>) {
        let state = self.clone();
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_millis(50)); // 20 FPS
            loop {
                interval.tick().await;
                let (mut frame, events, features, focus, calm, gyro) = {
                    let mut d = state.dsp.lock().unwrap();
                    let f = d.drain_frame();
                    let evs: Vec<DetectedEvent> = f
                        .get("events")
                        .and_then(|v| serde_json::from_value(v.clone()).ok())
                        .unwrap_or_default();
                    let focus = f["metrics"]["focus"].as_f64().unwrap_or(0.0);
                    let calm = f["metrics"]["calm"].as_f64().unwrap_or(0.0);
                    (f, evs, d.latest_features.clone(), focus, calm, d.gyro)
                };

                let ml_pred = features
                    .as_deref()
                    .and_then(|f| state.ml.lock().unwrap().predict(f));
                if let Some(obj) = frame.as_object_mut() {
                    obj.insert("ml_prediction".into(), serde_json::json!(ml_pred));
                }

                let bci_fired = {
                    let mut osc = state.osc.lock().unwrap();
                    let mut bci = state.bci.lock().unwrap();
                    osc.broadcast_frame(&frame);
                    bci.process_events(&events, &mut osc)
                };

                let lab_state = state.lab.lock().unwrap().step(focus, calm, gyro);
                let lab_thr = lab_state["focus_threshold"].as_f64().unwrap_or(50.0);
                let in_zone = lab_state["in_zone"].as_bool().unwrap_or(false);
                let streak = lab_state["current_streak_sec"].as_f64().unwrap_or(0.0);

                // Push telemetry into rolling AI Coach window & check auto-step
                let ai_due = {
                    let mut ai = state.ai_coach.lock().unwrap();
                    ai.push_telemetry(
                        TelemetrySample {
                            focus,
                            calm,
                            delta: frame["bands"]["relative"]["delta"].as_f64().unwrap_or(0.0),
                            theta: frame["bands"]["relative"]["theta"].as_f64().unwrap_or(0.0),
                            alpha: frame["bands"]["relative"]["alpha"].as_f64().unwrap_or(0.0),
                            beta: frame["bands"]["relative"]["beta"].as_f64().unwrap_or(0.0),
                            gamma: frame["bands"]["relative"]["gamma"].as_f64().unwrap_or(0.0),
                            hrv_rmssd_ms: frame["metrics"]["hrv_rmssd_ms"].as_f64(),
                            hrv_coherence: frame["metrics"]["hrv_coherence"].as_f64(),
                            artifact_pct: frame["metrics"]["artifact_pct"].as_f64().unwrap_or(0.0),
                            in_zone,
                            streak_sec: streak,
                            ml_label: ml_pred.as_ref().map(|p| p.label.clone()).unwrap_or_default(),
                        },
                        lab_thr,
                    );
                    ai.is_auto_due()
                };
                if ai_due {
                    let st_clone = state.clone();
                    tokio::spawn(async move {
                        let _ = run_ai_step(&st_clone).await;
                    });
                }

                let ai_summary = {
                    let ai = state.ai_coach.lock().unwrap();
                    serde_json::json!({
                        "enabled": ai.config.enabled,
                        "goal": ai.config.goal,
                        "decision_seq": ai.decision_seq,
                        "latest_decision": ai.latest_decision,
                        "actuators": ai.actuators,
                    })
                };

                let dev_status = state.device.get_status();
                let rec_status = state.recorder.lock().unwrap().status();
                let osc_status = state.osc.lock().unwrap().status();

                let trainer_live = state.trainer.lock().unwrap().step(&frame);

                if let Some(obj) = frame.as_object_mut() {
                    obj.insert("device".into(), serde_json::json!(dev_status));
                    obj.insert("recording".into(), rec_status);
                    obj.insert("osc".into(), serde_json::json!(osc_status));
                    obj.insert("lsl".into(), serde_json::json!({"available": false, "enabled": false, "samples_pushed": 0}));
                    obj.insert("bci_fired".into(), serde_json::json!(bci_fired));
                    obj.insert("lab".into(), lab_state);
                    obj.insert("ai_coach".into(), ai_summary);
                    obj.insert("trainer".into(), trainer_live);
                }

                if state.ws_tx.receiver_count() > 0 {
                    if let Ok(payload) = serde_json::to_string(&frame) {
                        let _ = state.ws_tx.send(payload);
                    }
                }
            }
        });
    }
}

pub fn build_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/", get(serve_index))
        .route("/static/*path", get(serve_static))
        .route("/ws", get(ws_handler))
        // Core status & device
        .route("/api/status", get(api_status))
        .route("/api/scan", get(api_scan))
        .route("/api/connect/ble", post(api_connect_ble))
        .route("/api/connect/sim", post(api_connect_sim))
        .route("/api/disconnect", post(api_disconnect))
        .route("/api/sim/state", post(api_sim_state))
        .route("/api/sim/event", post(api_sim_event))
        // Filters, markers, recordings & replay
        .route("/api/filters", post(api_filters))
        .route("/api/marker", post(api_marker))
        .route("/api/record/start", post(api_record_start))
        .route("/api/record/stop", post(api_record_stop))
        .route("/api/recordings", get(api_recordings))
        .route("/api/recordings/:filename", get(api_recording_download))
        .route("/api/recordings/:filename/edf", get(api_recording_edf))
        .route("/api/replay/start", post(api_replay_start))
        // BCI
        .route("/api/bci/arm", post(api_bci_arm))
        .route("/api/bci/rules", post(api_bci_upsert))
        .route("/api/bci/rules/:id", delete(api_bci_delete))
        .route("/api/bci/rules/:id/test", post(api_bci_test))
        // OSC & LSL
        .route("/api/osc", post(api_osc))
        .route("/api/osc/input", post(api_osc_input))
        .route("/api/lsl", post(api_lsl))
        // Closed-Loop AI Coach & Antigravity Control
        .route("/api/ai/status", get(api_ai_status))
        .route("/api/ai/config", post(api_ai_config))
        .route("/api/ai/step", post(api_ai_step))
        .route("/api/ai/adjust", post(api_ai_adjust))
        .route("/api/ai/log.csv", get(api_ai_log_csv))
        // Structured Neuro-Training Programs
        .route("/api/trainer/status", get(api_trainer_status))
        .route("/api/trainer/start", post(api_trainer_start))
        .route("/api/trainer/stop", post(api_trainer_stop))
        .route("/api/trainer/pathway", post(api_trainer_pathway))
        .route("/api/trainer/post-checkin", post(api_trainer_post_checkin))
        .route("/api/trainer/history", get(api_trainer_history))
        // Longitudinal Analytics & Printable Report
        .route("/api/analytics/overview", get(api_analytics_overview))
        .route("/api/analytics/report.html", get(api_analytics_report))
        // Personal ML
        .route("/api/ml/collect", post(api_ml_collect))
        .route("/api/ml/train", post(api_ml_train))
        .route("/api/ml/clear", post(api_ml_clear))
        // Neuro Lab
        .route("/api/lab/calibrate", post(api_lab_calibrate))
        .route("/api/lab/config", post(api_lab_config))
        .route("/api/lab/recenter", post(api_lab_recenter))
        .route("/api/lab/click", post(api_lab_click))
        .route("/api/lab/type", post(api_lab_type))
        .route("/api/lab/emergency-stop", post(api_lab_emergency_stop))
        // Profiles (with Python-parity route aliases)
        .route("/api/profiles", get(api_profiles_get).post(api_profiles_create))
        .route("/api/profiles/create", post(api_profiles_create))
        .route("/api/profiles/select", post(api_profiles_select))
        .route("/api/profiles/calibration", post(api_profiles_calibration))
        .route("/api/profiles/calibrate", post(api_profiles_calibration))
        // Smart Home, Matrix Narrator & System
        .route("/api/home/webhook", post(api_home_webhook))
        .route("/api/matrix/narrate", post(api_matrix_narrate))
        .route("/api/system/info", get(api_system_info))
        .route("/api/system/install-desktop", post(api_system_install_desktop))
        .route("/api/system/check-update", get(api_system_check_update))
        .with_state(state)
}

async fn serve_index() -> Response {
    match StaticAssets::get("index.html") {
        Some(f) => Html(String::from_utf8_lossy(&f.data).to_string()).into_response(),
        None => (StatusCode::NOT_FOUND, "index.html missing").into_response(),
    }
}

async fn serve_static(Path(path): Path<String>) -> Response {
    let clean = path.trim_start_matches('/');
    match StaticAssets::get(clean) {
        Some(f) => {
            let mime = mime_guess::from_path(clean).first_or_octet_stream();
            ([(header::CONTENT_TYPE, mime.as_ref())], f.data).into_response()
        }
        None => (StatusCode::NOT_FOUND, "Not Found").into_response(),
    }
}

async fn ws_handler(ws: WebSocketUpgrade, State(state): State<Arc<AppState>>) -> Response {
    ws.on_upgrade(move |socket| handle_ws(socket, state))
}

async fn handle_ws(mut socket: WebSocket, state: Arc<AppState>) {
    let mut rx = state.ws_tx.subscribe();
    while let Ok(msg) = rx.recv().await {
        if socket.send(Message::Text(msg)).await.is_err() {
            break;
        }
    }
}

async fn api_status(State(st): State<Arc<AppState>>) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "version": VERSION,
        "engine": "rust",
        "device": st.device.get_status(),
        "filters": st.dsp.lock().unwrap().filter_config(),
        "recording": st.recorder.lock().unwrap().status(),
        "osc": st.osc.lock().unwrap().status(),
        "lsl": {"available": false, "enabled": false, "samples_pushed": 0},
        "bci": st.bci.lock().unwrap().status(),
        "ml": st.ml.lock().unwrap().status(),
        "lab": st.lab.lock().unwrap().state_json(0.0),
        "profiles": st.profiles.lock().unwrap().payload(),
        "ai_coach": st.ai_coach.lock().unwrap().status_json(),
        "trainer": st.trainer.lock().unwrap().status_json(),
        "osc_input": {
            "enabled": st.osc_input_state.lock().unwrap().0,
            "port": st.osc_input_state.lock().unwrap().1,
            "packets_received": st.osc_input_state.lock().unwrap().2,
        }
    }))
}

async fn api_scan() -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let devices = MuseDeviceManager::scan_ble(4)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(serde_json::json!({ "devices": devices })))
}

#[derive(Deserialize)]
struct ConnectBleReq {
    address: String,
    #[serde(default = "default_muse_name")]
    name: String,
}
fn default_muse_name() -> String {
    "Muse 2".into()
}

async fn api_connect_ble(
    State(st): State<Arc<AppState>>,
    Json(req): Json<ConnectBleReq>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    st.device
        .connect_ble(req.address.clone(), req.name.clone(), st.dsp.clone(), st.recorder.clone())
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    st.profiles
        .lock()
        .unwrap()
        .update_active_device(req.address, req.name);
    Ok(Json(serde_json::json!({ "ok": true, "device": st.device.get_status() })))
}

#[derive(Deserialize)]
struct SimStateReq {
    #[serde(default = "default_calm")]
    state: String,
}
fn default_calm() -> String {
    "calm".into()
}

async fn api_connect_sim(
    State(st): State<Arc<AppState>>,
    Json(req): Json<SimStateReq>,
) -> Json<serde_json::Value> {
    st.device
        .start_simulator(st.dsp.clone(), st.recorder.clone(), req.state);
    Json(serde_json::json!({ "ok": true, "device": st.device.get_status() }))
}

async fn api_disconnect(State(st): State<Arc<AppState>>) -> Json<serde_json::Value> {
    st.device.disconnect();
    let _ = st.recorder.lock().unwrap().stop();
    Json(serde_json::json!({ "ok": true }))
}

async fn api_sim_state(
    State(st): State<Arc<AppState>>,
    Json(req): Json<SimStateReq>,
) -> Json<serde_json::Value> {
    st.device.set_sim_state(req.state);
    Json(serde_json::json!({ "ok": true }))
}

#[derive(Deserialize)]
struct SimEventReq {
    kind: String,
}

async fn api_sim_event(
    State(st): State<Arc<AppState>>,
    Json(req): Json<SimEventReq>,
) -> Json<serde_json::Value> {
    st.device.inject_sim_event(req.kind);
    Json(serde_json::json!({ "ok": true }))
}

#[derive(Deserialize)]
struct FilterReq {
    notch_hz: Option<f64>,
    #[serde(default)]
    set_notch: bool,
    bandpass: Option<bool>,
    artifact_rejection: Option<bool>,
}

async fn api_filters(
    State(st): State<Arc<AppState>>,
    Json(req): Json<FilterReq>,
) -> Json<serde_json::Value> {
    let mut d = st.dsp.lock().unwrap();
    d.configure_filters(req.notch_hz, req.set_notch, req.bandpass, req.artifact_rejection);
    Json(serde_json::json!({ "filters": d.filter_config() }))
}

#[derive(Deserialize)]
struct MarkerReq {
    label: String,
}

async fn api_marker(
    State(st): State<Arc<AppState>>,
    Json(req): Json<MarkerReq>,
) -> Json<serde_json::Value> {
    let ev = st.dsp.lock().unwrap().push_marker(req.label);
    Json(serde_json::json!({ "marker": ev }))
}

#[derive(Deserialize)]
struct RecordStartReq {
    #[serde(default = "default_rec")]
    label: String,
}
fn default_rec() -> String {
    "brain_session".into()
}

async fn api_record_start(
    State(st): State<Arc<AppState>>,
    Json(req): Json<RecordStartReq>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let status = st
        .recorder
        .lock()
        .unwrap()
        .start(&req.label)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(status))
}

async fn api_record_stop(State(st): State<Arc<AppState>>) -> Json<serde_json::Value> {
    Json(st.recorder.lock().unwrap().stop())
}

async fn api_recordings(State(st): State<Arc<AppState>>) -> Json<serde_json::Value> {
    Json(serde_json::json!({ "recordings": st.recorder.lock().unwrap().list() }))
}

async fn api_recording_download(
    State(st): State<Arc<AppState>>,
    Path(filename): Path<String>,
) -> Response {
    let safe_name = PathBuf::from(&filename)
        .file_name()
        .map(|s| s.to_os_string())
        .unwrap_or_default();
    let full = st.recorder.lock().unwrap().dir.join(safe_name);
    match std::fs::read(&full) {
        Ok(bytes) => {
            let mime = mime_guess::from_path(&full).first_or_octet_stream();
            ([(header::CONTENT_TYPE, mime.as_ref())], bytes).into_response()
        }
        Err(_) => (StatusCode::NOT_FOUND, "Recording not found").into_response(),
    }
}

#[derive(Deserialize)]
struct ReplayReq {
    filename: String,
    #[serde(default = "default_speed")]
    speed: f64,
}
fn default_speed() -> f64 {
    1.0
}

async fn api_replay_start(
    State(st): State<Arc<AppState>>,
    Json(req): Json<ReplayReq>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let safe = PathBuf::from(&req.filename)
        .file_name()
        .map(|s| s.to_os_string())
        .unwrap_or_default();
    let full = st.recorder.lock().unwrap().dir.join(safe);
    st.device
        .start_replay(full, req.speed, st.dsp.clone())
        .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    Ok(Json(serde_json::json!({ "ok": true, "device": st.device.get_status() })))
}

#[derive(Deserialize)]
struct ArmReq {
    armed: bool,
}

async fn api_bci_arm(
    State(st): State<Arc<AppState>>,
    Json(req): Json<ArmReq>,
) -> Json<serde_json::Value> {
    let mut bci = st.bci.lock().unwrap();
    bci.armed = req.armed;
    Json(bci.status())
}

#[derive(Deserialize)]
struct BciRuleReq {
    #[serde(default)]
    id: String,
    trigger: String,
    action_type: String,
    #[serde(default)]
    target: String,
    #[serde(default = "default_cd")]
    cooldown_sec: f64,
    #[serde(default = "default_true")]
    enabled: bool,
}
fn default_cd() -> f64 {
    1.5
}
fn default_true() -> bool {
    true
}

async fn api_bci_upsert(
    State(st): State<Arc<AppState>>,
    Json(req): Json<BciRuleReq>,
) -> Json<serde_json::Value> {
    let mut bci = st.bci.lock().unwrap();
    bci.upsert_rule(BciRule {
        id: req.id,
        trigger: req.trigger,
        action_type: req.action_type,
        target: req.target,
        cooldown_sec: req.cooldown_sec,
        enabled: req.enabled,
    });
    Json(bci.status())
}

async fn api_bci_delete(
    State(st): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Json<serde_json::Value> {
    let mut bci = st.bci.lock().unwrap();
    bci.delete_rule(&id);
    Json(bci.status())
}

async fn api_bci_test(
    State(st): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let mut bci = st.bci.lock().unwrap();
    let rule = bci
        .rules
        .iter()
        .find(|r| r.id == id)
        .cloned()
        .ok_or_else(|| (StatusCode::NOT_FOUND, "Rule not found".to_string()))?;
    let mut osc = st.osc.lock().unwrap();
    let entry = bci.execute_rule(&rule, &mut osc, true);
    Ok(Json(serde_json::json!(entry)))
}

#[derive(Deserialize)]
struct OscReq {
    host: String,
    port: u16,
    enabled: bool,
}

async fn api_osc(
    State(st): State<Arc<AppState>>,
    Json(req): Json<OscReq>,
) -> Json<serde_json::Value> {
    let mut osc = st.osc.lock().unwrap();
    osc.configure(req.host, req.port, req.enabled);
    Json(serde_json::json!(osc.status()))
}

async fn api_lsl() -> Json<serde_json::Value> {
    Json(serde_json::json!({"available": false, "enabled": false, "samples_pushed": 0}))
}

#[derive(Deserialize)]
struct MlCollectReq {
    label: String,
}

async fn api_ml_collect(
    State(st): State<Arc<AppState>>,
    Json(req): Json<MlCollectReq>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let feats = st
        .dsp
        .lock()
        .unwrap()
        .latest_features
        .clone()
        .ok_or_else(|| (StatusCode::BAD_REQUEST, "Wait 2 seconds for live EEG features first".to_string()))?;
    let mut ml = st.ml.lock().unwrap();
    ml.add_sample(&req.label, feats);
    Ok(Json(serde_json::json!(ml.status())))
}

async fn api_ml_train(
    State(st): State<Arc<AppState>>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let res = st
        .ml
        .lock()
        .unwrap()
        .train()
        .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    Ok(Json(serde_json::json!(res)))
}

async fn api_ml_clear(State(st): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let mut ml = st.ml.lock().unwrap();
    ml.clear();
    Json(serde_json::json!(ml.status()))
}

#[derive(Deserialize)]
struct LabCalReq {
    #[serde(default = "default_cal_dur")]
    duration_sec: f64,
}
fn default_cal_dur() -> f64 {
    10.0
}

async fn api_lab_calibrate(
    State(st): State<Arc<AppState>>,
    Json(req): Json<LabCalReq>,
) -> Json<serde_json::Value> {
    let mut lab = st.lab.lock().unwrap();
    lab.start_calibration(req.duration_sec);
    Json(lab.state_json(0.0))
}

#[derive(Deserialize)]
struct LabConfigReq {
    focus_threshold: Option<f64>,
    cursor_enabled: Option<bool>,
    focus_clutch: Option<bool>,
    invert_y: Option<bool>,
    cursor_sensitivity: Option<f64>,
    os_mouse_armed: Option<bool>,
    os_keyboard_armed: Option<bool>,
}

async fn api_lab_config(
    State(st): State<Arc<AppState>>,
    Json(req): Json<LabConfigReq>,
) -> Json<serde_json::Value> {
    let mut lab = st.lab.lock().unwrap();
    if let Some(v) = req.focus_threshold { lab.focus_threshold = v; }
    if let Some(v) = req.cursor_enabled { lab.cursor_enabled = v; }
    if let Some(v) = req.focus_clutch { lab.focus_clutch = v; }
    if let Some(v) = req.invert_y { lab.invert_y = v; }
    if let Some(v) = req.cursor_sensitivity { lab.cursor_sensitivity = v; }
    if let Some(v) = req.os_mouse_armed { lab.os_mouse_armed = v; }
    if let Some(v) = req.os_keyboard_armed { lab.os_keyboard_armed = v; }
    Json(lab.state_json(0.0))
}

async fn api_lab_recenter(State(st): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let mut lab = st.lab.lock().unwrap();
    lab.recenter_cursor();
    Json(lab.state_json(0.0))
}

async fn api_lab_click(State(st): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let mut lab = st.lab.lock().unwrap();
    lab.click();
    Json(lab.state_json(0.0))
}

#[derive(Deserialize)]
struct LabTypeReq {
    text: String,
}

async fn api_lab_type(
    State(st): State<Arc<AppState>>,
    Json(req): Json<LabTypeReq>,
) -> Json<serde_json::Value> {
    let mut lab = st.lab.lock().unwrap();
    lab.type_text(&req.text);
    Json(lab.state_json(0.0))
}

async fn api_lab_emergency_stop(State(st): State<Arc<AppState>>) -> Json<serde_json::Value> {
    st.lab.lock().unwrap().emergency_disarm();
    st.bci.lock().unwrap().armed = false;
    Json(serde_json::json!({ "ok": true, "lab": st.lab.lock().unwrap().state_json(0.0) }))
}

async fn api_profiles_get(State(st): State<Arc<AppState>>) -> Json<serde_json::Value> {
    Json(st.profiles.lock().unwrap().payload())
}

#[derive(Deserialize)]
struct ProfileCreateReq {
    name: String,
}

async fn api_profiles_create(
    State(st): State<Arc<AppState>>,
    Json(req): Json<ProfileCreateReq>,
) -> Json<serde_json::Value> {
    let mut pm = st.profiles.lock().unwrap();
    pm.create(&req.name);
    Json(pm.payload())
}

#[derive(Deserialize)]
struct ProfileSelectReq {
    #[serde(alias = "profile_id")]
    id: String,
}

async fn api_profiles_select(
    State(st): State<Arc<AppState>>,
    Json(req): Json<ProfileSelectReq>,
) -> Json<serde_json::Value> {
    let mut pm = st.profiles.lock().unwrap();
    if let Some(p) = pm.select(&req.id) {
        let mut lab = st.lab.lock().unwrap();
        lab.focus_baseline = p.focus_baseline;
        lab.calm_baseline = p.calm_baseline;
        lab.focus_threshold = p.focus_threshold;
        lab.calibrated = p.calibrated;
    }
    Json(pm.payload())
}

#[derive(Deserialize)]
struct ProfileCalReq {
    focus_baseline: f64,
    calm_baseline: f64,
    focus_threshold: f64,
}

async fn api_profiles_calibration(
    State(st): State<Arc<AppState>>,
    Json(req): Json<ProfileCalReq>,
) -> Json<serde_json::Value> {
    let mut pm = st.profiles.lock().unwrap();
    pm.update_active_calibration(req.focus_baseline, req.calm_baseline, req.focus_threshold);
    let mut lab = st.lab.lock().unwrap();
    lab.focus_baseline = req.focus_baseline;
    lab.calm_baseline = req.calm_baseline;
    lab.focus_threshold = req.focus_threshold;
    lab.calibrated = true;
    Json(pm.payload())
}

#[derive(Deserialize)]
struct HomeWebhookReq {
    url: String,
    #[serde(default)]
    payload: serde_json::Value,
}

async fn api_home_webhook(Json(req): Json<HomeWebhookReq>) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    if !req.url.starts_with("http://") && !req.url.starts_with("https://") {
        return Err((StatusCode::BAD_REQUEST, "Webhook URL must start with http:// or https://".into()));
    }
    let resp = reqwest::Client::new()
        .post(&req.url)
        .json(&req.payload)
        .timeout(Duration::from_secs(4))
        .send()
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("Webhook failed: {e}")))?;
    Ok(Json(serde_json::json!({ "ok": resp.status().is_success(), "status": resp.status().as_u16() })))
}

#[derive(Deserialize)]
struct MatrixNarrateReq {
    #[serde(default)]
    focus: f64,
    #[serde(default)]
    calm: f64,
    #[serde(default)]
    alpha: f64,
    #[serde(default)]
    theta: f64,
    #[serde(default = "default_en")]
    language: String,
    #[serde(default)]
    use_ollama: bool,
    #[serde(default = "default_ollama_model")]
    model: String,
}
fn default_en() -> String { "en".into() }
fn default_ollama_model() -> String { "llama3.2:1b".into() }

async fn api_matrix_narrate(Json(req): Json<MatrixNarrateReq>) -> Json<serde_json::Value> {
    let lang = req.language.to_lowercase();
    if req.use_ollama {
        let prompt = format!(
            "You are a calm neurofeedback guide. User EEG: Focus={:.0}%, Calm={:.0}%, Alpha={:.0}%, Theta={:.0}%. Reply with ONE short 12-word mindfulness cue in language '{}'. No quotes.",
            req.focus, req.calm, req.alpha, req.theta, lang
        );
        if let Ok(resp) = reqwest::Client::new()
            .post("http://127.0.0.1:11434/api/generate")
            .json(&serde_json::json!({"model": req.model, "prompt": prompt, "stream": false}))
            .timeout(Duration::from_secs(3))
            .send()
            .await
        {
            if let Ok(val) = resp.json::<serde_json::Value>().await {
                if let Some(txt) = val.get("response").and_then(|v| v.as_str()) {
                    let clean = txt.trim().trim_matches('"');
                    if !clean.is_empty() {
                        return Json(serde_json::json!({"cue": clean, "source": "ollama"}));
                    }
                }
            }
        }
    }

    let cues: &[&str] = match lang.as_str() {
        "es" => &[
            "Respira lento — observa cómo el código se aquieta en calma.",
            "Siente el espacio silencioso entre pensamientos al subir tu ritmo Alfa.",
            "Atención serena aclara la señal; relaja la mandíbula y los hombros.",
        ],
        "ja" => &[
            "ゆっくり呼吸して、流れるコードの静けさを感じましょう。",
            "アルファ波が高まるにつれ、思考の合間の静寂に気づきます。",
            "肩と顎の力を抜き、穏やかな集中を保ちましょう。",
        ],
        _ => &[
            "Slow your breath — watch the falling code settle into stillness.",
            "Notice the quiet space between thoughts as Alpha waves rise.",
            "Steady attention sharpens the signal; release tension in your jaw.",
        ],
    };
    let idx = ((req.calm + req.focus) as usize) % cues.len();
    Json(serde_json::json!({"cue": cues[idx], "source": "builtin"}))
}

async fn api_system_info() -> Json<serde_json::Value> {
    let desktop_installed = dirs::home_dir()
        .map(|h| h.join(".local/share/applications/brain-museum-studio.desktop").exists())
        .unwrap_or(false);
    Json(serde_json::json!({
        "version": VERSION,
        "engine": "rust",
        "is_linux": cfg!(target_os = "linux"),
        "desktop_installed": desktop_installed,
    }))
}

async fn api_system_install_desktop() -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    if !cfg!(target_os = "linux") {
        return Err((StatusCode::BAD_REQUEST, "Desktop menu installer is Linux-only".into()));
    }
    let home = dirs::home_dir().ok_or_else(|| (StatusCode::INTERNAL_SERVER_ERROR, "No HOME".into()))?;
    let apps_dir = home.join(".local/share/applications");
    let icons_dir = home.join(".local/share/icons/hicolor/256x256/apps");
    let _ = std::fs::create_dir_all(&apps_dir);
    let _ = std::fs::create_dir_all(&icons_dir);

    let icon_dst = icons_dir.join("brain-museum-studio.png");
    if let Some(icon) = StaticAssets::get("icon.png") {
        let _ = std::fs::write(&icon_dst, icon.data);
    }
    let exec_target = std::env::var("APPIMAGE").unwrap_or_else(|_| {
        std::env::current_exe()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|_| "brain-museum-studio".into())
    });
    let desktop = format!(
        "[Desktop Entry]\nType=Application\nName=Brain Museum Studio\nComment=Muse 2 / Muse S EEG Neurotech Studio\nExec=\"{exec_target}\"\nIcon={}\nCategories=Science;Education;Utility;\nTerminal=false\nStartupNotify=true\n",
        icon_dst.display()
    );
    let path = apps_dir.join("brain-museum-studio.desktop");
    std::fs::write(&path, desktop).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(serde_json::json!({ "ok": true, "path": path.display().to_string() })))
}

fn ver_tuple(v: &str) -> Vec<u32> {
    v.trim_start_matches('v')
        .split('-')
        .next()
        .unwrap_or("")
        .split('.')
        .map(|p| p.parse::<u32>().unwrap_or(0))
        .collect()
}

async fn api_system_check_update() -> Json<serde_json::Value> {
    let url = "https://api.github.com/repos/petebiggam357/brain-museum-studio/releases?per_page=1";
    if let Ok(resp) = reqwest::Client::new()
        .get(url)
        .header("User-Agent", format!("BrainMuseumStudio/{VERSION}"))
        .timeout(Duration::from_secs(3))
        .send()
        .await
    {
        if let Ok(items) = resp.json::<Vec<serde_json::Value>>().await {
            if let Some(first) = items.first() {
                let latest_tag = first.get("tag_name").and_then(|v| v.as_str()).unwrap_or("");
                let is_newer = !latest_tag.is_empty() && ver_tuple(latest_tag) > ver_tuple(VERSION);
                return Json(serde_json::json!({
                    "current": VERSION,
                    "latest_tag": latest_tag,
                    "update_available": is_newer,
                    "release_url": first.get("html_url").and_then(|v| v.as_str()).unwrap_or("https://github.com/petebiggam357/brain-museum-studio/releases"),
                }));
            }
        }
    }
    Json(serde_json::json!({
        "current": VERSION,
        "latest_tag": "",
        "update_available": false,
        "release_url": "",
    }))
}

async fn run_ai_step(st: &Arc<AppState>) -> serde_json::Value {
    let (cfg, actuators, summary) = {
        let ai = st.ai_coach.lock().unwrap();
        (ai.config.clone(), ai.actuators.clone(), ai.summarize_window())
    };
    let llm_res = call_llm_provider(&cfg, &actuators, &summary).await;
    let dec = {
        let mut ai = st.ai_coach.lock().unwrap();
        match llm_res {
            Some((act, src)) => ai.record_decision(summary, &act, src),
            None => {
                let heur = ai.heuristic_decide(&summary);
                ai.record_decision(summary, &heur, "builtin")
            }
        }
    };
    if let Some(thr) = dec.action.lab_focus_threshold {
        st.lab.lock().unwrap().focus_threshold = thr;
    }
    serde_json::json!(dec)
}

async fn api_ai_status(State(st): State<Arc<AppState>>) -> Json<serde_json::Value> {
    Json(st.ai_coach.lock().unwrap().status_json())
}

#[derive(Deserialize)]
struct AiConfigReq {
    enabled: Option<bool>,
    goal: Option<String>,
    custom_goal: Option<String>,
    provider: Option<String>,
    model: Option<String>,
    base_url: Option<String>,
    api_key: Option<String>,
    interval_sec: Option<f64>,
    allow_binaural: Option<bool>,
    allow_breath: Option<bool>,
    allow_lab_threshold: Option<bool>,
    allow_matrix: Option<bool>,
    allow_game: Option<bool>,
}

async fn api_ai_config(
    State(st): State<Arc<AppState>>,
    Json(req): Json<AiConfigReq>,
) -> Json<serde_json::Value> {
    let mut ai = st.ai_coach.lock().unwrap();
    if let Some(v) = req.enabled { ai.config.enabled = v; }
    if let Some(v) = req.goal { ai.config.goal = v; }
    if let Some(v) = req.custom_goal { ai.config.custom_goal = v; }
    if let Some(v) = req.provider { ai.config.provider = v; }
    if let Some(v) = req.model { ai.config.model = v; }
    if let Some(v) = req.base_url { ai.config.base_url = v; }
    if let Some(v) = req.api_key { ai.config.api_key = v; }
    if let Some(v) = req.interval_sec { ai.config.interval_sec = v.clamp(6.0, 60.0); }
    if let Some(v) = req.allow_binaural { ai.config.allow_binaural = v; }
    if let Some(v) = req.allow_breath { ai.config.allow_breath = v; }
    if let Some(v) = req.allow_lab_threshold { ai.config.allow_lab_threshold = v; }
    if let Some(v) = req.allow_matrix { ai.config.allow_matrix = v; }
    if let Some(v) = req.allow_game { ai.config.allow_game = v; }
    Json(ai.status_json())
}

async fn api_ai_step(State(st): State<Arc<AppState>>) -> Json<serde_json::Value> {
    Json(run_ai_step(&st).await)
}

#[derive(Deserialize)]
struct AiAdjustReq {
    #[serde(default = "default_mcp_src")]
    source: String,
    #[serde(flatten)]
    action: AdaptiveAction,
}
fn default_mcp_src() -> String { "antigravity_mcp".into() }

async fn api_ai_adjust(
    State(st): State<Arc<AppState>>,
    Json(req): Json<AiAdjustReq>,
) -> Json<serde_json::Value> {
    let dec = {
        let mut ai = st.ai_coach.lock().unwrap();
        let summary = ai.summarize_window();
        ai.record_decision(summary, &req.action, &req.source)
    };
    if let Some(thr) = dec.action.lab_focus_threshold {
        st.lab.lock().unwrap().focus_threshold = thr;
    }
    Json(serde_json::json!(dec))
}

async fn api_ai_log_csv(State(st): State<Arc<AppState>>) -> Response {
    let csv = st.ai_coach.lock().unwrap().export_audit_csv();
    (
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
            (header::CONTENT_DISPOSITION, "attachment; filename=\"brain_museum_ai_audit.csv\""),
        ],
        csv,
    )
        .into_response()
}

async fn api_recording_edf(
    State(st): State<Arc<AppState>>,
    Path(filename): Path<String>,
) -> Response {
    let safe_name = PathBuf::from(&filename)
        .file_name()
        .map(|s| s.to_os_string())
        .unwrap_or_default();
    let full = st.recorder.lock().unwrap().dir.join(safe_name);
    match csv_file_to_edf_bytes(&full) {
        Ok(bytes) => {
            let stem = full.file_stem().and_then(|s| s.to_str()).unwrap_or("recording");
            let disp = format!("attachment; filename=\"{stem}.edf\"");
            (
                [
                    (header::CONTENT_TYPE, "application/octet-stream".to_string()),
                    (header::CONTENT_DISPOSITION, disp),
                ],
                bytes,
            )
                .into_response()
        }
        Err(_) => (StatusCode::NOT_FOUND, "CSV recording not found").into_response(),
    }
}

#[derive(Deserialize)]
struct OscInputReq {
    enabled: bool,
    #[serde(default = "default_osc_in_port")]
    port: u16,
}
fn default_osc_in_port() -> u16 { 5001 }

async fn api_osc_input(
    State(st): State<Arc<AppState>>,
    Json(req): Json<OscInputReq>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    if let Some(tx) = st.osc_input_stop.lock().unwrap().take() {
        let _ = tx.send(true);
    }
    let port = req.port.clamp(1024, 65535);
    {
        let mut s = st.osc_input_state.lock().unwrap();
        s.0 = false;
        s.1 = port;
    }

    if req.enabled {
        let sock = tokio::net::UdpSocket::bind(("0.0.0.0", port))
            .await
            .map_err(|e| (StatusCode::BAD_REQUEST, format!("Cannot bind UDP {port}: {e}")))?;
        let (tx, mut rx) = tokio::sync::watch::channel(false);
        *st.osc_input_stop.lock().unwrap() = Some(tx);
        st.osc_input_state.lock().unwrap().0 = true;

        let dsp = st.dsp.clone();
        let rec = st.recorder.clone();
        let st_info = st.osc_input_state.clone();
        tokio::spawn(async move {
            let mut buf = [0u8; 2048];
            loop {
                tokio::select! {
                    _ = rx.changed() => {
                        if *rx.borrow() { break; }
                    }
                    res = sock.recv_from(&mut buf) => {
                        if let Ok((n, _)) = res {
                            if let Some(vals) = decode_osc_eeg_packet(&buf[..n]) {
                                st_info.lock().unwrap().2 += 1;
                                let mut d = dsp.lock().unwrap();
                                let mut r = rec.lock().unwrap();
                                for (i, ch) in EEG_CHANNELS.iter().enumerate() {
                                    d.push_eeg(ch, &[vals[i]]);
                                    r.write_eeg(ch, &[vals[i]]);
                                }
                            }
                        }
                    }
                }
            }
        });
    }

    let s = *st.osc_input_state.lock().unwrap();
    Ok(Json(serde_json::json!({
        "enabled": s.0,
        "port": s.1,
        "packets_received": s.2,
    })))
}

async fn api_trainer_status(State(st): State<Arc<AppState>>) -> Json<serde_json::Value> {
    Json(st.trainer.lock().unwrap().status_json())
}

#[derive(Deserialize)]
struct TrainerStartReq {
    #[serde(default = "default_prog_id")]
    program_id: String,
    #[serde(default = "default_prog_dur")]
    duration_min: f64,
    #[serde(default)]
    pre_checkin: CheckIn,
}
fn default_prog_id() -> String { "calm_stress_relief".into() }
fn default_prog_dur() -> f64 { 10.0 }

async fn api_trainer_start(
    State(st): State<Arc<AppState>>,
    Json(req): Json<TrainerStartReq>,
) -> Json<serde_json::Value> {
    Json(st.trainer.lock().unwrap().start(&req.program_id, req.duration_min, req.pre_checkin))
}

async fn api_trainer_stop(State(st): State<Arc<AppState>>) -> Json<serde_json::Value> {
    Json(st.trainer.lock().unwrap().stop())
}

async fn api_trainer_pathway(State(st): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let n = st.trainer.lock().unwrap().record_pathway();
    Json(serde_json::json!({ "pathways_activated": n }))
}

async fn api_trainer_post_checkin(
    State(st): State<Arc<AppState>>,
    Json(req): Json<CheckIn>,
) -> Json<serde_json::Value> {
    Json(st.trainer.lock().unwrap().save_post_checkin(req))
}

async fn api_trainer_history(State(st): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let tr = st.trainer.lock().unwrap();
    let start = tr.history.len().saturating_sub(50);
    Json(serde_json::json!({ "history": &tr.history[start..] }))
}

async fn api_analytics_overview(State(st): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let history = st.trainer.lock().unwrap().history.clone();
    let recs = st.recorder.lock().unwrap().list();
    let ov = build_overview(&history, &recs);
    Json(serde_json::json!(ov))
}

async fn api_analytics_report(State(st): State<Arc<AppState>>) -> Response {
    let history = st.trainer.lock().unwrap().history.clone();
    let recs = st.recorder.lock().unwrap().list();
    let ov = build_overview(&history, &recs);
    Html(render_printable_report_html(&ov)).into_response()
}
