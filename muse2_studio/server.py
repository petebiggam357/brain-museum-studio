"""FastAPI + WebSocket server for Muse 2 Studio (Live Monitor, BCI, OSC Bridge, Personal ML)."""

from __future__ import annotations

import asyncio
import json
import os
import shutil
import sys
import urllib.request
from contextlib import asynccontextmanager
from pathlib import Path
from typing import Any, Dict, Optional, Set

from fastapi import FastAPI, HTTPException, WebSocket, WebSocketDisconnect
from fastapi.responses import FileResponse, HTMLResponse, PlainTextResponse, Response
from fastapi.staticfiles import StaticFiles
from pydantic import BaseModel

from . import __version__
from .ai_coach import AiCoachEngine
from .analytics import build_overview, render_printable_report_html
from .bci import BCIEngine
from .bridge import LSLBridge, OSCBridge, decode_osc_eeg_packet
from .device import MuseDeviceManager
from .dsp import SignalProcessor
from .edf import csv_file_to_edf_bytes
from .ml import PersonalStateClassifier
from .neuro_lab import NeuroLabEngine
from .profiles import ProfileManager
from .recorder import SessionRecorder
from .trainer import NeuroTrainerEngine

if getattr(sys, "frozen", False) and hasattr(sys, "_MEIPASS"):
    # PyInstaller standalone binary paths
    STATIC_DIR = Path(sys._MEIPASS) / "muse2_studio" / "static"
    DATA_ROOT = Path.home() / ".brain-museum-studio"
else:
    BASE_DIR = Path(__file__).resolve().parent
    STATIC_DIR = BASE_DIR / "static"
    DATA_ROOT = BASE_DIR.parent

RECORDINGS_DIR = DATA_ROOT / "recordings"
CONFIG_DIR = DATA_ROOT / "config"
MODELS_DIR = DATA_ROOT / "models"

dsp = SignalProcessor()
recorder = SessionRecorder(RECORDINGS_DIR)
osc_bridge = OSCBridge()
lsl_bridge = LSLBridge()
bci_engine = BCIEngine(CONFIG_DIR / "bci_rules.json", osc_bridge=osc_bridge)
ml_classifier = PersonalStateClassifier(MODELS_DIR)
profile_manager = ProfileManager(CONFIG_DIR / "profiles.json")
neuro_lab = NeuroLabEngine()
_active_prof = profile_manager.active()
neuro_lab.focus_baseline = float(_active_prof["focus_baseline"])
neuro_lab.calm_baseline = float(_active_prof["calm_baseline"])
neuro_lab.focus_threshold = float(_active_prof["focus_threshold"])
neuro_lab.calibrated = bool(_active_prof["calibrated"])
ai_coach = AiCoachEngine()
neuro_trainer = NeuroTrainerEngine(CONFIG_DIR / "training_history.json")
device = MuseDeviceManager(dsp=dsp, on_eeg_raw=recorder.write_eeg)
_osc_in_task: asyncio.Task[None] | None = None
_osc_in_state: Dict[str, Any] = {"enabled": False, "port": 5001, "packets_received": 0}

ws_clients: Set[WebSocket] = set()
_broadcaster_task: asyncio.Task[None] | None = None


class ConnectBLERequest(BaseModel):
    address: str
    name: str = "Muse 2"


class SimStateRequest(BaseModel):
    state: str = "calm"


class SimEventRequest(BaseModel):
    kind: str = "blink"


class FilterConfigRequest(BaseModel):
    notch_hz: Optional[float] = None
    bandpass: Optional[bool] = None
    artifact_rejection: Optional[bool] = None
    set_notch: bool = False


class RecordStartRequest(BaseModel):
    label: str = "muse2"


class MarkerRequest(BaseModel):
    label: str = "Marker"


class OSCConfigRequest(BaseModel):
    host: str = "127.0.0.1"
    port: int = 5000
    enabled: bool = True


class BCIArmRequest(BaseModel):
    armed: bool


class BCIRuleRequest(BaseModel):
    id: Optional[str] = None
    trigger: str
    action_type: str
    target: str = ""
    enabled: bool = True
    cooldown_sec: float = 1.5


class MLCollectRequest(BaseModel):
    label: str


