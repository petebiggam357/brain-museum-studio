/**
 * Brain Museum Studio — Guided vs. Neuroscientist Pro Mode,
 * First-Run Welcome Onboarding Modal, & Longitudinal Analytics Dashboard
 */
(() => {
  const ui = {
    btnMode: document.getElementById("btn-mode-toggle"),
    btnOpenWelcome: document.getElementById("btn-open-welcome"),
    modal: document.getElementById("welcome-modal"),
    btnClose: document.getElementById("btn-welcome-close"),
    btnScan: document.getElementById("btn-wel-scan"),
    bleList: document.getElementById("wel-ble-list"),
    btnSim: document.getElementById("btn-wel-sim"),
    modeGuided: document.getElementById("btn-wel-mode-guided"),
    modePro: document.getElementById("btn-wel-mode-pro"),
    coverGuided: document.getElementById("btn-cover-mode-guided"),
    coverPro: document.getElementById("btn-cover-mode-pro"),
    goalBtns: document.querySelectorAll(".wel-goal-btn"),
    // Longitudinal Analytics KPIs
    anaSessions: document.getElementById("ana-sessions"),
    anaMinutes: document.getElementById("ana-minutes"),
    anaReward: document.getElementById("ana-reward"),
    anaPathways: document.getElementById("ana-pathways"),
    anaMoodDelta: document.getElementById("ana-mood-delta"),
  };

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

  // --- 1. Guided vs. Neuroscientist Pro Workspace Mode ---
  let currentMode = localStorage.getItem("bms-ui-mode") || "pro";

  function applyMode(mode) {
    currentMode = mode === "guided" ? "guided" : "pro";
    localStorage.setItem("bms-ui-mode", currentMode);
    document.documentElement.setAttribute("data-ui-mode", currentMode);

    document.querySelectorAll('.seg-tab[data-pro-tab="1"]').forEach((tab) => {
      tab.classList.toggle("hidden", currentMode === "guided");
    });

    // If user is on a Pro tab while switching to Guided, move cleanly to Train
    const activeTab = document.querySelector(".seg-tab.active");
    if (currentMode === "guided" && activeTab?.dataset.proTab === "1") {
      document.querySelector('.seg-tab[data-tab="train"]')?.click();
    }

    if (ui.btnMode) {
      ui.btnMode.textContent = currentMode === "guided" ? "Guided Mode" : "Pro Mode";
      ui.btnMode.className = currentMode === "pro" ? "btn tonal small accent-text" : "btn good small";
    }
    ui.modeGuided?.classList.toggle("active", currentMode === "guided");
    ui.modePro?.classList.toggle("active", currentMode === "pro");
    ui.coverGuided?.classList.toggle("active", currentMode === "guided");
    ui.coverPro?.classList.toggle("active", currentMode === "pro");
  }

  ui.btnMode?.addEventListener("click", () => {
    applyMode(currentMode === "guided" ? "pro" : "guided");
  });
  ui.modeGuided?.addEventListener("click", () => applyMode("guided"));
  ui.modePro?.addEventListener("click", () => applyMode("pro"));
  applyMode(currentMode);

  // --- 2. First-Run Welcome Onboarding Modal ---
  function openWelcome() {
    ui.modal?.classList.remove("hidden");
  }
  function closeWelcome() {
    localStorage.setItem("bms-welcomed", "1");
    ui.modal?.classList.add("hidden");
  }

  ui.btnOpenWelcome?.addEventListener("click", () => {
    document.getElementById("help-modal")?.classList.add("hidden");
    openWelcome();
  });
  ui.btnClose?.addEventListener("click", closeWelcome);
  ui.modal?.addEventListener("click", (e) => {
    if (e.target === ui.modal) closeWelcome();
  });

  ui.btnScan?.addEventListener("click", async () => {
    if (!ui.bleList) return;
    ui.btnScan.disabled = true;
    ui.bleList.innerHTML = '<span class="muted">Scanning Bluetooth LE (4s)…</span>';
    try {
      const res = await api("/api/scan", "GET");
      const devs = res.devices || [];
      if (!devs.length) {
        ui.bleList.innerHTML = '<span class="muted">No Muse found. Power on your headband &amp; close the phone app, or click Instant Simulator.</span>';
      } else {
        ui.bleList.innerHTML = devs.map((d) => (
          `<div class="controls" style="justify-content:space-between;width:100%">
            <span class="mono" style="font-size:0.8rem">${d.name || "Muse"} (${d.rssi || "--"} dBm)</span>
            <button class="btn primary small wel-conn-btn" data-addr="${d.address}" data-name="${d.name || "Muse 2"}">Connect</button>
          </div>`
        )).join("");
        ui.bleList.querySelectorAll(".wel-conn-btn").forEach((btn) => {
          btn.addEventListener("click", async () => {
            btn.disabled = true;
            btn.textContent = "Connecting…";
            try {
              await api("/api/connect/ble", "POST", { address: btn.dataset.addr, name: btn.dataset.name });
              closeWelcome();
              document.querySelector('.seg-tab[data-tab="train"]')?.click();
            } catch (err) {
              btn.disabled = false;
              btn.textContent = "Retry";
              alert(err.message);
            }
          });
        });
      }
    } catch (e) {
      ui.bleList.innerHTML = `<span class="muted">Scan error: ${e.message}</span>`;
    } finally {
      ui.btnScan.disabled = false;
    }
  });

  ui.btnSim?.addEventListener("click", async () => {
    ui.btnSim.disabled = true;
    try {
      await api("/api/connect/sim", "POST", { state: "calm" });
      closeWelcome();
      document.querySelector('.seg-tab[data-tab="train"]')?.click();
    } catch (e) {
      alert(e.message);
    } finally {
      ui.btnSim.disabled = false;
    }
  });

  ui.goalBtns.forEach((btn) => {
    btn.addEventListener("click", async () => {
      const prog = btn.dataset.goal;
      try {
        // Ensure at least Simulator is active if disconnected so user immediately sees live training
        const st = await api("/api/status");
        if (!st.device?.connected) {
          await api("/api/connect/sim", "POST", { state: prog === "executive_function" ? "focus" : "calm" });
        }
        closeWelcome();
        document.querySelector('.seg-tab[data-tab="train"]')?.click();
        if (prog && prog !== "fox_roam") {
          const sel = document.getElementById("sel-train-program");
          if (sel) {
            sel.value = prog;
            sel.dispatchEvent(new Event("change"));
          }
          await api("/api/trainer/start", "POST", { program_id: prog, duration_min: 5.0 });
        }
      } catch (e) {
        alert(e.message);
      }
    });
  });

  // Cover stage provides immediate visual onboarding; Welcome Modal stays accessible via Help -> Welcome Tour or Pair Muse.

  // --- 3. Longitudinal Analytics Dashboard Loader ---
  async function refreshAnalytics() {
    try {
      const ov = await api("/api/analytics/overview");
      if (ui.anaSessions) ui.anaSessions.textContent = String(ov.total_sessions ?? 0);
      if (ui.anaMinutes) ui.anaMinutes.textContent = `${ov.total_minutes ?? 0} min`;
      if (ui.anaReward) ui.anaReward.textContent = `${ov.avg_reward_rate_pct ?? 0}%`;
      if (ui.anaPathways) ui.anaPathways.textContent = String(ov.total_pathways ?? 0);
      if (ui.anaMoodDelta) {
        const mg = ov.avg_mood_gain;
        ui.anaMoodDelta.textContent = mg == null ? "—" : `${mg >= 0 ? "+" : ""}${mg}`;
      }
    } catch (_) {}
  }
  refreshAnalytics();

  window.BrainMuseumOnboarding = {
    openWelcome,
    refreshAnalytics,
    setMode: applyMode,
  };
})();
