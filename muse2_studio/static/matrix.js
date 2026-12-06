/**
 * Brain Museum Studio — Matrix Neurofeedback Mode (Fullscreen Digital Rain)
 *
 * Reactive sci-fi neurofeedback trainer grounded in real Muse 2 telemetry:
 * - Stillness Bullet-Time: high Calm slows the falling code into floating clarity
 * - ML State Shift: trained Personal ML states shift glyph language & neon color palette
 * - Focus Lock: holding Focus above threshold illuminates a crisp harmonic center glyph
 * - Optional local Ollama narrator (/api/matrix/narrate) with built-in EN / ES / JA fallback
 */
(() => {
  const canvas = document.getElementById("matrix-canvas");
  if (!canvas) return;

  const ui = {
    stage: document.getElementById("matrix-stage"),
    btnFull: document.getElementById("btn-matrix-fullscreen"),
    btnExitFull: document.getElementById("btn-matrix-exit-full"),
    selProtocol: document.getElementById("sel-matrix-protocol"),
    selGlyphs: document.getElementById("sel-matrix-glyphs"),
    chkOllama: document.getElementById("chk-matrix-ollama"),
    selLang: document.getElementById("sel-matrix-lang"),
    hudTop: document.getElementById("matrix-hud-top"),
    hudCue: document.getElementById("matrix-hud-cue"),
  };

  const GLYPHS = {
    katakana: "アイウエオカキクケコサシスセソタチツテトナニヌネノハヒフヘホマミムメモヤユヨラリルレロワヲン0123456789",
    spanish:  "ABCDEFGHIJKLMNÑOPQRSTUVWXYZÁÉÍÓÚ¿¡0123456789CALMAFLUJOLUZMENTE",
    binary:   "01",
    math:     "∑∏∫∂√∞≈≠≤≥±πθαλβγδΩΦΨ0123456789",
  };
  const GLYPH_KEYS = Object.keys(GLYPHS);

  const live = { focus: 40, calm: 40, alpha: 25, theta: 20, inZone: false, mlLabel: "" };
  let columns = [];
  let fontSize = 16;
  let lastNarrationTs = 0;
  let lastMlLabel = "";

  let dims = null;
  function prep() {
    if (dims) return dims;
    const dpr = window.devicePixelRatio || 1;
    const rect = canvas.getBoundingClientRect();
    const w = Math.max(320, Math.floor(rect.width));
    const h = Math.max(220, Math.floor(rect.height));
    if (canvas.width !== Math.floor(w * dpr) || canvas.height !== Math.floor(h * dpr)) {
      canvas.width = Math.floor(w * dpr);
      canvas.height = Math.floor(h * dpr);
    }
    const ctx = canvas.getContext("2d");
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    const cols = Math.ceil(w / fontSize);
    columns = Array.from({ length: cols }, () => ({
      y: Math.random() * h,
      speed: 0.7 + Math.random() * 0.9,
    }));
    dims = { ctx, w, h };
    return dims;
  }

  const invalidate = () => { dims = null; };
  window.addEventListener("resize", invalidate);
  document.addEventListener("fullscreenchange", () => {
    invalidate();
    ui.btnExitFull?.classList.toggle("hidden", !document.fullscreenElement);
  });
  document.querySelectorAll(".seg-tab").forEach((t) => t.addEventListener("click", invalidate));

  ui.btnFull?.addEventListener("click", () => {
    if (!document.fullscreenElement) ui.stage?.requestFullscreen?.().catch(() => {});
    else document.exitFullscreen?.().catch(() => {});
  });
  ui.btnExitFull?.addEventListener("click", () => {
    if (document.fullscreenElement) document.exitFullscreen?.().catch(() => {});
  });

  function cycleGlyphSet() {
    if (!ui.selGlyphs) return;
    const idx = GLYPH_KEYS.indexOf(ui.selGlyphs.value);
    ui.selGlyphs.value = GLYPH_KEYS[(idx + 1) % GLYPH_KEYS.length];
  }

  async function fetchCue() {
    if (!ui.hudCue) return;
    try {
      const res = await fetch("/api/matrix/narrate", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          focus: live.focus,
          calm: live.calm,
          alpha: live.alpha,
          theta: live.theta,
          language: ui.selLang?.value || "en",
          use_ollama: !!ui.chkOllama?.checked,
        }),
      });
      if (res.ok) {
        const data = await res.json();
        ui.hudCue.textContent = data.cue || "";
      }
    } catch (_) {}
  }

  let lastTs = performance.now();
  function loop(now) {
    const dt = Math.min(0.05, (now - lastTs) / 1000);
    lastTs = now;
    const panel = document.getElementById("panel-meditation");
    if (panel && !panel.classList.contains("hidden")) {
      const { ctx, w, h } = prep();
      const protocol = ui.selProtocol?.value || "stillness";
      const chars = GLYPHS[ui.selGlyphs?.value || "katakana"] || GLYPHS.katakana;

      // Bullet-time speed factor: high Calm slows rain smoothly
      const calmNorm = Math.min(1, live.calm / 85);
      const speedMult = protocol === "stillness"
        ? Math.max(0.14, 1.35 - calmNorm * 1.15)
        : protocol === "focus_lock"
          ? (live.inZone ? 0.35 : 1.1)
          : 0.85;

      // Soft translucent trail fade
      ctx.fillStyle = "rgba(4, 9, 10, 0.16)";
      ctx.fillRect(0, 0, w, h);

      // Reactive color shift: Emerald -> Cyan/Gold when target state achieved
      const inTarget = (protocol === "stillness" && live.calm >= 55) || (protocol === "focus_lock" && live.inZone);
      const primaryColor = inTarget
        ? (protocol === "focus_lock" ? "#ff9f0a" : "#30d5c8")
        : "#22c55e";

      ctx.font = `600 ${fontSize}px "SF Mono", "JetBrains Mono", monospace`;
      for (let i = 0; i < columns.length; i++) {
        const col = columns[i];
        col.y += dt * 135 * col.speed * speedMult;
        const ch = chars[Math.floor(Math.random() * chars.length)];
        const x = i * fontSize;
        ctx.fillStyle = primaryColor;
        ctx.fillText(ch, x, col.y);
        // Bright leading glyph
        ctx.fillStyle = "#ecfdf5";
        ctx.fillText(ch, x, col.y);

        if (col.y > h + 20 && Math.random() > 0.94) {
          col.y = -Math.random() * 60;
        }
      }

      // Focus Lock center clarity glyph
      if (protocol === "focus_lock" && live.inZone) {
        ctx.save();
        ctx.strokeStyle = "rgba(255, 159, 10, 0.7)";
        ctx.lineWidth = 2;
        ctx.beginPath();
        ctx.arc(w / 2, h / 2, 46 + Math.sin(now * 0.004) * 5, 0, Math.PI * 2);
        ctx.stroke();
        ctx.fillStyle = "#fef3c7";
        ctx.font = "700 14px -apple-system, BlinkMacSystemFont, Inter, sans-serif";
        ctx.textAlign = "center";
        ctx.fillText("FOCUS LOCKED", w / 2, h / 2 + 5);
        ctx.restore();
      }

      if (now - lastNarrationTs > 22000) {
        lastNarrationTs = now;
        fetchCue();
      }
    }
    requestAnimationFrame(loop);
  }
  requestAnimationFrame(loop);

  window.BrainMuseumMatrix = {
    onFrame(frame) {
      if (frame.metrics) { live.focus = frame.metrics.focus || 0; live.calm = frame.metrics.calm || 0; }
      if (frame.bands?.relative) { live.alpha = frame.bands.relative.alpha || 0; live.theta = frame.bands.relative.theta || 0; }
      if (frame.lab) live.inZone = !!frame.lab.in_zone;

      // ML State Shift protocol: switch glyph language automatically when Personal ML state changes
      const mlLbl = frame.ml_prediction?.label || "";
      if (mlLbl && mlLbl !== lastMlLabel && ui.selProtocol?.value === "ml_shift") {
        lastMlLabel = mlLbl;
        cycleGlyphSet();
      }
      live.mlLabel = mlLbl;

      for (const ev of frame.events || []) {
        if (ev.kind === "double_blink" || ev.kind === "jaw_clench") {
          cycleGlyphSet();
        }
      }

      if (ui.hudTop) {
        const mlTxt = mlLbl ? ` · ML: ${mlLbl}` : "";
        ui.hudTop.textContent = `Calm ${Math.round(live.calm)} · Focus ${Math.round(live.focus)} · Glyphs: ${(ui.selGlyphs?.value || "katakana").toUpperCase()}${mlTxt}`;
      }
    },
    applyAdaptive(action) {
      if (!action) return;
      if (action.matrix_protocol && ui.selProtocol) ui.selProtocol.value = action.matrix_protocol;
      if (action.matrix_glyphs && ui.selGlyphs) ui.selGlyphs.value = action.matrix_glyphs;
      if (action.cue && ui.hudCue) ui.hudCue.textContent = action.cue;
    },
  };
})();
