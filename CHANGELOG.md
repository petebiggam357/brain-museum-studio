# Changelog

All notable changes to **Brain Museum Studio** are documented in this file.

## `v0.1.7-beta` — Nocturnal Neuro-Sanctuary UI/UX Redesign (2.5D Parallax Cover) ✨🦊🌌

### Redesigned
- **Full-Bleed 2.5D Parallax Sanctuary Cover (`index.html`, `parallax.js`, `style.css`, `assets/parallax/*.webp`):** Added a multi-layer depth cover (`cover-scene.webp`, chroma-keyed `cover-fox-mid.webp` spirit fox & amber shrine lantern, and `cover-flora-near.webp` foreground framing corners — only ~66 KB total WebP payload) driven by clamped `requestAnimationFrame` pointer + scroll parallax with full `prefers-reduced-motion` support and zero edge leakage.
- **Nocturnal Obsidian & Warm Limestone Themes + WCAG AA Contrast:** Refined Dark (`#0A0D14` obsidian slate, `#2DD4BF` bioluminescent teal, `#F5A623` lantern amber) and Light (`#F4F3EF` limestone) design tokens, flattened nested double-bordered containers, removed all 44 redundant uppercase eyebrow kickers, replaced all `transition: all` declarations with explicit property transitions, and replaced the inline SVG icon with a custom geometric cortical-fox `icon.png`.
- **Unobtrusive Top Navigation & Multi-Viewport Responsiveness:** The fixed glass header reveals cleanly on scroll, focus, or when entering the Studio workspace (switching to `position: sticky` inside Studio views so no toolbar overlaps occur at `1440×900`, `1366×768`, or `390×844`).
- **Verification & Visual QA:** Audited rendered screenshots across desktop, laptop, and mobile viewports with automated Pillow WCAG 2.1 contrast checks (all 9 typography/button checks `>= 5.1:1`) plus **27 automated tests** (`19 pytest + 8 cargo`).

## `v0.1.6-beta` — True Self-Contained Native Desktop Window (`tao` + `wry`) 🪟⚡

### Fixed & Improved
- **True Self-Contained Native Window (`rust-backend/src/main.rs`, `Cargo.toml`):** Replaced external `brave-browser` / Chromium subprocess launching with a built-in native desktop WebView powered by **`tao` (`v0.30`) + `wry` (`v0.47`)** (WebKitGTK 4.1 on Linux, WKWebView on macOS, WebView2 on Windows). Brain Museum Studio now opens directly inside its own Obsidian-themed standalone desktop window without ever prompting to reinstall or launch Brave/Chrome, and cleanly terminates the local server and BLE stream when the window closes. (Pass `--browser` if you intentionally want a browser tab for Web BLE / Web MIDI.)
- **Pop!_OS / NVIDIA Wayland Hardening:** Automatically sets `WEBKIT_DISABLE_DMABUF_RENDERER=1` on Linux when unset to prevent WebKitGTK DMA-BUF blank-canvas glitches on Wayland/NVIDIA systems.
- **CI & Cross-Platform Release Alignment (`ci.yml`, `release.yml`):** Added `libgtk-3-dev` and `libwebkit2gtk-4.1-dev` to Ubuntu 22.04 Rust CI and release builds.

## `v0.1.5-beta` — Guided/Pro Onboarding, Upgraded 3D Fox Sanctuary, Longitudinal Analytics & Tiny Rust AppImage ✨🦊📊

