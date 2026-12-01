<p align="center">
  <img src="docs/banner.svg" alt="Brain Museum Studio" width="100%"/>
</p>

<p align="center">
  <a href="https://github.com/petebiggam357/brain-museum-studio/releases"><img src="https://img.shields.io/badge/release-v0.1.1--beta-0a84ff?style=for-the-badge" alt="Release v0.1.1-beta"/></a>
  <a href="https://github.com/petebiggam357/brain-museum-studio/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/petebiggam357/brain-museum-studio/ci.yml?branch=main&style=for-the-badge&label=CI" alt="CI"/></a>
  <a href="https://github.com/petebiggam357/brain-museum-studio/releases/latest"><img src="https://img.shields.io/badge/platform-Linux%20AppImage%20%7C%20macOS%20%7C%20Windows-5e5ce6?style=for-the-badge" alt="Platforms"/></a>
  <a href="#hardware-compatibility"><img src="https://img.shields.io/badge/hardware-Muse%202%20%7C%20Muse%20S%20%7C%20Muse%202016-bf5af2?style=for-the-badge" alt="Hardware"/></a>
  <a href="#testing"><img src="https://img.shields.io/badge/pytest-13%20passed-30d158?style=for-the-badge" alt="Tests"/></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-30d158?style=for-the-badge" alt="MIT License"/></a>
</p>

<p align="center">
  <strong>Native Linux &amp; cross-platform Muse 2 / Muse S neurotech studio — direct Bluetooth LE with zero proprietary SDK wrapper.</strong><br/>
  256 Hz EEG &amp; PPG HRV • Artifact Gate • 3D Brain • Neuro Lab • 6 Mind Games • Binaural Zen &amp; Matrix Mode • Neuro-Synth + MIDI • Web BLE • OSC / LSL • Personal ML
</p>

---

## ✨ Why Brain Museum Studio?

Official Muse desktop SDK binaries only target Windows, macOS, iOS, and Android. **Brain Museum Studio** connects directly to **Muse 2**, **Muse S**, and **Muse 2016** headbands over native Bluetooth LE (`bleak` / BlueZ on Linux, CoreBluetooth on macOS, WinRT on Windows), runs a **pure-NumPy real-time DSP pipeline** (zero heavy SciPy boot overhead), and launches in its own **self-contained native desktop window** (`pywebview` + `PyQt6-WebEngine` / `WKWebView` / `WebView2`).

- **Zero-Friction Native Linux Support:** Connects natively on Ubuntu & Pop!_OS (including COSMIC Wayland), plus macOS & Windows.
- **Built-In Realistic Simulator & CSV Replay:** Explore every module, test BCI rules, train ML models, replay past sessions, or play all 6 games even without wearing a headset.
- **Safety-First Automation:** OS mouse, OS typing, Smart Home webhooks, and BCI triggers default to **SAFE (Dry-Run)** with an instant **`STOP OS (Esc)`** kill switch.

---

## 🏗️ System Architecture

```mermaid
flowchart LR
    M["Muse 2 / Muse S / 2016 (BLE)"] -->|256Hz EEG · 64Hz PPG · 52Hz IMU| DEV["MuseDeviceManager"]
    SIM["Simulator & CSV Replay"] -->|Synthetic or Recorded Streams| DEV
    DEV --> DSP["SignalProcessor (Pure-NumPy Biquad Notch + Bandpass + FFT + HRV + Coherence)"]
    DSP --> LAB["Neuro Lab (Calibration · Hybrid Cursor · Speller)"]
    DSP --> ML["Personal ML (24-Feature Gaussian Classifier)"]
    DSP --> BCI["BCI Trigger Engine (Safe/Armed)"]
    DSP --> REC["Session Recorder (CSV + JSON)"]
    DSP --> BRIDGE["OSC 1.0 UDP & Optional LSL Bridge"]
    LAB & ML & BCI --> WS["FastAPI + 20 FPS WebSocket Server"]
    WS --> UI["Native Desktop / HiDPI Web Studio (Monitor · 3D Brain · Neuro Lab · Games · Meditation · BCI · OSC · ML · Studio+)"]
```

---

## 🎛️ Studio Modules

