//! Brain Museum Studio — Native Rust Standalone Entrypoint, Server & `ctl` CLI.

mod ai_coach;
mod analytics;
mod bci;
mod bridge;
mod device;
mod dsp;
mod edf;
mod ml;
mod neuro_lab;
mod profiles;
mod protocol;
mod recorder;
mod server;
mod trainer;

use std::net::TcpListener;
use std::path::PathBuf;
use std::process::Command;

use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "brain-museum-studio", version, about = "Native Rust Muse 2 / Muse S EEG & PPG Neurotech Studio")]
struct Cli {
    /// Host address to bind
    #[arg(long, default_value = "127.0.0.1")]
    host: String,

    /// Port to listen on (auto-increments if busy)
    #[arg(long, default_value_t = 8765)]
    port: u16,

    /// Open in system default browser instead of native desktop window
    #[arg(long)]
    browser: bool,

    /// Headless server mode (do not launch any window)
    #[arg(long)]
    headless: bool,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Control or inspect a running Brain Museum Studio instance over localhost HTTP
    Ctl {
        /// Base URL of the running studio
        #[arg(long, default_value = "http://127.0.0.1:8765")]
        url: String,
        #[command(subcommand)]
        action: CtlAction,
    },
}

#[derive(Subcommand, Debug)]
enum CtlAction {
    /// Print live JSON status & telemetry summary
    Status,
    /// Send a safety-clamped live neurofeedback adjustment
    Adjust {
        #[arg(long)]
        beat: Option<f64>,
        #[arg(long)]
        carrier: Option<f64>,
        #[arg(long)]
        breath: Option<String>,
        #[arg(long)]
        threshold: Option<f64>,
        #[arg(long)]
        matrix_protocol: Option<String>,
        #[arg(long)]
        matrix_glyphs: Option<String>,
        #[arg(long)]
        game_speed: Option<f64>,
        #[arg(long)]
        cue: Option<String>,
        #[arg(long)]
        reasoning: Option<String>,
    },
    /// Drop a timestamped experiment marker into the live stream & recording
    Marker { label: String },
}

fn find_free_port(host: &str, start: u16) -> u16 {
    for p in start..(start + 25) {
        if TcpListener::bind((host, p)).is_ok() {
            return p;
        }
    }
    0
}

fn open_system_browser(url: &str) {
    #[cfg(target_os = "linux")]
    let _ = Command::new("xdg-open").arg(url).spawn();
    #[cfg(target_os = "macos")]
    let _ = Command::new("open").arg(url).spawn();
    #[cfg(target_os = "windows")]
    let _ = Command::new("cmd").args(["/C", "start", url]).spawn();
}

async fn run_ctl(url: &str, action: CtlAction) {
    let base = url.trim_end_matches('/');
    let client = reqwest::Client::new();
    let res = match action {
        CtlAction::Status => client.get(format!("{base}/api/status")).send().await,
        CtlAction::Marker { label } => {
            client
                .post(format!("{base}/api/marker"))
                .json(&serde_json::json!({ "label": label }))
                .send()
                .await
        }
        CtlAction::Adjust {
            beat,
            carrier,
            breath,
            threshold,
            matrix_protocol,
            matrix_glyphs,
            game_speed,
            cue,
            reasoning,
        } => {
            let mut body = serde_json::Map::new();
            body.insert("source".into(), serde_json::json!("cli_ctl"));
            if let Some(v) = beat { body.insert("binaural_beat_hz".into(), serde_json::json!(v)); }
            if let Some(v) = carrier { body.insert("binaural_carrier_hz".into(), serde_json::json!(v)); }
            if let Some(v) = breath { body.insert("breath_pattern".into(), serde_json::json!(v)); }
            if let Some(v) = threshold { body.insert("lab_focus_threshold".into(), serde_json::json!(v)); }
            if let Some(v) = matrix_protocol { body.insert("matrix_protocol".into(), serde_json::json!(v)); }
            if let Some(v) = matrix_glyphs { body.insert("matrix_glyphs".into(), serde_json::json!(v)); }
            if let Some(v) = game_speed { body.insert("game_speed_scale".into(), serde_json::json!(v)); }
            if let Some(v) = cue { body.insert("cue".into(), serde_json::json!(v)); }
            if let Some(v) = reasoning { body.insert("reasoning".into(), serde_json::json!(v)); }
            client
                .post(format!("{base}/api/ai/adjust"))
                .json(&serde_json::Value::Object(body))
                .send()
                .await
        }
    };

    match res {
        Ok(resp) => match resp.text().await {
            Ok(txt) => println!("{txt}"),
            Err(e) => {
                eprintln!("Failed reading response: {e}");
                std::process::exit(1);
            }
        },
        Err(e) => {
            eprintln!("Cannot reach Brain Museum Studio at {base}: {e}");
            std::process::exit(1);
        }
    }
}