### New
- **Guided vs. Neuroscientist Pro Mode & Welcome Onboarding (`onboarding.js`, `index.html`, `style.css`):** First-run Welcome Onboarding modal guides users in 30 seconds to pair a Muse 2/S or start the Instant Simulator, pick **Guided Wellness (5 focused tabs)** or **Neuroscientist Pro (all 10 advanced tabs)**, and launch a training goal straight into the 3D Fox Forest. Switch anytime from the top bar.
- **Upgraded Low-Poly 3D Fox Forest Sanctuary (`fox_world.js`):** Added dynamic Sky Biome selector (`Auto Bio`, `Twilight`, `Golden Dawn`, `Aurora` with animated Aurora Borealis ribbons, `Sunset`), meandering low-poly creek with wooden footbridges, interactive click-to-focus on glowing shrines, live Sanctuary Pathway pills, glowing paw aura, and head tracking toward active landmarks.
- **Longitudinal Analytics & Printable PDF Report (`analytics.rs`, `analytics.py`, `server.rs`, `server.py`):** Added `GET /api/analytics/overview` and `GET /api/analytics/report.html` (1-click print/Save as PDF progress report tracking sessions, training minutes, average reward rate, baseline delta, awakened pathways, and Pre/Post Check-In Mood/Calm/Clarity gains) + live 5-KPI summary strip in **Train**.
- **Rust Backend Parity & Tiny ~8 MB Rust Linux AppImage (`server.rs`, `release.yml`):** Fixed `/api/profiles/create`, `/api/profiles/calibrate`, and `profile_id` alias parity in Rust, and added `BrainMuseumStudio-Rust-x86_64.AppImage` to cross-platform GitHub Releases.
- **Expanded Verification:** **26 automated tests passing** (18 Python `pytest` + 8 Rust `cargo test`).

## `v0.1.4-beta` — AI-Guided Neuro-Training Programs & Low-Poly 3D Fox Forest Sanctuary 🦊🌲🧠

### New
- **Low-Poly 3D Fox Forest Sanctuary (`fox_world.js`):** 100% offline, 60 FPS flat-shaded 3D polygon world where you guide an articulated low-poly fox along a serene twilight-to-aurora forest trail. Concentrating on any of 5 glowing forest landmarks (**Ancient Lantern Shrine**, **Lotus Spirit Pond**, **Resonance Crystal Monolith**, **Whispering Wind Arch**, **Starlight Firefly Tree**) charges a 3D resonance tether until the fox interacts with it — blooming the clearing with light particles, harmonic pentatonic chimes, and neuroplasticity pathway rewards.
- **5 AI-Guided Neuro-Training Programs (`trainer.rs`, `trainer.py`, `trainer.js`):** Dedicated **`Train`** tab with **Calm & Stress Relief** (`Alpha ↑ · High-Beta ↓`), **Mood Uplift / FAA Balance** (`Frontal Alpha Asymmetry ↑`), **Executive Function & Clarity** (`Theta/Beta Ratio ↓ · SMR ↑`), **Deep Rest & Sleep Prep**, and **Peak Flow & Creative Insight**. Includes 60s personal baseline capture, **65–75% auto-shaping operant conditioning**, artifact-gated rewards, Pre/Post 1–5 Check-Ins, AI Session Debrief, and persistent multi-week history (`config/training_history.json`).
- **Research Biomarkers in Rust & Python DSP (`dsp.rs`, `dsp.py`):** Exposes live **Frontal Alpha Asymmetry (`faa`)**, **Theta/Beta Ratio (`tbr`)**, and **High-Beta (`20–30 Hz`)** in `frame["metrics"]`.
- **Expanded Antigravity MCP Tools (`brain_museum_mcp.py`):** Added `brain_start_training_program` and `brain_get_training_history` (7 total MCP tools).
- **Expanded Verification:** **24 automated tests passing** (17 Python `pytest` + 7 Rust `cargo test`).

## `v0.1.3-beta` — Closed-Loop AI Neuro-Coach, Antigravity MCP Plugin + CLI, Clinical EDF+, Sleep Lab & Cross-Platform Rust 🤖🧠