class LabConfigRequest(BaseModel):
    focus_threshold: Optional[float] = None
    cursor_enabled: Optional[bool] = None
    focus_clutch: Optional[bool] = None
    sensitivity: Optional[float] = None
    invert_x: Optional[bool] = None
    invert_y: Optional[bool] = None
    os_mouse_armed: Optional[bool] = None
    os_keyboard_armed: Optional[bool] = None


class LabClickRequest(BaseModel):
    button: str = "left"


class LabTypeRequest(BaseModel):
    text: str


class ProfileCreateRequest(BaseModel):
    name: str


class ProfileSelectRequest(BaseModel):
    profile_id: str


class ProfileCalibrateRequest(BaseModel):
    focus_baseline: float
    calm_baseline: float
    focus_threshold: float
    neutral_tilt: float = 0.0


class ReplayStartRequest(BaseModel):
    filename: str
    speed: float = 1.0


class AutoConnectRequest(BaseModel):
    auto_connect: bool


class LSLToggleRequest(BaseModel):
    enabled: bool


class MatrixNarrateRequest(BaseModel):
    focus: float = 50.0
    calm: float = 50.0
    alpha: float = 25.0
    theta: float = 20.0
    language: str = "en"
    use_ollama: bool = False
    model: str = "llama3.2:1b"


async def _broadcast_loop() -> None:
    """Broadcast ~20 FPS telemetry frames, run BCI rules, ML inference, Neuro Lab, and OSC bridge."""
    while True:
        await asyncio.sleep(0.05)
        frame = dsp.drain_frame()

        # Personal ML live prediction
        feat_vec = dsp.get_latest_feature_vector()
        ml_pred = ml_classifier.predict(feat_vec)
        frame["ml_prediction"] = ml_pred

        # Neuro Lab calibration, Focus-zone streak, & hybrid cursor physics
        frame["lab"] = neuro_lab.update(frame, dt=0.05)

        # Evaluate BCI rules on any newly detected events
        bci_fired = bci_engine.process_events(frame.get("events", []))
        frame["bci_fired"] = bci_fired

        # Broadcast over UDP OSC & optional LSL
        osc_bridge.broadcast_frame(frame)
        lsl_bridge.push_frame(frame)

        # Record summary if recording active
        if recorder.active:
            recorder.record_frame_summary(frame)

        frame["device"] = device.status()
        frame["recording"] = recorder.status()
        frame["osc"] = osc_bridge.status()
        frame["lsl"] = lsl_bridge.status()
        frame["bci"] = {"armed": bci_engine.armed}
        frame["ml"] = ml_classifier.status()
        ai_coach.push_telemetry(frame)
        auto_dec = ai_coach.maybe_auto_step()
        if auto_dec and auto_dec.get("action", {}).get("lab_focus_threshold") is not None:
            neuro_lab.focus_threshold = float(auto_dec["action"]["lab_focus_threshold"])
        frame["ai_coach"] = {
            "enabled": ai_coach.config.enabled,
            "goal": ai_coach.config.goal,
            "decision_seq": ai_coach.decision_seq,
            "latest_decision": ai_coach.latest_decision,
            "actuators": ai_coach.current_actuators,
        }
        frame["trainer"] = neuro_trainer.step(frame)

        if not ws_clients:
            continue

        payload = json.dumps(frame)
        stale: list[WebSocket] = []
        for ws in list(ws_clients):
            try:
                await ws.send_text(payload)
            except Exception:
                stale.append(ws)
        for ws in stale:
            ws_clients.discard(ws)


@asynccontextmanager
async def lifespan(_app: FastAPI):
    global _broadcaster_task
    _broadcaster_task = asyncio.create_task(_broadcast_loop())
    try:
        yield
    finally:
        if _broadcaster_task is not None:
            _broadcaster_task.cancel()
        osc_bridge.stop()
        if recorder.active:
            recorder.stop()
        await device.disconnect()


app = FastAPI(title="Brain Museum Studio", version=__version__, lifespan=lifespan)
app.mount("/static", StaticFiles(directory=STATIC_DIR), name="static")


@app.get("/")
async def index() -> FileResponse:
    return FileResponse(STATIC_DIR / "index.html")


