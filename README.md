<p align="center">
  <img src="docs/banner.svg" alt="Brain Museum Studio" width="100%"/>
</p>

<p align="center">
  <a href="https://github.com/petebiggam357/brain-museum-studio/releases"><img src="https://img.shields.io/badge/release-v0.1.7--beta-2dd4bf?style=for-the-badge" alt="Release v0.1.7-beta"/></a>
  <a href="https://petebiggam357.github.io/brain-museum-studio/"><img src="https://img.shields.io/badge/demo-Web%20BLE%20Live-bf5af2?style=for-the-badge" alt="Live Web BLE Demo"/></a>
  <a href="https://github.com/petebiggam357/brain-museum-studio/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/petebiggam357/brain-museum-studio/ci.yml?branch=main&style=for-the-badge&label=CI" alt="CI"/></a>
  <a href="https://github.com/petebiggam357/brain-museum-studio/releases/latest"><img src="https://img.shields.io/badge/platform-Rust%20AppImage%20%7C%20macOS%20%7C%20Win%20%7C%20PyQt6-5e5ce6?style=for-the-badge" alt="Platforms"/></a>
  <a href="#-testing--contributing"><img src="https://img.shields.io/badge/tests-19%20pytest%20%2B%208%20cargo-30d158?style=for-the-badge" alt="Tests"/></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-30d158?style=for-the-badge" alt="MIT License"/></a>
</p>

<p align="center">
  <strong>Native Linux &amp; cross-platform Muse 2 / Muse S neurotech studio — Nocturnal 2.5D Sanctuary cover on arrival, neuroscientist depth underneath.</strong><br/>
  Nocturnal 2.5D Parallax Cover • Native WebView Desktop Window • Low-Poly 3D Fox Forest • AI-Guided Neuro-Training &amp; PDF Reports • Closed-Loop AI Coach • Antigravity MCP &amp; CLI • Clinical EDF+
</p>

<p align="center">
  <a href="#-live-screenshots">Screenshots</a> •
  <a href="#-how-brain-museum-studio-compares">Comparison</a> •
  <a href="#-download-standalone-app-no-python-needed">Download</a> •
  <a href="#-quick-start-from-source">Quick Start</a> •
  <a href="#-studio-modules-at-a-glance">Modules</a> •
  <a href="#-osc-lsl--hardware-compatibility">OSC &amp; Hardware</a> •
  <a href="#-troubleshooting--faq">FAQ</a> •
  <a href="#-road-to-v100">Roadmap</a>
</p>

---

## 📸 Live Screenshots

> Every module works **out of the box** with a real **Muse 2 / Muse S / Muse 2016** headband *or* the built-in **Simulator & CSV Replay** engine.

| **2.5D Parallax Sanctuary Cover (`v0.1.7-beta`)** | **Live Monitor (256 Hz EEG · Artifact Gate · FFT · PPG HRV)** |
| :---: | :---: |
| ![2.5D Parallax Sanctuary Cover](docs/screenshots/cover_parallax.png) | ![Live Monitor](docs/screenshots/monitor.png) |
| **3D Interactive Brain (Coherence Arcs · Spectrogram)** | **Upgraded 3D Fox Sanctuary (Aurora Sky · Creek · Click-to-Focus)** |
| ![3D Interactive Brain](docs/screenshots/brain3d.png) | ![Low-Poly 3D Fox Forest Sanctuary](docs/screenshots/fox_sanctuary.png) |
| **Brain Museum Arcade (6 Playable Mind-Controlled Games)** | **Matrix Neurofeedback Mode (Fullscreen · Optional Local Ollama)** |
| ![Brain Museum Arcade](docs/screenshots/games.png) | ![Matrix Neurofeedback Mode](docs/screenshots/matrix.png) |

---

## ⚡ How Brain Museum Studio Compares

Official Muse desktop SDK binaries only target Windows, macOS, iOS, and Android. **Brain Museum Studio** speaks raw Bluetooth LE directly (`bleak` / BlueZ on Linux, CoreBluetooth on macOS, WinRT on Windows, and browser-native Web Bluetooth) with a **pure-NumPy real-time DSP pipeline** and its own **self-contained native desktop window**.

