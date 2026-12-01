//! Neuro Lab: 10s Baseline Calibration, Hybrid Mind Cursor & Safe/Armed OS Input Bridge.

use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn now_sec() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

fn spawn_reaped(prog: &str, args: &[String]) -> bool {
    let prog = prog.to_string();
    let args = args.to_vec();
    match Command::new(&prog).args(&args).spawn() {
        Ok(mut child) => {
            std::thread::spawn(move || {
                let _ = child.wait();
            });
            true
        }
        Err(_) => false,
    }
}

fn has_bin(name: &str) -> bool {
    Command::new("which")
        .arg(name)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub struct NeuroLabEngine {
    pub focus_baseline: f64,
    pub calm_baseline: f64,
    pub focus_threshold: f64,
    pub calibrated: bool,

    calibrating: bool,
    cal_start_ts: f64,
    cal_dur_sec: f64,
    cal_focus_vals: Vec<f64>,
    cal_calm_vals: Vec<f64>,

    pub in_zone: bool,
    pub current_streak_sec: f64,
    pub best_streak_sec: f64,
    last_step_ts: f64,

    // Hybrid Mind Cursor
    pub cursor_enabled: bool,
    pub focus_clutch: bool,
    pub invert_y: bool,
    pub cursor_sensitivity: f64,
    pub cursor_x: f64,
    pub cursor_y: f64,
    pub yaw_dps: f64,
    pub pitch_dps: f64,
    pub clutch_active: bool,

    // OS Automation (Safe by default)
    pub os_mouse_armed: bool,
    pub os_keyboard_armed: bool,
    pub last_os_action: String,
    pub has_ydotool: bool,
    pub has_xdotool: bool,
    pub has_wtype: bool,
}

impl NeuroLabEngine {
    pub fn new() -> Self {
        Self {
            focus_baseline: 35.0,
            calm_baseline: 40.0,
            focus_threshold: 50.0,
            calibrated: false,
            calibrating: false,
            cal_start_ts: 0.0,
            cal_dur_sec: 10.0,
            cal_focus_vals: Vec::new(),
            cal_calm_vals: Vec::new(),
            in_zone: false,
            current_streak_sec: 0.0,
            best_streak_sec: 0.0,
            last_step_ts: now_sec(),
            cursor_enabled: false,
            focus_clutch: false,
            invert_y: false,
            cursor_sensitivity: 1.2,
            cursor_x: 0.5,
            cursor_y: 0.5,
            yaw_dps: 0.0,
            pitch_dps: 0.0,
            clutch_active: false,
            os_mouse_armed: false,
            os_keyboard_armed: false,
            last_os_action: "Sandbox ready".to_string(),
            has_ydotool: has_bin("ydotool"),
            has_xdotool: has_bin("xdotool"),
            has_wtype: has_bin("wtype"),
        }
    }

    pub fn start_calibration(&mut self, duration_sec: f64) {
        self.calibrating = true;
        self.cal_start_ts = now_sec();
        self.cal_dur_sec = duration_sec.clamp(3.0, 30.0);
        self.cal_focus_vals.clear();
        self.cal_calm_vals.clear();
    }

    pub fn recenter_cursor(&mut self) {
        self.cursor_x = 0.5;
        self.cursor_y = 0.5;
        self.last_os_action = "Cursor recentered".to_string();
    }

    pub fn emergency_disarm(&mut self) {
        self.os_mouse_armed = false;
        self.os_keyboard_armed = false;
        self.last_os_action = "EMERGENCY DISARM (SAFE)".to_string();
    }

    pub fn click(&mut self) {
        if self.os_mouse_armed {
            let ok = if self.has_ydotool {
                spawn_reaped("ydotool", &["click".into(), "0xC0".into()])
            } else if self.has_xdotool {
                spawn_reaped("xdotool", &["click".into(), "1".into()])
            } else {
                false
            };
            self.last_os_action = if ok { "OS Click fired".into() } else { "OS Click tool missing".into() };
        } else {
            self.last_os_action = "Sandbox click".into();
        }
    }

    pub fn type_text(&mut self, text: &str) {
        if !self.os_keyboard_armed || text.is_empty() {
            self.last_os_action = format!("Sandbox typed: {text}");
            return;
        }
        let ok = if self.has_ydotool {
            spawn_reaped("ydotool", &["type".into(), "--delay".into(), "0".into(), text.into()])
        } else if self.has_wtype {
            spawn_reaped("wtype", &[text.into()])
        } else if self.has_xdotool {
            spawn_reaped("xdotool", &["type".into(), text.into()])
        } else {
            false
        };
        self.last_os_action = if ok { format!("OS typed: {text}") } else { "OS Type tool missing".into() };
    }

    pub fn step(&mut self, focus: f64, calm: f64, gyro: (f64, f64, f64)) -> serde_json::Value {
        let now = now_sec();
        let dt = (now - self.last_step_ts).clamp(0.01, 0.25);
        self.last_step_ts = now;

        let mut cal_progress = 0.0;
        if self.calibrating {
            self.cal_focus_vals.push(focus);
            self.cal_calm_vals.push(calm);
            cal_progress = ((now - self.cal_start_ts) / self.cal_dur_sec).clamp(0.0, 1.0);
            if cal_progress >= 1.0 {
                self.calibrating = false;
                if !self.cal_focus_vals.is_empty() {
                    let fb = self.cal_focus_vals.iter().sum::<f64>() / self.cal_focus_vals.len() as f64;
                    let cb = self.cal_calm_vals.iter().sum::<f64>() / self.cal_calm_vals.len() as f64;
                    self.focus_baseline = (fb * 10.0).round() / 10.0;
                    self.calm_baseline = (cb * 10.0).round() / 10.0;
                    self.focus_threshold = (fb + 12.0).clamp(20.0, 82.0).round();
                    self.calibrated = true;
                }
            }
        }

        self.in_zone = focus >= self.focus_threshold;
        if self.in_zone {
            self.current_streak_sec = ((self.current_streak_sec + dt) * 10.0).round() / 10.0;
            if self.current_streak_sec > self.best_streak_sec {
                self.best_streak_sec = self.current_streak_sec;
            }
        } else {
            self.current_streak_sec = 0.0;
        }

        // Hybrid Mind Cursor with 8 deg/s anti-drift deadzone
        self.yaw_dps = gyro.2;
        self.pitch_dps = gyro.1;
        self.clutch_active = self.cursor_enabled && (!self.focus_clutch || self.in_zone);

        if self.clutch_active {
            let dz = 8.0;
            let yaw = if self.yaw_dps.abs() > dz { self.yaw_dps } else { 0.0 };
            let pitch = if self.pitch_dps.abs() > dz { self.pitch_dps } else { 0.0 };
            let sign_y = if self.invert_y { -1.0 } else { 1.0 };
            let dx = -yaw * dt * 0.0042 * self.cursor_sensitivity;
            let dy = pitch * sign_y * dt * 0.0042 * self.cursor_sensitivity;
            self.cursor_x = (self.cursor_x + dx).clamp(0.02, 0.98);
            self.cursor_y = (self.cursor_y + dy).clamp(0.02, 0.98);

            if self.os_mouse_armed && (dx.abs() > 0.0008 || dy.abs() > 0.0008) {
                let px = (dx * 1600.0).round() as i32;
                let py = (dy * 900.0).round() as i32;
                if px != 0 || py != 0 {
                    if self.has_ydotool {
                        spawn_reaped(
                            "ydotool",
                            &["mousemove".into(), "--".into(), px.to_string(), py.to_string()],
                        );
                    } else if self.has_xdotool {
                        spawn_reaped(
                            "xdotool",
                            &["mousemove_relative".into(), "--".into(), px.to_string(), py.to_string()],
                        );
                    }
                }
            }
        }

        self.state_json(cal_progress)
    }

    pub fn state_json(&self, cal_progress: f64) -> serde_json::Value {
        serde_json::json!({
            "focus_baseline": self.focus_baseline,
            "calm_baseline": self.calm_baseline,
            "focus_threshold": self.focus_threshold,
            "calibrated": self.calibrated,
            "calibrating": self.calibrating,
            "cal_progress": (cal_progress * 100.0).round() / 100.0,
            "in_zone": self.in_zone,
            "current_streak_sec": self.current_streak_sec,
            "best_streak_sec": self.best_streak_sec,
            "os_mouse_armed": self.os_mouse_armed,
            "os_keyboard_armed": self.os_keyboard_armed,
            "last_os_action": self.last_os_action,
            "env": if cfg!(target_os = "linux") { "Linux (Rust)" } else { "Desktop (Rust)" },
            "cursor": {
                "enabled": self.cursor_enabled,
                "focus_clutch": self.focus_clutch,
                "invert_y": self.invert_y,
                "sensitivity": self.cursor_sensitivity,
                "x": (self.cursor_x * 1000.0).round() / 1000.0,
                "y": (self.cursor_y * 1000.0).round() / 1000.0,
                "yaw_dps": (self.yaw_dps * 10.0).round() / 10.0,
                "pitch_dps": (self.pitch_dps * 10.0).round() / 10.0,
                "clutch_active": self.clutch_active,
            }
        })
    }
}