### New
- **Pillar 1 — Closed-Loop Adaptive AI Neuro-Coach (`ai_coach.rs`, `ai_coach.py`, `ai_coach.js`):** Continuously summarizes rolling 10–15s EEG/PPG/HRV/ML telemetry windows and safely steers **Binaural Beats**, **Breath Pacing**, **Neuro Lab Focus Threshold**, **Matrix Mode**, and **Arcade Speed** toward 5 goal protocols (`Deep Alpha Stillness`, `Theta Creativity`, `Sustained SMR Focus`, `HRV Recovery`, or `Custom Researcher Protocol`). Defaults to **Auto (Local Ollama → Offline Built-In Heuristic)** with optional **OpenAI-Compatible API**, strict deterministic safety clamps, live top-bar pill, and **Audit CSV export** (`/api/ai/log.csv`).
- **Pillar 2 — Antigravity Plugin, MCP Server & Native Rust `ctl` CLI (`antigravity-plugin/`, `main.rs`):** Ready-to-install Antigravity Plugin + stdio JSON-RPC MCP server (`brain_get_telemetry`, `brain_set_protocol`, `brain_adjust_training`, `brain_add_marker`, `brain_get_audit_log`) + `neuro-coach` skill, plus native `brain-museum-studio ctl status|adjust|marker` CLI subcommands.
- **Pillar 3 — Clinical EDF+ Recording Export (`edf.rs`, `edf.py`):** Zero-dependency 16-bit `.edf` exporter (`GET /api/recordings/{csv}/edf` + 1-click **EDF** link in Session Recorder) directly openable in **MNE-Python, EEGLAB, and EDFbrowser**.
- **Pillar 4 — Adaptive Deep-Work Flow Audio & Nap/Sleep Staging Lab (`ai_coach.js`, `index.html`):** Adds adaptive brown-noise focus support + high-Beta/low-HRV strain break cues to Neuro-Pomodoro, plus an experimental 30s-epoch **Nap & Sleep Hypnogram** (`Wake · REM-like · Light · Deep Delta`) with optional **Smart Gentle Wake** singing-bowl chime.
- **Pillar 5 — Universal External Headset OSC Input & Cross-Platform Rust Releases (`bridge.rs`, `bridge.py`, `release.yml`):** Listen on UDP (default `:5001`) for incoming `/muse/eeg` floats from OpenBCI, Emotiv, or LSL-to-OSC bridges, and build native ~7–8 MB Rust single binaries for **Linux x64, macOS arm64, and Windows x64**.
- **Expanded Verification:** **22 automated tests passing** (16 Python `pytest` + 6 Rust `cargo test`).

## `v0.1.2-beta` — Native Rust Core Backend (7.4 MB Single Binary) 🦀⚡

### New
- **Full Native Rust Backend (`rust-backend/`):** Complete 100% feature-parity rewrite of the Muse 2 / Muse S / Muse 2016 engine in pure Rust:
  - **`btleplug` BLE Driver (`device.rs`):** Direct BlueZ/CoreBluetooth/WinRT GATT streaming with 2s `k` keep-alive, 3.5s stale-stream `d` auto-resume watchdog, built-in Simulator, and CSV Replay.
  - **Pure-Rust DSP (`dsp.rs`):** Stateful Biquad IIR Notch + 1–45 Hz Bandpass, MAD-thresholded ±6-sample padded Blink/EMG Artifact Gate, 512-sample Hann-windowed `rustfft`, 6-pair coherence, and PPG Heart Rate / HRV RMSSD / Coherence.
  - **`axum` + `rust-embed` Server (`server.rs`):** Embeds the entire HiDPI web frontend (`muse2_studio/static/*`) directly inside a **7.4 MB** stripped LTO single binary (`brain-museum-studio-rust-linux-x64.tar.gz`) launching in **<0.2s** with zero Python runtime needed.
  - **Complete Studio Parity:** Includes OSC 1.0 UDP (`bridge.rs`), 24-feature Personal ML (`ml.rs`), Safe/Armed BCI Triggers (`bci.rs`), Neuro Lab Hybrid Cursor & Calibration (`neuro_lab.rs`), Multi-User Profiles (`profiles.rs`), CSV/JSON Recorder (`recorder.rs`), Matrix Narrator (with optional local Ollama), Update Checker, and Linux App Menu Installer.
- **Dual CI Verification:** Automated GitHub Actions now runs both **13 Python `pytest` tests** and **4 Rust `cargo test` unit tests** (`17 passed` total).