@app.get("/api/status")
async def api_status() -> Dict[str, Any]:
    return {
        "version": __version__,
        "engine": "python",
        "device": device.status(),
        "recording": recorder.status(),
        "filters": dsp.filter_config(),
        "osc": osc_bridge.status(),
        "osc_input": dict(_osc_in_state),
        "bci": bci_engine.status(),
        "ml": ml_classifier.status(),
        "lab": neuro_lab.status(),
        "profiles": profile_manager.status(),
        "ai_coach": ai_coach.status(),
        "trainer": neuro_trainer.status(),
    }


# --- Device & Simulator ---
@app.post("/api/scan")
async def api_scan() -> Dict[str, Any]:
    try:
        devices = await device.scan(timeout=5.0)
        return {"devices": devices}
    except Exception as exc:
        raise HTTPException(status_code=500, detail=f"BLE scan failed: {exc}") from exc


@app.post("/api/connect/ble")
async def api_connect_ble(req: ConnectBLERequest) -> Dict[str, Any]:
    try:
        st = await device.connect_ble(req.address, req.name)
        profile_manager.update_last_device(req.address, req.name)
        return st
    except Exception as exc:
        raise HTTPException(status_code=500, detail=f"BLE connect failed: {exc}") from exc


@app.post("/api/replay/start")
async def api_replay_start(req: ReplayStartRequest) -> Dict[str, Any]:
    safe_name = Path(req.filename).name
    target = RECORDINGS_DIR / safe_name
    if not target.is_file():
        raise HTTPException(status_code=404, detail="Recording CSV not found")
    return await device.connect_replay(target, speed=req.speed)


@app.post("/api/profiles/autoconnect")
async def api_profiles_autoconnect(req: AutoConnectRequest) -> Dict[str, Any]:
    return profile_manager.update_last_device("", "", auto_connect=req.auto_connect)


@app.post("/api/connect/sim")
async def api_connect_sim(req: SimStateRequest) -> Dict[str, Any]:
    return await device.connect_simulator(state=req.state)


@app.post("/api/sim/state")
async def api_sim_state(req: SimStateRequest) -> Dict[str, Any]:
    return device.set_sim_state(req.state)


@app.post("/api/sim/event")
async def api_sim_event(req: SimEventRequest) -> Dict[str, Any]:
    device.trigger_sim_event(req.kind)
    return {"ok": True, "kind": req.kind}


@app.post("/api/disconnect")
async def api_disconnect() -> Dict[str, Any]:
    if recorder.active:
        recorder.stop()
    return await device.disconnect()


# --- DSP Filters ---
@app.post("/api/filters")
async def api_filters(req: FilterConfigRequest) -> Dict[str, Any]:
    return dsp.configure_filters(
        notch_hz=req.notch_hz,
        bandpass=req.bandpass,
        artifact_rejection=req.artifact_rejection,
        set_notch=req.set_notch,
    )


# --- Recorder ---
@app.post("/api/record/start")
async def api_record_start(req: RecordStartRequest) -> Dict[str, Any]:
    return recorder.start(label=req.label, source_name=device.device_name or "disconnected")


@app.post("/api/record/stop")
async def api_record_stop() -> Dict[str, Any]:
    return recorder.stop()


@app.post("/api/marker")
async def api_marker(req: MarkerRequest) -> Dict[str, Any]:
    marker = recorder.add_marker(req.label)
    return {"marker": marker}


@app.get("/api/recordings")
async def api_recordings() -> Dict[str, Any]:
    return {"recordings": recorder.list_recordings()}


@app.get("/api/recordings/{filename}")
async def api_download_recording(filename: str) -> FileResponse:
    safe_name = Path(filename).name
    target = RECORDINGS_DIR / safe_name
    if not target.is_file():
        raise HTTPException(status_code=404, detail="Recording not found")
    return FileResponse(target, filename=safe_name)


# --- OSC Bridge ---
@app.get("/api/osc")
async def api_osc_status() -> Dict[str, Any]:
    return osc_bridge.status()


@app.post("/api/osc")
async def api_osc_configure(req: OSCConfigRequest) -> Dict[str, Any]:
    return osc_bridge.configure(host=req.host, port=req.port, enabled=req.enabled)