async fn run_backend_server(
    host: String,
    start_port: u16,
    ready_tx: Option<std::sync::mpsc::Sender<String>>,
    open_browser: bool,
) {
    let data_root = dirs::home_dir()
        .map(|h| h.join(".brain-museum-studio"))
        .unwrap_or_else(|| PathBuf::from("."));

    let state = server::AppState::new(data_root);
    state.spawn_broadcaster();
    let app = server::build_router(state);

    let port = find_free_port(&host, start_port);
    let bind_addr = format!("{host}:{port}");
    let listener = tokio::net::TcpListener::bind(&bind_addr)
        .await
        .expect("Failed to bind HTTP listener");
    let actual_port = listener.local_addr().unwrap().port();
    let url = format!("http://{host}:{actual_port}");

    println!("🧠 Brain Museum Studio (Rust v{}) listening on {url}", server::VERSION);

    if let Some(tx) = ready_tx {
        let _ = tx.send(url.clone());
    } else if open_browser {
        let u = url.clone();
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(250)).await;
            open_system_browser(&u);
        });
    }

    axum::serve(listener, app).await.expect("Server error");
}

fn run_native_window(url: &str) {
    #[cfg(target_os = "linux")]
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }

    use tao::dpi::LogicalSize;
    use tao::event::{Event, WindowEvent};
    use tao::event_loop::{ControlFlow, EventLoop};
    use tao::window::WindowBuilder;

    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("Brain Museum Studio")
        .with_inner_size(LogicalSize::new(1400.0, 900.0))
        .with_min_inner_size(LogicalSize::new(960.0, 640.0))
        .with_resizable(true)
        .build(&event_loop)
        .expect("Failed to create native window");

    let builder = wry::WebViewBuilder::new()
        .with_url(url)
        .with_background_color((8, 9, 12, 255));

    #[cfg(target_os = "linux")]
    let webview = {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        let vbox = window.default_vbox().expect("GTK default vbox missing");
        builder.build_gtk(vbox).expect("Failed to create native WebKitGTK view")
    };

    #[cfg(not(target_os = "linux"))]
    let webview = builder.build(&window).expect("Failed to create native WebView");

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        let _ = &webview;
        if let Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            ..
        } = event
        {
            *control_flow = ControlFlow::Exit;
        }
    });
}