## `v0.1.1-beta` — Artifact Rejection, Matrix Neurofeedback, Live Web BLE & Desktop Polish ✨

### New
- **Real-Time Blink & Muscle Artifact Rejection (`dsp.py`, `app.js`):** New **Artifact Gate** toggle in the Monitor soft-clamps transient `>130 µV` blink/jaw EMG spikes before FFT band-power calculation so Focus/Calm rings stay rock-steady while preserving raw gesture detection.
- **Matrix Neurofeedback Mode (`matrix.js`, `server.py`):** Fullscreen reactive digital rain in the Meditation tab with 3 protocols (**Stillness Bullet-Time**, **ML State Shift**, **Focus Lock**), 4 glyph sets (`Katakana`, `Español`, `Binary`, `Math`), Double-Blink/Jaw glyph shifting, and optional local **Ollama** narrator (`POST /api/matrix/narrate`) with built-in EN/ES/JA fallback cues.
- **Browser-Native Web Bluetooth Direct EEG Streaming & GitHub Pages Demo (`web_ble.js`, `pages.yml`):** Stream live 4-channel Muse 2/S EEG directly in Chrome/Brave/Edge/Android via Web Bluetooth without a local Python backend, plus automated GitHub Pages deployment.
- **In-App Update Checker & 1-Click Linux App Menu Installer (`server.py`, `app.js`):** Automatically checks GitHub Releases (`/api/system/check-update`) and offers a 1-click **Add to Menu** button on Linux (`/api/system/install-desktop`) to install the desktop launcher + icon.
- **End-to-End API & Artifact DSP Tests (`tests/test_api_e2e.py`):** Expanded automated test suite to 13 passing tests covering blink artifact gating and FastAPI endpoints.

## `v0.1.0-beta` — First Beta Release 🚀

**Brain Museum Studio graduates from Alpha (`0.0.x-alpha`) to Beta (`v0.1.0-beta`)!**

### Tightening & Performance Optimizations
- **Whisper-Quiet Long-Session CPU:** Throttled non-waveform DOM text/bar updates in [`app.js`](muse2_studio/static/app.js) (~5 Hz) and [`brain3d.js`](muse2_studio/static/brain3d.js) (~4 Hz) while keeping EEG, 3D Brain, Games, and Meditation canvases locked at silky 60 FPS.
- **Zero Zombie Subprocesses:** Added async daemon subprocess reaping (`_spawn_reaped`) in [`neuro_lab.py`](muse2_studio/neuro_lab.py) so `ydotool` / `wtype` / `xdotool` never leave `<defunct>` processes behind.
- **PWA & Browser Favicon Polish:** Bundled `static/icon.png` for crisp browser tab favicons and standalone PWA installs (`manifest.json`).
- **Expanded Verification:** 11/11 automated `pytest` tests passing in ~0.16s (covering BLE protocol, pure-NumPy biquad DSP, HRV RMSSD/coherence, OSC/LSL, BCI, Personal ML, Profiles, Neuro Lab, and Recorder) + verified cross-platform builds on Linux (`AppImage` + tarball), macOS (`arm64` `.app`), Windows (`x64` `.exe`), and Python wheel.

## `v0.0.9` — True PPG HRV & Coherence, Muse S / 2016 Support, LSL Outlet, Report PNG, Web BLE & MIT License

### New
- **True PPG HRV (RMSSD ms) & Heart–Breath Coherence (`dsp.py`, `bridge.py`):** Computes real beat-to-beat RMSSD and rhythmic heart coherence live in the Monitor, Meditation Sanctuary, and OSC (`/muse/ppg/hrv_rmssd`, `/muse/ppg/coherence`).
- **Shareable Brain Session Report Card PNG & Multi-Session Stillness Trends (`insights.js`):** 1-click export of a crisp 1200×630 PNG neural report card + multi-session stillness sparkline in **Studio+**.
- **Muse S & Muse 2016 Compatibility + Optional LSL Outlet (`device.py`, `bridge.py`):** Auto-detects PPG support (falling back to `p21` on Muse 2016) and adds an optional **Lab Streaming Layer (LSL)** 256 Hz EEG outlet for LabRecorder / MNE-Python (`pip install pylsl`).
- **Browser Web Bluetooth Quick-Pair + PWA Manifest (`manifest.json`) & Open-Source `MIT LICENSE`**, plus updated `macos-15` release runner.