| Capability | Brain Museum Studio | Official Muse App | Mind Monitor | BlueMuse / Petal |
| :--- | :---: | :---: | :---: | :---: |
| **Native Linux Desktop (Ubuntu / Pop!_OS / Wayland)** | ✅ Native AppImage | ❌ Mobile only | ❌ Mobile only | ⚠️ Partial / Paid |
| **100% Free & Open Source (MIT)** | ✅ | ❌ | ❌ Paid app | ⚠️ Mixed |
| **Direct BLE (No Proprietary SDK Wrapper)** | ✅ | ❌ | ❌ | ✅ |
| **Zero-Install Browser Web BLE Demo** | ✅ | ❌ | ❌ | ❌ |
| **Pure-NumPy DSP + Real-Time Blink Artifact Gate** | ✅ | — | ✅ | ❌ |
| **3D Brain + 6 Mind Games + Binaural & Matrix Mode** | ✅ | ⚠️ Audio only | ❌ | ❌ |
| **Hybrid Mind Cursor, BCI Speller & Safe/Armed Triggers** | ✅ (`Esc` kill switch) | ❌ | ❌ | ❌ |
| **OSC 1.0 UDP + Optional LSL + Web MIDI Out** | ✅ All 3 | ❌ | ⚠️ OSC only | ⚠️ LSL / OSC |
| **Built-In Simulator & CSV Session Replay** | ✅ | ❌ | ❌ | ❌ |

---

## 📦 Download Standalone App (No Python Needed)