### 1. Live Monitor & Session Recorder
- **Retina-Crisp 4-Channel EEG Oscilloscope:** `TP9`, `AF7`, `AF8`, and `TP10` at 256 Hz with live per-channel **RMS (µV)** and a 4-node **Electrode Fit** indicator.
- **Pure-NumPy Stateful IIR Filters & Artifact Gate:** Toggleable **Notch Filter** (`60 Hz` US / `50 Hz` EU / `Off`), **1–45 Hz Bandpass Filter**, and real-time **Artifact Gate** (soft-clamps transient `>130 µV` blink/jaw EMG spikes before FFT band-power computation while preserving gesture detection).
- **Zero-Install Browser Web Bluetooth & Desktop Polish:** Connect directly from Chrome/Brave/Edge/Android via **Web BLE** (`web_ble.js`), get subtle **In-App Update** alerts, and use the 1-click **Add to Menu** installer on Linux.
- **Cognitive Rings & Spectrum:** Activity rings for **Focus** and **Calm**, relative band power bars (**Delta, Theta, Alpha, Beta, Gamma**), and a live **1–45 Hz FFT Power Spectrum**.
- **Optical PPG, Heart Rate & True HRV:** 64 Hz infrared pulse wave with live **BPM**, **HRV (RMSSD ms)**, and **Heart Coherence (%)**, plus 3-axis accelerometer and battery %.
- **Session Recorder & `▶ Replay`:** Records aligned 4-channel EEG `.csv` files + `.json` summaries (with custom markers) to `recordings/`, with 1-click **`▶ Replay`** right back through the live Monitor and 3D Brain.

### 2. 3D Interactive Brain & Deep Work
- **360° Drag-to-Rotate Holographic Cortex:** Dual-hemisphere anatomical brain + cerebellum (100% offline, 60 FPS) showing live regional firing (`AF7`, `AF8`, `TP9`, `TP10`) by frequency band.
- **Live Neural Coherence Arcs:** Animated 3D curved fiber arcs pulsing between brain regions as cross-channel coherence rises.
- **Frontal Alpha Asymmetry (`AF8 − AF7`)** balance meter + **Scrolling Spectrogram Waterfall Heatmap** (`1–45 Hz`).
- **Neuro-Pomodoro Deep Work Sprint Timer:** 15 / 25 / 45-minute focus sprints with a live EEG Deep Work Score.

### 3. Neuro Lab *(Calibration, Hybrid Mind Cursor & Virtual Keyboard)*
- **4-Step Guided Calibration Wizard & Multi-User Profiles:** Switch or create profiles in the top bar (stored in `config/profiles.json`) and calibrate Fit → 8s Calm → 8s Focus → Head Center.
- **Neural Levitation Arena:** Lift a glowing orb above your personal Focus threshold with optional harmonic Web Audio chimes and streak tracking.
- **Hybrid Mind Cursor:** Steer smoothly with Muse 2’s **3-axis Gyroscope** (with **Focus Clutch**, **Invert Y**, **8°/s anti-drift deadzone**, and live Clutch/Gyro/Last-Action cockpit telemetry), click via **Double Blink**, **Jaw Clench**, or **Focus Dwell**, and optionally arm real **OS Mouse** control (`ydotool` / `xdotool`) with **`STOP OS (Esc)`**.
- **Brainwave Virtual Keyboard:** Clinical-style **Row-Column BCI Speller** (`QWERTY` + `SPACE`, `⌫`, `CLEAR`, `SPEAK`) with rising-edge Focus Surge, Double Blink, or Jaw Clench triggers and opt-in **OS Typing**.

### 4. Brain Museum Arcade — 6 Playable Mind-Controlled Games (+ Web Audio SFX)
All six games feature upgraded neon/parallax HiDPI graphics, floating score popups, Web Audio SFX / pentatonic soundscapes, and keyboard fallbacks:

1. **Neuro Runner: Cortex Kingdom** — Mario-style side-scroller starring **Musey** (Blink/Jaw jump, Focus Neural Glide & 2× Orb Magnet, stomp Noise Glitches, grab Alpha Stars).
2. **Alpha Zen Garden** — Twilight koi pond with swimming koi fish, blooming lotuses, fireflies, water ripples, and generative pentatonic chimes driven by **Calm (Alpha)**.
3. **Blink Breakout** — Head-Gyro/Tilt neon paddle arcade (1-click **Center Head** calibration + **Steer** slider), Blink/Jaw **Twin Lasers**, comet ball trail, and Focus **Wide Paddle + Piercing Ball**.
4. **Focus Flight** — Aurora Canyon origami glider; raise **Focus** to climb, relax to glide, and Blink/Space to flap through crystal pillars & golden Flow Rings.
5. **Synapse Invaders** — Head-Gyro/Tilt space defender; Blink/Jaw fires Plasma Bolts and Focus Zone unlocks **Twin Hyper-Beam**.
6. **Theta Memory Pulse** — 4-quadrant glowing **Cortex Ring** Simon sequence trainer with pentatonic audio and **2× Calm Bonus**.