## `v0.0.8` — Studio+ (Neuro-Synth + Web MIDI, Smart Home Bridge, Co-Meditation Synchrony, Session Replay & Saved Muse 2)

### New
- **Neuro-Synth (Brain-to-Music + Web MIDI Out):** Real-time generative Web Audio synth (5 scales including 432 Hz Zen) driven by Alpha (pad filter), Focus (arpeggio motion), and Blinks (harp accents) + **Web MIDI Out** (Notes + CC#74 + CC#1) for Ableton, Bitwig, Ardour, and hardware synths.
- **Smart Home Ambient Bridge:** Safe/Armed webhook automation for Home Assistant / Hue scenes when sustaining Deep Calm (`Calm ≥ 65%` for 8s) or Deep Focus (`Focus ≥ 65%` for 8s), with 1-click Test buttons.
- **2-Headband Co-Meditation Synchrony & Focus Tug-of-War:** Link a partner’s Brain Museum Studio over local Wi-Fi WebSocket (or try Demo Partner solo) for live **Brain-to-Brain Synchrony %** and a **2-Player Focus Tug-of-War**.
- **Recorded Session Replay (`▶ Replay`):** Stream any recorded EEG `.csv` back through the live Monitor, 3D Brain, and Spectrogram with one click.
- **Remember My Muse 2:** Automatically remembers your last paired Muse 2 headband per profile so **Connect** is ready immediately without re-scanning.

## `v0.0.7` — Interactive 3D Brain Visualizer, Guided Calibration Wizard, Multi-User Profiles & Ultra-Fast Boot

### New
- **3D Interactive Brain Tab (`brain3d.js`):** Real-time 360° rotatable dual-hemisphere holographic cortex showing live regional firing (`AF7`, `AF8`, `TP9`, `TP10`) by frequency band, animated **3D neural coherence arcs** showing brain regions talking to each other, **Frontal Alpha Asymmetry (`AF8 − AF7`)** balance gauge, and a **Scrolling Live Spectrogram Heatmap** (`1–45 Hz`).
- **4-Step Guided Calibration Wizard & Multi-User Brain Profiles (`profiles.py`, `studio_extras.js`):** Switch or create profiles in the top bar and run a guided Fit Check → 8s Calm Baseline → 8s Focus Baseline → Head Center setup persisted to `config/profiles.json`.
- **Neuro-Pomodoro Deep Work Sprint Timer:** 15/25/45-minute work sprint timer with live EEG Deep Work Focus Score.

### Performance
- **Zero-SciPy Pure-NumPy Biquad Filters (`dsp.py`):** Replaced heavy `scipy.signal` import with exact stateful biquad Notch & 1–45 Hz Bandpass filters and excluded `scipy`/`matplotlib`/`pytest` from PyInstaller bundles — shrinking AppImage size by ~70 MB and making startup noticeably faster!

## `v0.0.6` — 6-Game Brain Museum Arcade, Graphics Overhaul & Instant-Start AppImage

### New
- **3 New Mind-Controlled Games (6 Total, All with Web Audio SFX):**
  - **Focus Flight:** Aurora Canyon origami glider — raise Focus to climb, relax to glide, Blink/Space to flap through crystal pillars & golden Flow Rings.
  - **Synapse Invaders:** Head-Gyro/Tilt Neuro-Ship space defender — Blink/Jaw to fire Plasma Bolts and Focus Zone for Twin Hyper-Beam.
  - **Theta Memory Pulse:** 4-quadrant glowing Cortex Ring Simon sequence trainer with pentatonic audio and 2× Calm bonus.
- **Graphics Upgrade Across All 6 Games:** Twinkling starfields, multi-layer parallax skies, glowing comet/motion trails, swimming koi fish in *Alpha Zen Garden*, beveled neon glass bricks in *Blink Breakout*, and floating `+pts` score popups!
- **Instant-Start Linux AppImage (`--onedir`):** Eliminates `/tmp` double-extraction so `BrainMuseumStudio-x86_64.AppImage` launches in ~1–2 seconds!

## `v0.0.5` — Universal Linux GLIBC 2.35 AppImage, Chromeless App Fallback & Graphical Alerts

### Fixed
- **Universal Linux GLIBC Compatibility (`ubuntu-22.04`):** Built the Linux AppImage on Ubuntu 22.04 (glibc 2.35) instead of `ubuntu-latest` (glibc 2.42+), fixing `GLIBC_2.42 / GLIBC_2.43 not found` errors on Pop!_OS 24.04, Ubuntu 24.04, and other Linux distros.
- **Clean Host Environment for Subprocesses:** Strips PyInstaller's bundled `LD_LIBRARY_PATH` before spawning external browser/desktop commands so host tools (`xdg-open`, `flatpak`, `zenity`) never load mismatched shared libraries.
- **Chromeless `--app=` Window Fallback & Graphical Error Alerts:** If Qt/GTK is unavailable on an exotic distro, automatically opens a dedicated tabless desktop window via Chromium/Chrome/Brave (`--app=`) and displays native graphical error alerts (`zenity` / `kdialog` / `osascript` / `tkinter`) on startup failures.

## `v0.0.4` — Self-Contained Linux AppImage PyQt6 Bundling & Auto-Port Fix

### Fixed
- **Linux AppImage Native Window (`PyQt6` + `QtWebEngine`):** Explicitly bundled `PyQt6`, `PyQt6.QtWebEngineWidgets`, and `webview.platforms.qt` in PyInstaller (`--collect-all PyQt6`) and pinned `QT_API=pyqt6` / `PYWEBVIEW_GUI=qt` so `BrainMuseumStudio-x86_64.AppImage` launches directly in its own native desktop app window without `No Qt bindings could be found`.
- **Automatic Free-Port Fallback:** Always picks an available local port if `8765` is already in use, preventing `[Errno 98] address already in use`.

## `v0.0.3` — Expanded Zen Meditation & Enlightenment Sanctuary

### New
- **Multi-Stage Binaural Frequency Journeys:** Smoothly ramp your stereo binaural beats across the session (*Gateway to Stillness* `12→5.5→10 Hz`, *Non-Dual Insight* `10→4.5→40→10 Hz`, *Deep Sleep Descent* `10→6→2 Hz`), plus **Custom Solfeggio Carrier (`110–432 Hz`) & Beat (`1–42 Hz`)** sliders.
- **Muse-Style Biofeedback Weather & Stillness Chimes:** Ocean/wind gently quiets as your Muse 2 Calm rises, singing-bowl resonance warms, and crystalline stereo chimes blossom when you hold Deep Stillness streaks.
- **2 New Fullscreen Zen Scenes (6 Total):** Added *Temple Lanterns* and *Cosmic Flower of Life* alongside *Aurora Cosmos*, *Kyoto Moon Pond*, *Breathing Mandala*, and *Misty Mountain Dawn*.
- **Coherent 5.5s HRV Breath Pacer, Guided Contemplative Cues, & Interval Bells** (`Every 2m` / `Every 5m`).
- **Post-Session Stillness Reflection & Meditation Journal:** Tracks Duration, Stillness %, Peak Streak, Chimes Earned, and saves personal reflection notes locally.

## `v0.0.2` — Self-Contained Native Desktop App & Full AppImage Icon

### New
- **Dedicated Native Desktop App Window (`pywebview`):** Standalone releases (`BrainMuseumStudio-x86_64.AppImage`, macOS, and Windows `.exe`) now launch inside their own native desktop window with the Brain Museum Studio icon — no browser tab or console window required! (Pass `--browser` anytime if you still want to open it in a browser.)
- **Native App Icons Everywhere:** Added 256×256 PNG (`packaging/brain-museum-studio.png`), multi-size Windows ICO (`packaging/brain-museum-studio.ico`), and proper Linux AppImage `.DirIcon` + hicolor icon integration so your desktop dock and launcher show the Brain Museum Studio icon cleanly.

## `v0.0.1` — First Public Release

### Highlights
- **Native Linux & Cross-Platform Muse 2 BLE Driver (`bleak`):** Direct Bluetooth LE streaming for 4-channel EEG (256 Hz: `TP9`, `AF7`, `AF8`, `TP10`), 64 Hz optical PPG, 52 Hz Accelerometer/Gyroscope, and Battery telemetry, plus a built-in realistic **Simulator Mode**.
- **Apple + Google Inspired HiDPI Web Studio:** Frosted-glass segmented navigation, Obsidian Dark & Porcelain Light themes, Retina-crisp canvases, Activity Rings for Focus & Calm, and a context-aware interactive **Help Center** (`?`).
- **Real-Time Signal Processing (`numpy` + `scipy`):** Stateful Butterworth Notch (`60 Hz` / `50 Hz` / `Off`) and `1–45 Hz` Bandpass filters, live `1–45 Hz` FFT Power Spectrum, per-channel RMS (µV), Electrode Fit horseshoe, PPG Heart Rate (BPM), and Blink / Double-Blink / Jaw Clench / Head-Tilt detectors.
- **Neuro Lab:** 10-second Santa Cruz-style personal baseline calibration, Neural Levitation focus arena with harmonic Web Audio chimes, Hybrid Gyro+Brain Mind Cursor (with live Clutch/Gyro/Last-Action cockpit telemetry, Invert Y, 8°/s anti-drift deadzone, 1.5s click cooldown, `STOP OS (Esc)` emergency disarm, and throttled `ydotool` OS control), and a Row-Column Brainwave Virtual Keyboard with rising-edge Focus Surge protection and speech synthesis.
- **Zen Meditation Room (Binaural Beats + Fullscreen Sanctuary):** True stereo Web Audio binaural beat synthesizer (Delta `2.5 Hz`, Theta `6.0 Hz`, Schumann `7.83 Hz`, Alpha `10.0 Hz`, Gamma `40.0 Hz`), procedural ocean wash & biofeedback singing-bowl drone, 4 fullscreen-capable animated Zen scenes (*Aurora Cosmos*, *Kyoto Moon Pond*, *Breathing Mandala*, *Misty Mountain Dawn*), guided Box & 4-7-8 breath pacer, and session timer.
- **Brain Museum Arcade (3 Playable Mind-Controlled Games with Web Audio SFX):**
  - *Neuro Runner: Cortex Kingdom* — Mario-style side-scrolling platformer starring **Musey** with 3 BCI control modes, Synapse Orbs, Noise Glitches, Alpha Stars, and Focus 2× multiplier.
  - *Alpha Zen Garden* — Calm/Alpha neurofeedback botanical koi pond with blooming lotuses, fireflies, water ripples, and generative pentatonic chimes.
  - *Blink Breakout* — Head-Gyro/Tilt neon paddle arcade with Blink/Jaw Twin Lasers, ascending pentatonic brick-hit audio, and Focus Wide-Paddle + Piercing Power Ball.
- **BCI Trigger Engine & OSC 1.0 Bridge:** Safe/Armed gesture automation (`playerctl`, `xdotool`, webhooks, OSC) and zero-dependency UDP OSC streaming for MuseLab, TouchDesigner, Ableton Live, Unity, and Godot.
- **Personal ML Lab & Session Recorder:** 24-feature EEG mental-state classifier with Leave-One-Out accuracy + live inference, and CSV/JSON session recording with custom event markers.
- **Cross-Platform Release Packaging:** Automated GitHub Actions builds for **Linux AppImage (`BrainMuseumStudio-x86_64.AppImage`)**, Linux (`x64` tarball), macOS (`arm64`), Windows (`x64` zip), and Python wheels.