@app.get("/api/lsl")
async def api_lsl_status() -> Dict[str, Any]:
    return lsl_bridge.status()


@app.post("/api/lsl")
async def api_lsl_toggle(req: LSLToggleRequest) -> Dict[str, Any]:
    return lsl_bridge.set_enabled(req.enabled)


# --- BCI Controls ---
@app.get("/api/bci")
async def api_bci_status() -> Dict[str, Any]:
    return bci_engine.status()


@app.post("/api/bci/arm")
async def api_bci_arm(req: BCIArmRequest) -> Dict[str, Any]:
    return bci_engine.set_armed(req.armed)


@app.post("/api/bci/rules")
async def api_bci_upsert_rule(req: BCIRuleRequest) -> Dict[str, Any]:
    try:
        return bci_engine.upsert_rule(req.model_dump())
    except ValueError as exc:
        raise HTTPException(status_code=400, detail=str(exc)) from exc


@app.delete("/api/bci/rules/{rule_id}")
async def api_bci_delete_rule(rule_id: str) -> Dict[str, Any]:
    return bci_engine.delete_rule(rule_id)


@app.post("/api/bci/rules/{rule_id}/test")
async def api_bci_test_rule(rule_id: str) -> Dict[str, Any]:
    try:
        return bci_engine.test_rule(rule_id)
    except KeyError as exc:
        raise HTTPException(status_code=404, detail=str(exc)) from exc


# --- Personal ML State Classifier ---
@app.get("/api/ml")
async def api_ml_status() -> Dict[str, Any]:
    return ml_classifier.status()


@app.post("/api/ml/collect")
async def api_ml_collect(req: MLCollectRequest) -> Dict[str, Any]:
    feat = dsp.get_latest_feature_vector()
    try:
        return ml_classifier.add_sample(req.label, feat or [])
    except ValueError as exc:
        raise HTTPException(status_code=400, detail=str(exc)) from exc


@app.post("/api/ml/train")
async def api_ml_train() -> Dict[str, Any]:
    try:
        return ml_classifier.train()
    except ValueError as exc:
        raise HTTPException(status_code=400, detail=str(exc)) from exc


@app.post("/api/ml/clear")
async def api_ml_clear() -> Dict[str, Any]:
    return ml_classifier.clear_dataset()


# --- Neuro Lab (Calibration, Focus Arena, Hybrid Mouse & Virtual Keyboard) ---
@app.get("/api/lab")
async def api_lab_status() -> Dict[str, Any]:
    return neuro_lab.status()


@app.post("/api/lab/calibrate")
async def api_lab_calibrate() -> Dict[str, Any]:
    return neuro_lab.start_calibration(duration_sec=10.0)


@app.post("/api/lab/config")
async def api_lab_config(req: LabConfigRequest) -> Dict[str, Any]:
    return neuro_lab.configure(req.model_dump(exclude_none=True))


@app.post("/api/lab/recenter")
async def api_lab_recenter() -> Dict[str, Any]:
    return neuro_lab.recenter_cursor()


@app.post("/api/lab/disarm")
async def api_lab_disarm() -> Dict[str, Any]:
    return neuro_lab.disarm_all()


@app.post("/api/lab/click")
async def api_lab_click(req: LabClickRequest) -> Dict[str, Any]:
    return neuro_lab.trigger_os_click(req.button)


@app.post("/api/lab/type")
async def api_lab_type(req: LabTypeRequest) -> Dict[str, Any]:
    return neuro_lab.trigger_os_type(req.text)


# --- Multi-User Brain Profiles & Guided Calibration ---
def _apply_active_profile() -> None:
    p = profile_manager.active()
    neuro_lab.focus_baseline = float(p["focus_baseline"])
    neuro_lab.calm_baseline = float(p["calm_baseline"])
    neuro_lab.focus_threshold = float(p["focus_threshold"])
    neuro_lab.calibrated = bool(p["calibrated"])


@app.get("/api/profiles")
async def api_profiles() -> Dict[str, Any]:
    return profile_manager.status()


@app.post("/api/profiles/create")
async def api_profiles_create(req: ProfileCreateRequest) -> Dict[str, Any]:
    try:
        st = profile_manager.create(req.name)
        _apply_active_profile()
        return st
    except ValueError as exc:
        raise HTTPException(status_code=400, detail=str(exc)) from exc