### 5. Zen Meditation Sanctuary *(Stereo Binaural Beats + Fullscreen)*
- **Multi-Stage Binaural Frequency Journeys:** Smoothly ramps stereo Left/Right ear frequencies across your session (*Gateway to Stillness* `12→5.5→10 Hz`, *Non-Dual Insight* `10→4.5→40→10 Hz`, *Deep Sleep Descent* `10→6→2 Hz`), plus 5 static states (**Delta `2.5 Hz`**, **Theta `6.0 Hz`**, **Schumann `7.83 Hz`**, **Alpha `10.0 Hz`**, **Gamma `40.0 Hz`**) and **Custom Solfeggio Carrier (`110–432 Hz`) & Beat (`1–42 Hz`)** sliders.
- **Muse-Style Biofeedback Weather & Stillness Chimes:** Ocean/wind softens as your Calm rises, singing-bowl resonance warms, and crystalline stereo chimes blossom during Deep Stillness streaks.
- **6 Fullscreen Animated Zen Scenes:** *Aurora Cosmos*, *Kyoto Moon Pond*, *Breathing Mandala*, *Temple Lanterns*, *Cosmic Flower of Life*, and *Misty Mountain Dawn*, with **Coherent 5.5s / Box / 4-7-8** breath pacing, interval bells, guided cues, and a local **Meditation Journal**.
- **Matrix Neurofeedback Mode (Fullscreen Digital Rain):** Reactive sci-fi neurofeedback trainer with 3 protocols (**Stillness Bullet-Time**, **ML State Shift**, **Focus Lock**), 4 glyph sets (`Katakana`, `Español`, `Binary`, `Math`), Double-Blink/Jaw glyph cycling, and optional local **Ollama** adaptive mindfulness cues (with built-in EN/ES/JA fallbacks).

### 6. Studio+ *(Neuro-Synth, MIDI, Smart Home, Co-Meditation & Reports)*
- **Neuro-Synth (Brain-to-Music + Web MIDI Out):** Generative Web Audio synth across 5 scales (including *432 Hz Zen*) + **Web MIDI Out** (Notes, `CC#74` Alpha, `CC#1` Focus) for Ableton, Bitwig, Ardour, or hardware synths.
- **Smart Home Ambient Bridge:** Safe/Armed Home Assistant / Philips Hue webhooks triggered by sustained Deep Calm or Deep Focus.
- **2-Headband Co-Meditation Synchrony & Focus Tug-of-War:** Link a partner’s Brain Museum Studio over local Wi-Fi WebSocket (or Demo Partner) for live **Brain-to-Brain Synchrony %** and a 2-player **Focus Tug-of-War**.
- **Shareable Brain Session Report Card PNG & Trends:** 1-click export of a 1200×630 Obsidian report card PNG + multi-session Stillness trend chart.

### 7. BCI Controls, OSC / LSL Bridge & Personal ML Lab
- **BCI Trigger Rules:** Map `double_blink`, `blink`, `jaw_clench`, `head_tilt_left`, and `head_tilt_right` to **OSC**, **HTTP Webhooks**, **Linux Media (`playerctl`)**, or **Keystrokes (`xdotool`)**.
- **OSC 1.0 UDP Bridge & Optional LSL Outlet:** Zero-dependency UDP OSC (`127.0.0.1:5000`) for MuseLab, TouchDesigner, Ableton, Unity, and Godot, plus an optional **Lab Streaming Layer (`BrainMuseumEEG`)** outlet (`pip install pylsl`) for LabRecorder / MNE-Python.
- **Personal ML Lab:** 1-click state presets (`Relaxed`, `Deep Focus`, `Eyes Closed`, `Meditation`), 24-feature EEG Gaussian classifier with Leave-One-Out accuracy, and live state inference in the header & OSC.

---

## 📦 Download Standalone App (No Python Needed)

