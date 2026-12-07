/**
 * Brain Museum Studio — AI-Guided Neuro-Training Programs UI & Progress Tracker
 */
(() => {
  const ui = {
    selProgram: document.getElementById("sel-train-program"),
    selDuration: document.getElementById("sel-train-duration"),
    preCalm: document.getElementById("rng-pre-calm"),
    preMood: document.getElementById("rng-pre-mood"),
    preClarity: document.getElementById("rng-pre-clarity"),
    btnStart: document.getElementById("btn-train-start"),
    btnStop: document.getElementById("btn-train-stop"),
    notice: document.getElementById("train-wellness-notice"),
    phaseBadge: document.getElementById("train-phase-badge"),
    timerReadout: document.getElementById("train-timer"),
    scoreReadout: document.getElementById("train-score-readout"),
    rewardReadout: document.getElementById("train-reward-readout"),
    biomarkersReadout: document.getElementById("train-biomarkers-readout"),
    cueText: document.getElementById("train-cue-text"),
    debriefCard: document.getElementById("train-debrief-card"),
    debriefText: document.getElementById("train-debrief-text"),
    postCalm: document.getElementById("rng-post-calm"),
    postMood: document.getElementById("rng-post-mood"),
    postClarity: document.getElementById("rng-post-clarity"),
    postNote: document.getElementById("inp-post-note"),
    btnSavePost: document.getElementById("btn-train-save-post"),
    historyCanvas: document.getElementById("train-history-canvas"),
    historyList: document.getElementById("train-history-list"),
  };
  if (!ui.selProgram) return;

  let programsMap = {};
  let lastCompletedId = null;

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

  function updateNotice() {
    const p = programsMap[ui.selProgram.value];
    if (ui.notice && p) {
      ui.notice.textContent = `${p.subtitle} · Landmark: ${p.landmark} · ${p.wellness_notice}`;
    }
  }
  ui.selProgram.addEventListener("change", updateNotice);

  function fmtTime(sec) {
    const s = Math.max(0, Math.round(sec || 0));
    const m = Math.floor(s / 60);
    const r = s % 60;
    return `${String(m).padStart(2, "0")}:${String(r).padStart(2, "0")}`;
  }

  function drawHistory(history) {
    const c = ui.historyCanvas;
    if (!c) return;
    const ctx = c.getContext("2d");
    const w = (c.width = Math.max(480, c.clientWidth || 560));
    const h = (c.height = 120);
    ctx.fillStyle = "#080b14";
    ctx.fillRect(0, 0, w, h);

    const items = (history || []).slice(-16);
    if (!items.length) {
      ctx.fillStyle = "#6e7380";
      ctx.font = "500 13px -apple-system, BlinkMacSystemFont, Inter, sans-serif";
      ctx.fillText("Complete a guided Neuro-Training session to plot your multi-week Reward Rate & Biomarker Progress", 18, h / 2 + 4);
      return;
    }

    // Target 65-75% optimal operant band
    const y75 = h - 18 - 0.75 * (h - 36);
    const y65 = h - 18 - 0.65 * (h - 36);
    ctx.fillStyle = "rgba(48, 209, 88, 0.12)";
    ctx.fillRect(16, y75, w - 32, y65 - y75);

    ctx.strokeStyle = "#30d5c8";
    ctx.lineWidth = 2.5;
    ctx.beginPath();
    items.forEach((it, idx) => {
      const x = 24 + (items.length === 1 ? (w - 48) / 2 : (idx / (items.length - 1)) * (w - 48));
      const y = h - 18 - (Math.min(100, Math.max(0, it.reward_rate_pct || 0)) / 100) * (h - 36);
      if (idx === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
    });
    ctx.stroke();

    items.forEach((it, idx) => {
      const x = 24 + (items.length === 1 ? (w - 48) / 2 : (idx / (items.length - 1)) * (w - 48));
      const y = h - 18 - (Math.min(100, Math.max(0, it.reward_rate_pct || 0)) / 100) * (h - 36);
      ctx.fillStyle = "#ffffff";
      ctx.beginPath(); ctx.arc(x, y, 3.8, 0, Math.PI * 2); ctx.fill();
    });

    if (ui.historyList) {
      ui.historyList.innerHTML = "";
      for (const it of items.slice().reverse().slice(0, 8)) {
        const li = document.createElement("li");
        const sign = (it.delta_score || 0) >= 0 ? "+" : "";
        const dt = new Date((it.ts || 0) * 1000).toLocaleDateString();
        li.innerHTML = `<span><strong>${it.program_title}</strong> <small class="muted">Delta ${sign}${it.delta_score} · Reward ${it.reward_rate_pct}% · ${it.pathways_activated} pathways</small></span><span class="muted mono">${dt}</span>`;
        ui.historyList.appendChild(li);
      }
    }
  }

  function renderLive(live) {
    if (!live) return;
    const active = live.phase && live.phase !== "idle" && live.phase !== "complete";
    if (ui.phaseBadge) {
      ui.phaseBadge.textContent = live.phase.toUpperCase();
      ui.phaseBadge.className = live.in_reward ? "pill-chip on" : "pill-chip";
    }
    if (ui.timerReadout) ui.timerReadout.textContent = fmtTime(live.remaining_sec);
    if (ui.scoreReadout) {
      const sign = (live.delta_vs_baseline || 0) >= 0 ? "+" : "";
      ui.scoreReadout.textContent = `Score ${Math.round(live.live_score)} / Target ${Math.round(live.target_threshold)} (${sign}${live.delta_vs_baseline})`;
    }
    if (ui.rewardReadout) {
      ui.rewardReadout.textContent = `Reward ${Math.round(live.reward_rate_pct || 0)}% (Opt 65–75%) · Pathways ${live.pathways_activated || 0}`;
    }
    if (ui.cueText && live.cue) ui.cueText.textContent = live.cue;
    if (ui.btnStart) ui.btnStart.disabled = active;
    if (ui.btnStop) ui.btnStop.disabled = !active;

    if (live.phase === "complete" && live.last_completed && live.last_completed.id !== lastCompletedId) {
      lastCompletedId = live.last_completed.id;
      if (ui.debriefText) ui.debriefText.textContent = live.last_completed.debrief || "";
      ui.debriefCard?.classList.remove("hidden");
      refreshStatus();
      window.BrainMuseumOnboarding?.refreshAnalytics?.();
    }
  }

  async function refreshStatus() {
    try {
      const st = await api("/api/trainer/status");
      for (const p of st.programs || []) programsMap[p.id] = p;
      updateNotice();
      renderLive(st.live);
      drawHistory(st.history || []);
      window.BrainMuseumOnboarding?.refreshAnalytics?.();
    } catch (_) {}
  }

  ui.btnStart?.addEventListener("click", async () => {
    try {
      ui.debriefCard?.classList.add("hidden");
      const st = await api("/api/trainer/start", "POST", {
        program_id: ui.selProgram.value,
        duration_min: Number(ui.selDuration?.value || 10),
        pre_checkin: {
          calm: Number(ui.preCalm?.value || 3),
          mood: Number(ui.preMood?.value || 3),
          clarity: Number(ui.preClarity?.value || 3),
        },
      });
      renderLive(st.live);
    } catch (e) {
      alert(`Trainer start failed: ${e.message}`);
    }
  });

  ui.btnStop?.addEventListener("click", async () => {
    try {
      const st = await api("/api/trainer/stop", "POST");
      renderLive(st.live);
      drawHistory(st.history || []);
    } catch (_) {}
  });

  ui.btnSavePost?.addEventListener("click", async () => {
    try {
      const st = await api("/api/trainer/post-checkin", "POST", {
        calm: Number(ui.postCalm?.value || 4),
        mood: Number(ui.postMood?.value || 4),
        clarity: Number(ui.postClarity?.value || 4),
        note: ui.postNote?.value || "",
      });
      drawHistory(st.history || []);
      ui.debriefCard?.classList.add("hidden");
      if (ui.postNote) ui.postNote.value = "";
    } catch (_) {}
  });

  refreshStatus();

  window.BrainMuseumTrainer = {
    onFrame(frame) {
      if (frame.trainer) renderLive(frame.trainer);
      const m = frame.metrics || {};
      if (ui.biomarkersReadout && m.faa != null) {
        ui.biomarkersReadout.textContent = `FAA ${m.faa >= 0 ? "+" : ""}${Number(m.faa).toFixed(2)} · TBR ${Number(m.tbr || 0).toFixed(2)} · Hi-Beta ${Math.round(m.high_beta || 0)}%`;
      }
    },
  };
})();