@app.post("/api/profiles/select")
async def api_profiles_select(req: ProfileSelectRequest) -> Dict[str, Any]:
    try:
        st = profile_manager.select(req.profile_id)
        _apply_active_profile()
        return st
    except KeyError as exc:
        raise HTTPException(status_code=404, detail=str(exc)) from exc


@app.post("/api/profiles/calibrate")
async def api_profiles_calibrate(req: ProfileCalibrateRequest) -> Dict[str, Any]:
    st = profile_manager.update_calibration(
        focus_baseline=req.focus_baseline,
        calm_baseline=req.calm_baseline,
        focus_threshold=req.focus_threshold,
        neutral_tilt=req.neutral_tilt,
    )
    _apply_active_profile()
    return st


# --- System Info, Update Checker, Linux App Menu Installer & Optional Local Ollama Narrator ---
@app.get("/api/system/info")
async def api_system_info() -> Dict[str, Any]:
    desktop_file = Path.home() / ".local" / "share" / "applications" / "brain-museum-studio.desktop"
    return {
        "version": __version__,
        "platform": sys.platform,
        "appimage": os.environ.get("APPIMAGE") or "",
        "desktop_installed": desktop_file.is_file(),
    }


@app.post("/api/system/install-desktop")
async def api_system_install_desktop() -> Dict[str, Any]:
    if not sys.platform.startswith("linux"):
        raise HTTPException(status_code=400, detail="Desktop shortcut installer is for Linux")
    exec_target = os.environ.get("APPIMAGE") or str(DATA_ROOT / "run.sh")
    apps_dir = Path.home() / ".local" / "share" / "applications"
    icons_dir = Path.home() / ".local" / "share" / "icons" / "hicolor" / "256x256" / "apps"
    apps_dir.mkdir(parents=True, exist_ok=True)
    icons_dir.mkdir(parents=True, exist_ok=True)

    icon_src = STATIC_DIR / "icon.png"
    icon_dst = icons_dir / "brain-museum-studio.png"
    if icon_src.is_file():
        shutil.copy2(icon_src, icon_dst)

    desktop_entry = (
        "[Desktop Entry]\n"
        "Type=Application\n"
        "Name=Brain Museum Studio\n"
        "Comment=Muse 2 / Muse S EEG Studio, 3D Brain, Neuro Lab, Games & Meditation\n"
        f'Exec="{exec_target}"\n'
        f"Icon={icon_dst}\n"
        "Categories=Science;Education;Utility;\n"
        "Terminal=false\n"
        "StartupNotify=true\n"
    )
    desktop_path = apps_dir / "brain-museum-studio.desktop"
    desktop_path.write_text(desktop_entry, encoding="utf-8")
    desktop_path.chmod(0o755)
    return {"ok": True, "path": str(desktop_path), "exec": exec_target}


def _ver_tuple(v: str) -> tuple[int, ...]:
    nums = []
    for part in v.lstrip("v").split("-")[0].split("."):
        try:
            nums.append(int(part))
        except ValueError:
            nums.append(0)
    return tuple(nums)


@app.get("/api/system/check-update")
async def api_system_check_update() -> Dict[str, Any]:
    url = "https://api.github.com/repos/petebiggam357/brain-museum-studio/releases?per_page=1"
    try:
        req = urllib.request.Request(url, headers={"User-Agent": f"BrainMuseumStudio/{__version__}"})
        with urllib.request.urlopen(req, timeout=2.5) as resp:
            items = json.loads(resp.read().decode("utf-8"))
        if items:
            latest_tag = str(items[0].get("tag_name", ""))
            latest_clean = latest_tag.lstrip("v")
            is_newer = bool(latest_clean) and (_ver_tuple(latest_clean) > _ver_tuple(__version__))
            return {
                "current": __version__,
                "latest_tag": latest_tag,
                "update_available": is_newer,
                "release_url": items[0].get("html_url", "https://github.com/petebiggam357/brain-museum-studio/releases"),
            }
    except Exception:
        pass
    return {"current": __version__, "latest_tag": "", "update_available": False, "release_url": ""}


