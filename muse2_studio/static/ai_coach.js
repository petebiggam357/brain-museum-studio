/**
 * Brain Museum Studio — Closed-Loop Adaptive AI Neuro-Coach,
 * Adaptive Deep-Work Flow Audio, Nap/Sleep Hypnogram Lab, & External OSC Input
 */
(() => {
  const ui = {
    livePill: document.getElementById("ai-live-pill"),
    selGoal: document.getElementById("sel-ai-goal"),
    inpCustomGoal: document.getElementById("inp-ai-custom-goal"),
    selProvider: document.getElementById("sel-ai-provider"),
    inpModel: document.getElementById("inp-ai-model"),
    inpUrl: document.getElementById("inp-ai-url"),
    inpKey: document.getElementById("inp-ai-key"),
    selInterval: document.getElementById("sel-ai-interval"),
    chkBinaural: document.getElementById("chk-ai-binaural"),
    chkBreath: document.getElementById("chk-ai-breath"),
    chkLab: document.getElementById("chk-ai-lab"),
    chkMatrix: document.getElementById("chk-ai-matrix"),
    chkGame: document.getElementById("chk-ai-game"),
    btnToggle: document.getElementById("btn-ai-toggle"),
    btnStep: document.getElementById("btn-ai-step"),
    statusBadge: document.getElementById("ai-coach-status"),
    decisionList: document.getElementById("ai-decision-list"),
    // OSC Input
    oscInPort: document.getElementById("osc-in-port"),
    btnOscIn: document.getElementById("btn-osc-in-toggle"),
    oscInStatus: document.getElementById("osc-in-status"),
    // Deep-Work Adaptive Flow Audio
    chkFlowAudio: document.getElementById("chk-pomo-flow-audio"),
    flowHint: document.getElementById("pomo-flow-hint"),
    // Nap & Sleep Staging Lab
    btnSleepToggle: document.getElementById("btn-sleep-toggle"),
    chkSleepWake: document.getElementById("chk-sleep-wake"),
    sleepBadge: document.getElementById("sleep-stage-badge"),
    sleepCanvas: document.getElementById("sleep-hypno-canvas"),
    sleepSummary: document.getElementById("sleep-summary"),
  };

  let aiEnabled = false;
  let lastAppliedSeq = 0;
  let oscInEnabled = false;

  async function api(url, method = "GET", body = null) {
    const opts = { method, headers: {} };
    if (body !== null) {
      opts.headers["Content-Type"] = "application/json";
      opts.body = JSON.stringify(body);
    }
    const res = await fetch(url, opts);
    if (!res.ok) throw new Error(await res.text());
    return res.json();
  }

  function applyDecisionToActuators(dec) {
    if (!dec || !dec.action) return;
    const act = dec.action;
    if (act.binaural_beat_hz != null || act.binaural_carrier_hz != null || act.breath_pattern || act.cue) {
      window.BrainMuseumMeditation?.applyAdaptive(act);
    }
    if (act.matrix_protocol || act.matrix_glyphs || act.cue) {
      window.BrainMuseumMatrix?.applyAdaptive(act);
    }
    if (act.game_speed_scale != null) {
      window.BrainMuseumGame?.applyAdaptive(act);
    }
    if (act.lab_focus_threshold != null) {
      const rng = document.getElementById("rng-lab-thresh");
      const val = document.getElementById("val-lab-thresh");
      if (rng) rng.value = String(Math.round(act.lab_focus_threshold));
      if (val) val.textContent = String(Math.round(act.lab_focus_threshold));
    }
  }

  function formatDelta(act) {
    const parts = [];
    if (act.binaural_beat_hz != null) parts.push(`Beat ${act.binaural_beat_hz} Hz`);
    if (act.breath_pattern) parts.push(`Breath ${act.breath_pattern}`);
    if (act.lab_focus_threshold != null) parts.push(`Thresh ${act.lab_focus_threshold}`);
    if (act.matrix_protocol) parts.push(`Matrix ${act.matrix_protocol}`);
    if (act.game_speed_scale != null) parts.push(`Speed ${act.game_speed_scale}×`);
    return parts.join(" · ") || "Observation";
  }

  function prependDecision(dec) {
    if (!ui.decisionList || !dec) return;
    const li = document.createElement("li");
    const t = new Date((dec.ts || Date.now() / 1000) * 1000).toLocaleTimeString([], { hour12: false });
    const act = dec.action || {};
    li.innerHTML = `
      <span>
        <span class="tag marker">${dec.source || "ai"}</span>
        <strong>${formatDelta(act)}</strong>
        <small class="muted">${act.reasoning || act.cue || ""}</small>
      </span>
      <span class="muted mono">${t}</span>`;
    ui.decisionList.prepend(li);
    while (ui.decisionList.children.length > 25) ui.decisionList.removeChild(ui.decisionList.lastChild);
  }

  function renderAiStatus(st) {
    if (!st || !st.config) return;
    aiEnabled = !!st.config.enabled;
    if (ui.btnToggle) {
      ui.btnToggle.textContent = aiEnabled ? "Pause Closed-Loop" : "Start Closed-Loop";
      ui.btnToggle.className = aiEnabled ? "btn good small" : "btn primary small";
    }
    if (ui.statusBadge) {
      ui.statusBadge.textContent = aiEnabled ? `ACTIVE · ${st.config.provider.toUpperCase()}` : "Paused";
      ui.statusBadge.className = aiEnabled ? "pill-chip on" : "pill-chip";
    }
    if (ui.livePill) {
      ui.livePill.classList.toggle("hidden", !aiEnabled && !st.latest_decision);
      const goalLbl = (st.config.goal || "ai").replace(/_/g, " ");
      ui.livePill.textContent = aiEnabled ? `AI Coach · ${goalLbl}` : "AI Coach · Manual";
    }
  }

  function collectConfig(enabledOverride = null) {
    return {
      enabled: enabledOverride !== null ? enabledOverride : aiEnabled,
      goal: ui.selGoal?.value || "deep_alpha_stillness",
      custom_goal: ui.inpCustomGoal?.value || "",
      provider: ui.selProvider?.value || "auto",
      model: ui.inpModel?.value || "llama3.2:1b",
      base_url: ui.inpUrl?.value || "http://127.0.0.1:11434",
      api_key: ui.inpKey?.value || "",
      interval_sec: Number(ui.selInterval?.value || 12),
      allow_binaural: !!ui.chkBinaural?.checked,
      allow_breath: !!ui.chkBreath?.checked,
      allow_lab_threshold: !!ui.chkLab?.checked,
      allow_matrix: !!ui.chkMatrix?.checked,
      allow_game: !!ui.chkGame?.checked,
    };
  }

  ui.btnToggle?.addEventListener("click", async () => {
    try {
      const st = await api("/api/ai/config", "POST", collectConfig(!aiEnabled));
      renderAiStatus(st);
    } catch (e) {
      alert(`AI Coach: ${e.message}`);
    }
  });

  ui.btnStep?.addEventListener("click", async () => {
    ui.btnStep.disabled = true;
    try {
      await api("/api/ai/config", "POST", collectConfig(aiEnabled));
      const dec = await api("/api/ai/step", "POST");
      if (dec.seq && dec.seq > lastAppliedSeq) {
        lastAppliedSeq = dec.seq;
        applyDecisionToActuators(dec);
        prependDecision(dec);
      }
      const st = await api("/api/ai/status");
      renderAiStatus(st);
    } catch (e) {
      alert(`AI Step failed: ${e.message}`);
    } finally {
      ui.btnStep.disabled = false;
    }
  });

  // --- Universal External Headset OSC Input ---
  ui.btnOscIn?.addEventListener("click", async () => {
    try {
      const port = Number(ui.oscInPort?.value || 5001);
      const st = await api("/api/osc/input", "POST", { enabled: !oscInEnabled, port });
      oscInEnabled = !!st.enabled;
      ui.btnOscIn.textContent = oscInEnabled ? "Stop OSC Input" : "Listen OSC Input";
      ui.btnOscIn.className = oscInEnabled ? "btn good small" : "btn tonal small";
      if (ui.oscInStatus) {
        ui.oscInStatus.textContent = oscInEnabled ? `Listening UDP :${st.port} (${st.packets_received} pkts)` : "Off";
      }
    } catch (e) {
      alert(`OSC Input: ${e.message}`);
    }
  });

  // --- Adaptive Deep-Work Flow Audio (Brown Noise + 15 Hz SMR hum when Focus dips) ---
  let flowCtx = null;
  let flowGain = null;
  let lowFocusSec = 0;
  let strainSec = 0;

  function ensureFlowAudio() {
    if (flowCtx) return;
    const AC = window.AudioContext || window.webkitAudioContext;
    if (!AC) return;
    flowCtx = new AC();
    const buf = flowCtx.createBuffer(1, flowCtx.sampleRate * 2, flowCtx.sampleRate);
    const data = buf.getChannelData(0);
    let last = 0;
    for (let i = 0; i < data.length; i++) {
      const white = Math.random() * 2 - 1;
      data[i] = (last + 0.02 * white) / 1.02;
      last = data[i];
      data[i] *= 2.5;
    }
    const src = flowCtx.createBufferSource();
    src.buffer = buf;
    src.loop = true;
    const filt = flowCtx.createBiquadFilter();
    filt.type = "lowpass";
    filt.frequency.value = 340;
    flowGain = flowCtx.createGain();
    flowGain.gain.value = 0.0;
    src.connect(filt).connect(flowGain).connect(flowCtx.destination);
    src.start();
  }

  ui.chkFlowAudio?.addEventListener("change", () => {
    if (ui.chkFlowAudio.checked) {
      ensureFlowAudio();
      flowCtx?.resume?.();
    } else if (flowGain && flowCtx) {
      flowGain.gain.setTargetAtTime(0.0, flowCtx.currentTime, 0.3);
      if (ui.flowHint) ui.flowHint.textContent = "Adaptive Flow Audio off";
    }
  });

  // --- Nap & Sleep Staging Lab (30-second estimated epochs + Smart Singing-Bowl Wake) ---
  let sleepRunning = false;
  let sleepEpochs = []; // 0=Wake, 1=REM-like, 2=Light, 3=Deep Delta
  let epochStartTs = 0;
  let epochAcc = { delta: 0, theta: 0, alpha: 0, beta: 0, n: 0 };
  let hadDeepSleep = false;
  let wakeTriggered = false;

  const STAGE_NAMES = ["Wake", "REM-like", "Light", "Deep Delta"];
  const STAGE_COLORS = ["#ff9f0a", "#bf5af2", "#30d5c8", "#0a84ff"];

  function drawHypnogram() {
    const c = ui.sleepCanvas;
    if (!c) return;
    const ctx = c.getContext("2d");
    const w = (c.width = Math.max(480, c.clientWidth || 560));
    const h = (c.height = 120);
    ctx.fillStyle = "#080b14";
    ctx.fillRect(0, 0, w, h);

    // Horizontal stage guide lines
    ctx.font = "500 11px -apple-system, BlinkMacSystemFont, Inter, sans-serif";
    for (let s = 0; s < 4; s++) {
      const y = 20 + s * 28;
      ctx.strokeStyle = "rgba(255,255,255,0.08)";
      ctx.beginPath(); ctx.moveTo(72, y); ctx.lineTo(w - 12, y); ctx.stroke();
      ctx.fillStyle = STAGE_COLORS[s];
      ctx.fillText(STAGE_NAMES[s], 8, y + 4);
    }

    if (!sleepEpochs.length) {
      ctx.fillStyle = "#6e7380";
      ctx.fillText("Start Nap / Sleep Lab to plot 30s estimated stages (Wake · REM-like · Light · Deep)", 82, h / 2 + 4);
      return;
    }

    const plotW = w - 88;
    const stepX = plotW / Math.max(1, sleepEpochs.length);
    for (let i = 0; i < sleepEpochs.length; i++) {
      const st = sleepEpochs[i];
      const x = 74 + i * stepX;
      const y = 20 + st * 28;
      ctx.fillStyle = STAGE_COLORS[st];
      ctx.fillRect(x, y - 6, Math.max(4, stepX - 1), 12);
    }
  }
  drawHypnogram();

  ui.btnSleepToggle?.addEventListener("click", () => {
    sleepRunning = !sleepRunning;
    ui.btnSleepToggle.textContent = sleepRunning ? "Stop Sleep Lab" : "Start Nap / Sleep Lab";
    ui.btnSleepToggle.className = sleepRunning ? "btn danger small" : "btn primary small";
    if (sleepRunning) {
      sleepEpochs = [];
      epochStartTs = performance.now();
      epochAcc = { delta: 0, theta: 0, alpha: 0, beta: 0, n: 0 };
      hadDeepSleep = false;
      wakeTriggered = false;
      drawHypnogram();
    }
  });

  // --- Initial Status Load ---
  api("/api/ai/status").then((st) => {
    renderAiStatus(st);
    for (const d of (st.audit_log || []).slice().reverse()) {
      prependDecision(d);
      if (d.seq > lastAppliedSeq) lastAppliedSeq = d.seq;
    }
  }).catch(() => {});

  window.BrainMuseumAI = {
    onFrame(frame) {
      // 1. Apply any new Closed-Loop AI or Antigravity MCP decision
      const ai = frame.ai_coach;
      if (ai) {
        aiEnabled = !!ai.enabled;
        if (ai.decision_seq && ai.decision_seq > lastAppliedSeq && ai.latest_decision) {
          lastAppliedSeq = ai.decision_seq;
          applyDecisionToActuators(ai.latest_decision);
          prependDecision(ai.latest_decision);
        }
        if (ui.livePill && (aiEnabled || ai.latest_decision)) {
          ui.livePill.classList.remove("hidden");
          const goalLbl = (ai.goal || "ai").replace(/_/g, " ");
          ui.livePill.textContent = aiEnabled ? `AI Coach · ${goalLbl}` : "AI Coach · Synced";
        }
      }

      const m = frame.metrics || {};
      const rel = frame.bands?.relative || {};

      // 2. Adaptive Deep-Work Flow Audio (0.05s per frame)
      if (ui.chkFlowAudio?.checked && flowGain && flowCtx) {
        const focus = m.focus || 0;
        const beta = rel.beta || 0;
        const hrv = m.hrv_rmssd_ms;
        if (focus < 42) lowFocusSec += 0.05;
        else lowFocusSec = Math.max(0, lowFocusSec - 0.1);

        if (beta > 34 && hrv != null && hrv < 28) strainSec += 0.05;
        else strainSec = Math.max(0, strainSec - 0.1);

        if (strainSec > 25) {
          flowGain.gain.setTargetAtTime(0.06, flowCtx.currentTime, 0.5);
          if (ui.flowHint) ui.flowHint.textContent = "High strain detected — take a 60s Coherent Breath reset";
        } else if (lowFocusSec > 20) {
          flowGain.gain.setTargetAtTime(0.14, flowCtx.currentTime, 0.8);
          if (ui.flowHint) ui.flowHint.textContent = "Focus dipped — gentle brown noise active";
        } else {
          flowGain.gain.setTargetAtTime(0.0, flowCtx.currentTime, 0.8);
          if (ui.flowHint) ui.flowHint.textContent = "Locked in Flow — audio quiet";
        }
      }

      // 3. Nap & Sleep Staging Lab (30-second epoch classifier)
      if (sleepRunning) {
        epochAcc.delta += rel.delta || 0;
        epochAcc.theta += rel.theta || 0;
        epochAcc.alpha += rel.alpha || 0;
        epochAcc.beta += rel.beta || 0;
        epochAcc.n += 1;

        if (performance.now() - epochStartTs >= 30000 && epochAcc.n > 0) {
          const d = epochAcc.delta / epochAcc.n;
          const th = epochAcc.theta / epochAcc.n;
          const al = epochAcc.alpha / epochAcc.n;
          const be = epochAcc.beta / epochAcc.n;
          let stage = 0; // Wake
          if (d >= 42) stage = 3; // Deep Delta
          else if (th >= 30 && be < 20) stage = 2; // Light
          else if (th >= 22 && al < 22 && be >= 18) stage = 1; // REM-like

          sleepEpochs.push(stage);
          if (sleepEpochs.length > 240) sleepEpochs.shift();
          if (stage === 3) hadDeepSleep = true;

          // Smart Gentle Wake: ring Tibetan bowl when surfacing from Deep -> Light/Wake
          if (ui.chkSleepWake?.checked && hadDeepSleep && !wakeTriggered && (stage === 2 || stage === 0)) {
            wakeTriggered = true;
            window.BrainMuseumMeditation?.ringBell?.();
          }

          if (ui.sleepBadge) ui.sleepBadge.textContent = `Est. Stage: ${STAGE_NAMES[stage]}`;
          if (ui.sleepSummary) {
            const mins = (sleepEpochs.length * 0.5).toFixed(1);
            ui.sleepSummary.textContent = `${mins} min logged · ${wakeTriggered ? "Gentle Wake Chime Fired" : "Experimental EEG estimate (non-medical)"}`;
          }
          drawHypnogram();
          epochStartTs = performance.now();
          epochAcc = { delta: 0, theta: 0, alpha: 0, beta: 0, n: 0 };
        }
      }
    },
  };
})();