Grab the latest pre-built native desktop app from [**GitHub Releases**](https://github.com/petebiggam357/brain-museum-studio/releases) — launches in its **own self-contained desktop window** with the Brain Museum Studio icon (pass `--browser` if you prefer a browser tab):

| Platform | Package | How to Run |
| :--- | :--- | :--- |
| **Linux (x64 AppImage)** | `BrainMuseumStudio-x86_64.AppImage` | `chmod +x BrainMuseumStudio-x86_64.AppImage && ./BrainMuseumStudio-x86_64.AppImage` |
| **Linux (x64 Archive)** | `brain-museum-studio-linux-x64.tar.gz` | Extract & run `./brain-museum-studio` |
| **macOS (Apple Silicon)** | `brain-museum-studio-macos-arm64.tar.gz` | Extract & open `brain-museum-studio.app` |
| **Windows (x64)** | `brain-museum-studio-windows-x64.zip` | Extract & run `brain-museum-studio.exe` |
| **Python Package** | `.whl` / `.tar.gz` | `pip install brain_museum_studio-*.whl` |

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
2. Power on your **Muse 2 / Muse S**, click **Scan**, select your headband, and click **Connect** (saved automatically for future launches!).

> **Linux Wayland / COSMIC Note for Real OS Mouse & Typing:**
> Everything inside the app works out of the box. If you want to arm **OS Mouse** or **OS Type** on Wayland (Pop!_OS COSMIC / GNOME / KDE), install `ydotool` and `ydotoold`:
> ```bash
> sudo apt install ydotool ydotoold
> ```
> For BCI media triggers (`Play/Pause`, `Next`), install `playerctl` (`sudo apt install playerctl`).

---

## 📡 OSC & Hardware Compatibility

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

## 📁 Project Structure

```text
brain-museum-studio/
├── docs/
│   └── banner.svg                # Hero README banner
├── packaging/
│   ├── brain-museum-studio.desktop
│   ├── brain-museum-studio.svg
│   ├── brain-museum-studio.png
│   └── brain-museum-studio.ico
├── muse2_studio/
│   ├── protocol.py               # Muse BLE GATT UUIDs & binary packet decoders
│   ├── dsp.py                    # Pure-NumPy biquad filters, FFT, HRV RMSSD, coherence
│   ├── device.py                 # Unified bleak BLE, Simulator & CSV Replay manager
│   ├── neuro_lab.py              # Baseline calibration, hybrid cursor, OS input bridge
│   ├── profiles.py               # Multi-user Brain Profile & saved device manager
│   ├── bci.py                    # Safe/Armed gesture-to-action trigger engine
│   ├── bridge.py                 # Zero-dependency OSC 1.0 UDP & optional LSL bridge
│   ├── ml.py                     # 24-feature Personal Mental State Classifier
│   ├── recorder.py               # CSV + JSON session & marker recorder
│   ├── server.py                 # FastAPI REST + 20 FPS WebSocket server
│   ├── cli.py                    # Native desktop window (pywebview) & CLI entrypoint
│   └── static/                   # Apple + Google inspired HiDPI web studio
│       ├── index.html
│       ├── style.css
│       ├── manifest.json         # PWA manifest
│       ├── icon.png              # Favicon & PWA icon
│       ├── app.js                # Core monitor, WS client, Help Center
│       ├── brain3d.js            # 3D Interactive Brain & Spectrogram
│       ├── game.js               # Arcade core (Neuro Runner, Zen Garden, Breakout)
│       ├── games_extra.js        # Focus Flight, Synapse Invaders, Memory Pulse
│       ├── meditation.js         # Zen Sanctuary, Binaural Journeys & Journal
│       ├── studio_extras.js      # Calibration Wizard, Profiles & Neuro-Pomodoro
│       ├── studio_plus.js        # Neuro-Synth + MIDI, Smart Home, Co-Meditation
│       ├── web_ble.js            # Browser-native Web Bluetooth Muse 2/S EEG driver
│       ├── matrix.js             # Fullscreen Matrix Neurofeedback Mode
│       └── insights.js           # Report Card PNG, Stillness Trends, LSL & Web BLE
├── tests/
│   ├── test_protocol_and_dsp.py  # 11 protocol, DSP, HRV, ML, BCI & Lab unit tests
│   └── test_api_e2e.py           # Artifact rejection & FastAPI E2E tests (13 total)
├── CHANGELOG.md
├── LICENSE                       # MIT License
├── pyproject.toml
├── run.sh
└── build_local.sh
```

---

## 🧪 Testing

```bash
PYTHONPATH=. .venv/bin/python -m pytest -v
```

---

## 📄 License & Disclaimer

Released under the [**MIT License**](LICENSE).

Brain Museum Studio is an experimental **brain-computer interface, neurofeedback exploration, and creative tooling** project. It is **not** a medical device and is not intended to diagnose, treat, cure, or prevent any medical condition.