_MATRIX_FALLBACK_CUES: Dict[str, list[str]] = {
    "en": [
        "Slow your breath — watch the falling code settle into stillness.",
        "Notice the quiet space between thoughts as Alpha waves rise.",
        "Steady attention sharpens the signal; release tension in your jaw.",
        "Relax into the rhythm — clarity comes without forcing.",
    ],
    "es": [
        "Respira lento — observa cómo el código se aquieta en calma.",
        "Siente el espacio silencioso entre pensamientos al subir tu ritmo Alfa.",
        "Atención serena aclara la señal; relaja la mandíbula y los hombros.",
        "Fluye con el ritmo — la claridad llega sin esfuerzo.",
    ],
    "ja": [
        "ゆっくり呼吸して、流れるコードの静けさを感じましょう。",
        "アルファ波が高まるにつれ、思考の合間の静寂に気づきます。",
        "肩と顎の力を抜き、穏やかな集中を保ちましょう。",
        "力まずにリズムへ委ねると、意識が澄み渡ります。",
    ],
}


@app.post("/api/matrix/narrate")
async def api_matrix_narrate(req: MatrixNarrateRequest) -> Dict[str, Any]:
    lang = req.language if req.language in _MATRIX_FALLBACK_CUES else "en"
    if req.use_ollama:
        lang_name = {"en": "English", "es": "Spanish", "ja": "Japanese"}[lang]
        prompt = (
            f"You are a calm sci-fi mindfulness coach in a Matrix-themed neurofeedback visualizer. "
            f"User EEG telemetry: Focus={req.focus:.0f}/100, Calm={req.calm:.0f}/100, "
            f"Alpha={req.alpha:.0f}%, Theta={req.theta:.0f}%. "
            f"Write ONE short, grounded, encouraging mindfulness cue (max 16 words) in {lang_name}."
        )
        try:
            body = json.dumps({"model": req.model, "prompt": prompt, "stream": False}).encode("utf-8")
            http_req = urllib.request.Request(
                "http://127.0.0.1:11434/api/generate",
                data=body,
                headers={"Content-Type": "application/json"},
                method="POST",
            )
            with urllib.request.urlopen(http_req, timeout=3.0) as resp:
                out = json.loads(resp.read().decode("utf-8"))
            text = str(out.get("response", "")).strip().splitlines()[0][:140]
            if text:
                return {"source": f"ollama:{req.model}", "cue": text, "language": lang}
        except Exception:
            pass

    pool = _MATRIX_FALLBACK_CUES[lang]
    idx = int((req.focus + req.calm) / 15) % len(pool)
    return {"source": "built-in", "cue": pool[idx], "language": lang}


# --- Closed-Loop AI Neuro-Coach & Antigravity Control Endpoints ---
@app.get("/api/ai/status")
async def api_ai_status() -> Dict[str, Any]:
    return ai_coach.status()


@app.post("/api/ai/config")
async def api_ai_config(payload: Dict[str, Any]) -> Dict[str, Any]:
    return ai_coach.configure(payload)


@app.post("/api/ai/step")
async def api_ai_step() -> Dict[str, Any]:
    dec = await asyncio.to_thread(ai_coach.step)
    if dec.get("action", {}).get("lab_focus_threshold") is not None:
        neuro_lab.focus_threshold = float(dec["action"]["lab_focus_threshold"])
    return dec


@app.post("/api/ai/adjust")
async def api_ai_adjust(payload: Dict[str, Any]) -> Dict[str, Any]:
    source = str(payload.get("source") or "antigravity_mcp")
    dec = ai_coach.apply_direct_adjustment(payload, source=source)
    if dec.get("action", {}).get("lab_focus_threshold") is not None:
        neuro_lab.focus_threshold = float(dec["action"]["lab_focus_threshold"])
    return dec


@app.get("/api/ai/log.csv")
async def api_ai_log_csv() -> PlainTextResponse:
    return PlainTextResponse(
        ai_coach.export_audit_csv(),
        media_type="text/csv",
        headers={"Content-Disposition": 'attachment; filename="brain_museum_ai_audit.csv"'},
    )


# --- Structured Neuro-Training Programs ---
@app.get("/api/trainer/status")
async def api_trainer_status() -> Dict[str, Any]:
    return neuro_trainer.status()