fn main() {
    let cli = Cli::parse();

    if let Some(Commands::Ctl { url, action }) = cli.command {
        let rt = tokio::runtime::Runtime::new().expect("Tokio runtime");
        rt.block_on(run_ctl(&url, action));
        return;
    }

    tracing_subscriber::fmt::init();

    if cli.headless || cli.browser {
        let rt = tokio::runtime::Runtime::new().expect("Tokio runtime");
        rt.block_on(run_backend_server(cli.host, cli.port, None, cli.browser));
        return;
    }

    // Default: start Axum + 20 FPS WebSocket server in background thread and run self-contained WebView on main thread
    let (tx, rx) = std::sync::mpsc::channel();
    let host = cli.host;
    let port = cli.port;
    std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().expect("Tokio runtime");
        rt.block_on(run_backend_server(host, port, Some(tx), false));
    });

    let url = rx.recv().expect("Server failed to start");
    run_native_window(&url);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    #[test]
    fn test_protocol_command_and_eeg_decode() {
        assert_eq!(protocol::encode_command("p50"), vec![4, b'p', b'5', b'0', b'\n']);
        let mut pkt = vec![0u8; 20];
        pkt[0] = 0;
        pkt[1] = 42;
        for i in (2..20).step_by(3) {
            pkt[i] = 0x80;
            pkt[i + 1] = 0x08;
            pkt[i + 2] = 0x00;
        }
        let (idx, samples) = protocol::decode_eeg_packet(&pkt).unwrap();
        assert_eq!(idx, 42);
        assert_eq!(samples.len(), 12);
        assert!(samples.iter().all(|v| v.abs() < 1e-6));
    }

    #[test]
    fn test_dsp_alpha_and_artifact_gate() {
        let mut sp = dsp::SignalProcessor::new();
        let mut spiked: Vec<f64> = (0..512)
            .map(|i| 25.0 * (2.0 * PI * 10.0 * (i as f64 / protocol::EEG_SAMPLE_RATE)).sin())
            .collect();
        for s in &mut spiked[100..115] {
            *s += 500.0;
        }
        for ch in protocol::EEG_CHANNELS {
            sp.push_eeg(ch, &spiked);
        }
        let frame = sp.drain_frame();
        let alpha = frame["bands"]["relative"]["alpha"].as_f64().unwrap();
        let art = frame["metrics"]["artifact_pct"].as_f64().unwrap();
        assert!(art > 0.0);
        assert!(alpha > 35.0, "Expected alpha > 35%, got {alpha}%");
    }

    #[test]
    fn test_osc_packet_encode_and_decode_eeg() {
        let pkt = bridge::encode_osc_message(
            "/muse/eeg",
            &[
                bridge::OscArg::Float(12.5),
                bridge::OscArg::Float(-8.25),
                bridge::OscArg::Float(4.0),
                bridge::OscArg::Float(19.0),
            ],
        );
        assert_eq!(pkt.len() % 4, 0);
        let decoded = bridge::decode_osc_eeg_packet(&pkt).unwrap();
        assert!((decoded[0] - 12.5).abs() < 1e-4);
        assert!((decoded[1] + 8.25).abs() < 1e-4);
    }

    #[test]
    fn test_personal_ml_train_and_predict() {
        let tmp = std::env::temp_dir().join("bms_rust_ml_test");
        let _ = std::fs::remove_dir_all(&tmp);
        let mut clf = ml::PersonalStateClassifier::new(tmp.clone());
        for i in 0..5 {
            let mut f = vec![10.0; 24];
            f[2] = 60.0 + i as f64;
            clf.add_sample("Calm", f);
            let mut g = vec![10.0; 24];
            g[3] = 65.0 + i as f64;
            clf.add_sample("Focus", g);
        }
        let st = clf.train().unwrap();
        assert!(st.trained);
        assert!(st.accuracy.unwrap() >= 0.8);
        let mut probe = vec![10.0; 24];
        probe[2] = 62.0;
        let pred = clf.predict(&probe).unwrap();
        assert_eq!(pred.label, "Calm");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_ai_coach_safety_clamps() {
        let cfg = ai_coach::AiCoachConfig::default();
        let cur = ai_coach::ActuatorState::default(); // beat=10.0, carrier=216, thr=50
        let wild = ai_coach::AdaptiveAction {
            binaural_beat_hz: Some(250.0),
            binaural_carrier_hz: Some(900.0),
            breath_pattern: Some("invalid_mode".into()),
            lab_focus_threshold: Some(99.0),
            game_speed_scale: Some(5.0),
            ..Default::default()
        };
        let clamped = ai_coach::clamp_action(&wild, &cur, &cfg);
        assert_eq!(clamped.binaural_beat_hz, Some(12.5)); // max +2.5 step
        assert_eq!(clamped.binaural_carrier_hz, Some(236.0)); // max +20 step
        assert_eq!(clamped.breath_pattern, None); // invalid rejected
        assert_eq!(clamped.lab_focus_threshold, Some(55.0)); // max +5 step
        assert_eq!(clamped.game_speed_scale, Some(1.30)); // clamped ceiling
    }

    #[test]
    fn test_edf_binary_header_and_size() {
        let rows = vec![[10.0, -5.0, 2.5, 15.0]; 300]; // 300 samples -> 2 records @ 256 Hz
        let bytes = edf::build_edf_bytes(&rows, "TestSession");
        let header_size = 256 + 4 * 256;
        let data_size = 2 * 4 * 256 * 2;
        assert_eq!(bytes.len(), header_size + data_size);
        assert_eq!(&bytes[0..8], b"0       ");
    }

    #[test]
    fn test_trainer_biomarker_scoring_and_history() {
        let tmp = std::env::temp_dir().join("bms_rust_trainer_test.json");
        let _ = std::fs::remove_file(&tmp);
        let mut tr = trainer::NeuroTrainerEngine::new(tmp.clone());
        tr.start("mood_uplift_faa", 1.0, trainer::CheckIn::default());
        assert_eq!(tr.phase, "baseline");
        let sample_frame = serde_json::json!({
            "metrics": { "faa": 0.25, "tbr": 0.9, "high_beta": 12.0, "focus": 65.0, "calm": 72.0, "hrv_coherence": 75.0, "artifact_pct": 0.0 },
            "bands": { "relative": { "alpha": 38.0, "theta": 20.0, "beta": 22.0, "delta": 14.0, "gamma": 6.0 } }
        });
        let live = tr.step(&sample_frame);
        assert!(live["live_score"].as_f64().unwrap() > 60.0);
        tr.record_pathway();
        tr.stop();
        assert_eq!(tr.phase, "complete");
        assert_eq!(tr.history.len(), 1);
        assert_eq!(tr.history[0].pathways_activated, 1);
        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn test_analytics_overview_and_report_html() {
        let entry = trainer::TrainingHistoryEntry {
            id: "train_1".into(),
            ts: 1700000000.0,
            program_id: "calm_stress_relief".into(),
            program_title: "Calm & Stress Relief".into(),
            duration_sec: 300.0,
            baseline_score: 50.0,
            session_avg_score: 62.0,
            delta_score: 12.0,
            reward_rate_pct: 71.0,
            pathways_activated: 3,
            pre_checkin: trainer::CheckIn { calm: 2, mood: 3, clarity: 3, note: String::new() },
            post_checkin: Some(trainer::CheckIn { calm: 4, mood: 4, clarity: 4, note: "Great".into() }),
            debrief: "Done".into(),
        };
        let ov = analytics::build_overview(&[entry], &[]);
        assert_eq!(ov.total_sessions, 1);
        assert_eq!(ov.total_pathways, 3);
        assert_eq!(ov.avg_calm_gain, Some(2.0));
        let html = analytics::render_printable_report_html(&ov);
        assert!(html.contains("Neuro-Training Progress Report"));
        assert!(html.contains("Calm &amp; Stress Relief"));
    }
}