Grab the latest pre-built native desktop app from [**GitHub Releases**](https://github.com/petebiggam357/brain-museum-studio/releases) — launches in its **own self-contained desktop window** with the Brain Museum Studio icon (pass `--browser` if you prefer a browser tab):

| Platform | Package | How to Run |
| :--- | :--- | :--- |
| **Linux (x64 Tiny Rust AppImage ⚡ ~8 MB)** | `BrainMuseumStudio-Rust-x86_64.AppImage` | `chmod +x BrainMuseumStudio-Rust-x86_64.AppImage && ./BrainMuseumStudio-Rust-x86_64.AppImage` *(self-contained native WebKitGTK window — zero browser needed; pass `--browser` if desired)* |
| **Linux (x64 Native Rust ⚡ ~8 MB)** | `brain-museum-studio-rust-linux-x64.tar.gz` | Extract & run `./brain-museum-studio` *(self-contained native window, instant <0.2s launch!)* |
| **macOS (Apple Silicon Native Rust ⚡)** | `brain-museum-studio-rust-macos-arm64.tar.gz` | Extract & run `./brain-museum-studio` *(native WKWebView window)* |
| **Windows (x64 Native Rust ⚡)** | `brain-museum-studio-rust-windows-x64.zip` | Extract & run `brain-museum-studio.exe` *(native WebView2 window)* |
| **Linux (x64 AppImage)** | `BrainMuseumStudio-x86_64.AppImage` | `chmod +x BrainMuseumStudio-x86_64.AppImage && ./BrainMuseumStudio-x86_64.AppImage` |
| **Linux (x64 Archive)** | `brain-museum-studio-linux-x64.tar.gz` | Extract & run `./brain-museum-studio` |
| **macOS (Apple Silicon)** | `brain-museum-studio-macos-arm64.tar.gz` | Extract & open `brain-museum-studio.app` |
| **Windows (x64)** | `brain-museum-studio-windows-x64.zip` | Extract & run `brain-museum-studio.exe` |
| **Python Package** | `.whl` / `.tar.gz` | `pip install brain_museum_studio-*.whl` |
| **Browser (No Install)** | [**GitHub Pages Web BLE Demo**](https://petebiggam357.github.io/brain-museum-studio/) | Open in Chrome / Brave / Edge / Android → click **Web BLE** |

> 💡 **Linux Desktop Integration:** On Linux, click **Add to Menu** in the top bar to install the Brain Museum Studio launcher & icon straight into your Applications menu (and get subtle in-app notifications whenever a new release ships).

---

## 🏗️ System Architecture

```mermaid
flowchart LR
    M["Muse 2 / Muse S / 2016 (BLE)"] -->|256Hz EEG · 64Hz PPG · 52Hz IMU| DEV["MuseDeviceManager"]
    SIM["Simulator & CSV Replay"] -->|Synthetic or Recorded Streams| DEV
    DEV --> DSP["SignalProcessor (Pure-NumPy Biquad Notch + Bandpass + Artifact Gate + FFT + HRV)"]
    DSP --> LAB["Neuro Lab (Calibration · Hybrid Cursor · Speller)"]
    DSP --> ML["Personal ML (24-Feature Gaussian Classifier)"]
    DSP --> BCI["BCI Trigger Engine (Safe/Armed)"]
    DSP --> REC["Session Recorder (CSV + JSON)"]
    DSP --> BRIDGE["OSC 1.0 UDP & Optional LSL Bridge"]
    LAB & ML & BCI --> WS["FastAPI + 20 FPS WebSocket Server"]
    WS --> UI["Native Desktop / HiDPI Web Studio (9 Interactive Modules)"]
```

---

## 🎛️ Studio Modules at a Glance

| Module | Highlights |
| :--- | :--- |
| **1. Live Monitor** | 256 Hz 4-ch EEG (`TP9`, `AF7`, `AF8`, `TP10`), **Notch 60/50 Hz**, **1–45 Hz Bandpass**, **Blink/EMG Artifact Gate**, Focus/Calm rings, 5-band FFT, 64 Hz PPG **BPM + HRV (RMSSD ms) + Coherence %**, CSV/JSON Recorder & **`▶ Replay`**. |
| **2. 3D Interactive Brain** | 60 FPS offline 360° dual-hemisphere cortex, live **Neural Coherence Arcs**, **Frontal Alpha Asymmetry (`AF8 − AF7`)**, scrolling **1–45 Hz Spectrogram Heatmap**, and **Neuro-Pomodoro Deep Work** timer. |
| **3. Neuro Lab & `Train` (3D Fox Sanctuary)** | **Low-Poly 3D Fox Forest Sanctuary** (guide a polygon fox & activate 5 glowing shrines with your mind), **5 AI-Guided Neuro-Training Programs** (*Calm & Stress Relief*, *Mood Uplift / FAA*, *Executive Function / TBR*, *Deep Rest*, *Creative Flow*) with 65–75% auto-shaping & multi-week history, plus 4-Step Calibration Wizard, Hybrid Mind Cursor, & BCI Speller. |
| **4. Brain Museum Arcade** | **6 playable mind-controlled games** with HiDPI graphics, Web Audio SFX & keyboard fallbacks: *Neuro Runner*, *Alpha Zen Garden*, *Blink Breakout*, *Focus Flight*, *Synapse Invaders*, and *Theta Memory Pulse*. |
| **5. Zen, Matrix & Sleep Lab** | **Multi-Stage Stereo Binaural Journeys**, biofeedback weather & chimes, 6 fullscreen Zen scenes, **Fullscreen Matrix Neurofeedback Mode** (optional local Ollama), plus an experimental 30s-epoch **Nap & Sleep Hypnogram** with **Smart Gentle Wake**. |
| **6. Studio+ & AI Neuro-Coach** | **Closed-Loop Adaptive AI Neuro-Coach** (5 goal protocols + Custom Researcher Prompt, Auto Ollama → Offline Heuristic / OpenAI-Compat, deterministic safety clamps, Audit CSV export), **Antigravity MCP Plugin & `ctl` CLI**, **Neuro-Synth + Web MIDI Out**, Smart Home webhooks, 2-Headband Co-Meditation, & 1200×630 PNG Report Card. |
| **7. BCI, OSC / LSL & ML Lab** | Safe/Armed gesture rules, **OSC 1.0 UDP Out + External Headset OSC Input** (`:5001` for OpenBCI/Emotiv/LSL-to-OSC), optional **LSL Outlet**, 1-click **Clinical EDF+ Export** (MNE-Python / EEGLAB), and a **24-Feature Personal ML Classifier**. |

<details>
<summary><strong>🎮 Keyboard Shortcuts, Safety Guardrails & Optional Local Ollama Setup</strong></summary>

- **Emergency OS Kill Switch:** Press **`Esc`** (or click **`STOP OS (Esc)`** in the header) at any time to immediately disarm OS Mouse, OS Typing, and BCI Triggers.
- **Arcade Keyboard Fallbacks:** `Space` = Jump / Flap / Fire · `Shift` = Focus Boost · `←` / `→` = Steer · `1–4` = Memory Pulse quadrants.
- **Optional Local Ollama for Matrix Mode:** Install [Ollama](https://ollama.com/) locally (`ollama pull llama3.2:1b` or `qwen2.5:1.5b`), start `ollama serve` on `127.0.0.1:11434`, and toggle **Local Ollama** in the Matrix Neurofeedback card for adaptive EN/ES/JA mindfulness cues (gracefully falls back to built-in cues when offline).

</details>

<details>
<summary><strong>🔌 Key REST & WebSocket Endpoints (Local API on <code>127.0.0.1:8765</code>)</strong></summary>

| Endpoint | Method | Purpose |
| :--- | :---: | :--- |
| `/ws` | `WS` | 20 FPS live telemetry stream (EEG, PPG, bands, coherence, IMU, gestures, ML, Lab) |
| `/api/status` | `GET` | Full snapshot of device, filters, BCI, OSC/LSL, ML, profiles, and Neuro Lab |
| `/api/connect/sim` / `/api/connect/ble` | `POST` | Start built-in Simulator or connect to a scanned Muse headband |
| `/api/filters` | `POST` | Configure `notch_hz` (`60`/`50`/`null`), `bandpass`, and `artifact_rejection` |
| `/api/matrix/narrate` | `POST` | Generate adaptive Matrix cue (EN/ES/JA, optional local Ollama) |
| `/api/system/info` · `check-update` · `install-desktop` | `GET/POST` | Platform metadata, GitHub release check, and 1-click Linux `.desktop` install |

</details>

---

## 🚀 Quick Start (From Source)

### Prerequisites
- **Python 3.10+** (tested on Python 3.12 on Ubuntu / Pop!_OS 24.04)
- **Bluetooth LE** enabled (`bluetoothctl power on` on Linux)

### Install & Run
```bash
git clone https://github.com/petebiggam357/brain-museum-studio.git
cd brain-museum-studio

python3 -m venv .venv
.venv/bin/pip install -e .
./run.sh
```

Open **http://127.0.0.1:8765** in Chrome, Firefox, or Brave:
1. Click **Sim** to preview live waveforms, 3D Brain, Neuro Lab, Games, and Meditation immediately.
2. Power on your **Muse 2 / Muse S**, click **Scan**, select your headband, and click **Connect** (saved automatically per profile!).

---

## 📡 OSC, LSL & Hardware Compatibility

### OSC 1.0 Addresses (`127.0.0.1:5000`)

| OSC Address | Arguments | Description |
| :--- | :--- | :--- |
| `/muse/eeg` | `float TP9, AF7, AF8, TP10` | Latest filtered EEG (µV) |
| `/muse/elements/{band}_relative` | `float 0.0..1.0` | `delta`, `theta`, `alpha`, `beta`, `gamma` |
| `/muse/metrics/focus`, `/calm` | `float 0.0..1.0` | Normalized cognitive indices |
| `/muse/ppg/bpm`, `/hrv_rmssd`, `/coherence` | `float` | Optical heart rate, HRV RMSSD (ms), coherence |
| `/muse/acc`, `/muse/gyro` | `float x, y, z` | IMU acceleration (g) & gyro (deg/s) |
| `/muse/elements/{gesture}` | `int 1` | `blink`, `double_blink`, `jaw_clench`, `head_tilt_left/right` |
| `/muse/ml/state` | `string label, float conf` | Live Personal ML state prediction |

### Hardware Compatibility

| Headband | EEG (256 Hz) | PPG / HRV (64 Hz) | Accel & Gyro (52 Hz) | Notes |
| :--- | :---: | :---: | :---: | :--- |
| **Muse 2 (MU-03)** | ✅ | ✅ | ✅ | Full support (`p50` preset) |
| **Muse S (Gen 1/2)** | ✅ | ✅ | ✅ | Full support (`p50` preset) |
| **Muse 2016 (MU-02)** | ✅ | — | ✅ | Auto-falls back to `p21` EEG-only preset |

---

## ❓ Troubleshooting & FAQ

<details>
<summary><strong>Muse 2 / Muse S isn't showing up in Scan</strong></summary>

Bluetooth LE only allows one active host connection at a time. Make sure the official Muse phone app is closed (or Bluetooth is toggled off on your phone), confirm `bluetoothctl power on` on Linux, and ensure the headband's white LED is pulsing in pairing mode.

</details>

<details>
<summary><strong>Enabling Real OS Mouse & Typing on Linux Wayland / COSMIC</strong></summary>

Everything inside the studio works out of the box. If you want to arm **OS Mouse** or **OS Type** on Wayland (Pop!_OS COSMIC / GNOME / KDE), install `ydotool` and `ydotoold`:
```bash
sudo apt install ydotool ydotoold
```
For BCI media triggers (`Play/Pause`, `Next`), install `playerctl` (`sudo apt install playerctl`).

</details>

<details>
<summary><strong>Noisy waveforms or Focus ring jumping when I blink</strong></summary>

Tuck hair behind your ears, gently moisten the forehead band, wait 3–5 seconds for the IIR bandpass filter to settle, and keep **Notch 60/50 Hz**, **1–45 Hz**, and **Artifact Gate** enabled in the Monitor header.

</details>

---

## 🗺️ Road to `v1.0.0`

- [x] `v0.0.x-alpha` — Native BLE driver, Pure-NumPy DSP, 3D Brain, 6 Arcade Games, Zen Sanctuary, Studio+, LSL/OSC, Personal ML
- [x] `v0.1.0-beta` — CPU throttling, zombie-free subprocess reaping, cross-platform AppImage/macOS/Windows builds
- [x] `v0.1.1-beta` — Blink/EMG Artifact Gate, Matrix Neurofeedback Mode, Browser Web BLE streaming, Update Checker & Linux App Menu installer
- [x] `v0.1.2-beta` — Full Native Rust Core Backend (`btleplug` + `rustfft` + `axum` + `rust-embed`, 7.4 MB single binary, <0.2s startup)
- [x] `v0.1.3-beta` — Closed-Loop AI Neuro-Coach, Antigravity Plugin + MCP Server + `ctl` CLI, Clinical EDF+ Export, Adaptive Flow & Sleep Lab, External OSC Input & Cross-Platform Rust Releases
- [x] `v0.1.4-beta` — AI-Guided Neuro-Training Programs (Calm/Stress, Mood Uplift FAA, Executive Function TBR, Deep Rest, Creative Flow) + Low-Poly 3D Fox Forest Sanctuary
- [x] `v0.1.5-beta` — Guided vs. Pro Onboarding, Upgraded 3D Fox Sanctuary (Aurora/Creek/Bridge/Click-to-Focus), Longitudinal Analytics & Printable PDF Report, + Tiny ~8 MB Rust AppImage
- [x] `v0.1.6-beta` — True Self-Contained Native Desktop Window (`tao` + `wry`: WebKitGTK / WKWebView / WebView2, zero external browser required)
- [ ] `v0.1.7-beta` — SQLite session analytics store & multi-headset BLE drivers
- [ ] `v1.0.0` — Production release with signed installers, expanded multi-headset drivers, and full documentation site

---

## 📁 Project Structure

```text
brain-museum-studio/
├── docs/
│   ├── banner.svg                # Hero README banner
│   └── screenshots/              # Live studio screenshots
├── antigravity-plugin/           # Antigravity Plugin + stdio MCP server + neuro-coach skill
├── rust-backend/                 # Native Rust single-binary backend (~8 MB, <0.2s launch)
│   ├── Cargo.toml
│   └── src/
│       ├── protocol.rs · dsp.rs · device.rs · bridge.rs · edf.rs · analytics.rs
│       ├── ai_coach.rs · trainer.rs · ml.rs · bci.rs · neuro_lab.rs · profiles.rs · recorder.rs
│       └── server.rs · main.rs   # Axum + rust-embed + `ctl` CLI
├── packaging/                    # .desktop, SVG, PNG, ICO desktop assets
├── muse2_studio/
│   ├── protocol.py · dsp.py · device.py · bridge.py · edf.py · analytics.py
│   ├── ai_coach.py · trainer.py · neuro_lab.py · profiles.py · bci.py · ml.py · recorder.py
│   ├── server.py                 # FastAPI REST + 20 FPS WebSocket server
│   ├── cli.py                    # Native desktop window (pywebview) & CLI entrypoint
│   └── static/                   # Apple + Google inspired HiDPI web studio
│       ├── index.html · style.css · manifest.json · icon.png
│       ├── app.js · brain3d.js · game.js · games_extra.js
│       ├── meditation.js · matrix.js · web_ble.js · fox_world.js
│       └── studio_extras.js · studio_plus.js · ai_coach.js · trainer.js · onboarding.js · insights.js
├── tests/
│   ├── test_protocol_and_dsp.py  # 11 protocol, DSP, HRV, ML, BCI & Lab unit tests
│   └── test_api_e2e.py           # Artifact rejection & FastAPI E2E tests (13 total)
├── CHANGELOG.md · LICENSE · pyproject.toml · run.sh · build_local.sh
```

---

## 🧪 Testing & Contributing

```bash
# Python backend tests (13 tests)
PYTHONPATH=. .venv/bin/python -m pytest -v

# Rust backend tests & release build (4 tests -> 7.4 MB single binary)
cargo test --manifest-path rust-backend/Cargo.toml
cargo build --release --manifest-path rust-backend/Cargo.toml
```

Pull requests, bug reports, new mind-controlled games, headset decoders, and neurofeedback protocols are warmly welcomed! Open an issue or PR on [GitHub](https://github.com/petebiggam357/brain-museum-studio).

---

## 📄 License & Disclaimer

Released under the [**MIT License**](LICENSE).

Brain Museum Studio is an experimental **brain-computer interface, neurofeedback exploration, and creative tooling** project. It is **not** a medical device and is not intended to diagnose, treat, cure, or prevent any medical condition.