@app.post("/api/trainer/start")
async def api_trainer_start(payload: Dict[str, Any]) -> Dict[str, Any]:
    return neuro_trainer.start(
        program_id=str(payload.get("program_id") or "calm_stress_relief"),
        duration_min=float(payload.get("duration_min") or 10.0),
        pre_checkin=payload.get("pre_checkin"),
    )


@app.post("/api/trainer/stop")
async def api_trainer_stop() -> Dict[str, Any]:
    return neuro_trainer.stop()


@app.post("/api/trainer/pathway")
async def api_trainer_pathway() -> Dict[str, Any]:
    return neuro_trainer.record_pathway()


@app.post("/api/trainer/post-checkin")
async def api_trainer_post_checkin(payload: Dict[str, Any]) -> Dict[str, Any]:
    return neuro_trainer.save_post_checkin(payload)


@app.get("/api/trainer/history")
async def api_trainer_history() -> Dict[str, Any]:
    return {"history": neuro_trainer.history[-50:]}


# --- Longitudinal Analytics & Printable Report ---
@app.get("/api/analytics/overview")
async def api_analytics_overview() -> Dict[str, Any]:
    return build_overview(neuro_trainer.history, recorder.list_recordings())


@app.get("/api/analytics/report.html")
async def api_analytics_report() -> HTMLResponse:
    overview = build_overview(neuro_trainer.history, recorder.list_recordings())
    return HTMLResponse(content=render_printable_report_html(overview))


# --- Clinical EDF+ Recording Export ---
@app.get("/api/recordings/{filename}/edf")
async def api_recording_edf(filename: str) -> Response:
    safe_name = Path(filename).name
    target = RECORDINGS_DIR / safe_name
    if not target.exists() or target.suffix.lower() != ".csv":
        raise HTTPException(status_code=404, detail="CSV recording not found")
    edf_bytes = await asyncio.to_thread(csv_file_to_edf_bytes, target)
    return Response(
        content=edf_bytes,
        media_type="application/octet-stream",
        headers={"Content-Disposition": f'attachment; filename="{target.stem}.edf"'},
    )


# --- Universal External Headset OSC/UDP Input ---
class OscInputRequest(BaseModel):
    enabled: bool = True
    port: int = 5001


@app.post("/api/osc/input")
async def api_osc_input(req: OscInputRequest) -> Dict[str, Any]:
    global _osc_in_task
    if _osc_in_task is not None:
        _osc_in_task.cancel()
        _osc_in_task = None
    _osc_in_state["enabled"] = False
    _osc_in_state["port"] = max(1024, min(65535, int(req.port)))

    if req.enabled:
        import socket as _sock

        port = _osc_in_state["port"]
        sock = _sock.socket(_sock.AF_INET, _sock.SOCK_DGRAM)
        sock.setsockopt(_sock.SOL_SOCKET, _sock.SO_REUSEADDR, 1)
        try:
            sock.bind(("0.0.0.0", port))
            sock.setblocking(False)
        except OSError as exc:
            sock.close()
            raise HTTPException(status_code=400, detail=f"Cannot bind UDP port {port}: {exc}") from exc

        async def _rx_loop() -> None:
            loop = asyncio.get_running_loop()
            try:
                while True:
                    data = await loop.sock_recv(sock, 2048)
                    parsed = decode_osc_eeg_packet(data)
                    if parsed is not None:
                        _osc_in_state["packets_received"] += 1
                        for ch, val in zip(("TP9", "AF7", "AF8", "TP10"), parsed):
                            dsp.push_eeg(ch, [val])
                            recorder.write_eeg(ch, [val])
            except asyncio.CancelledError:
                pass
            finally:
                sock.close()

        _osc_in_state["enabled"] = True
        _osc_in_task = asyncio.create_task(_rx_loop())

    return dict(_osc_in_state)


# --- WebSocket ---
@app.websocket("/ws")
async def websocket_endpoint(ws: WebSocket) -> None:
    await ws.accept()
    ws_clients.add(ws)
    try:
        while True:
            await ws.receive_text()
    except WebSocketDisconnect:
        ws_clients.discard(ws)
    except Exception:
        ws_clients.discard(ws)
