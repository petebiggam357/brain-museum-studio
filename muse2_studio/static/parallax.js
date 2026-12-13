/**
 * Brain Museum Studio — 2.5D Parallax Nocturnal Sanctuary Cover & Header Reveal
 */
(() => {
  const stage = document.getElementById("cover-stage");
  if (!stage) return;

  const topbar = document.querySelector(".topbar");
  const brandBtn = document.getElementById("btn-brand-home");
  const layerScene = stage.querySelector(".p-scene");
  const layerTitle = stage.querySelector(".cover-title-wrap");
  const layerMid = stage.querySelector(".p-mid");
  const layerNear = stage.querySelector(".p-near");

  const btnEnter = document.getElementById("btn-cover-enter");
  const btnSim = document.getElementById("btn-cover-sim");
  const btnPair = document.getElementById("btn-cover-pair");
  const btnGuided = document.getElementById("btn-cover-mode-guided");
  const btnPro = document.getElementById("btn-cover-mode-pro");

  const reducedMotionQuery = window.matchMedia("(prefers-reduced-motion: reduce)");
  let reducedMotion = reducedMotionQuery.matches;

  let targetX = 0;
  let targetY = 0;
  let curX = 0;
  let curY = 0;
  let rafId = null;

  function clamp(v, lo, hi) {
    return Math.max(lo, Math.min(hi, v));
  }

  function clearLayerTransforms() {
    [layerScene, layerTitle, layerMid, layerNear].forEach((node) => {
      if (node) node.style.transform = "";
    });
  }

  function updateHeaderReveal() {
    if (!topbar) return;
    const isFocused = document.body.classList.contains("studio-focused");
    const threshold = Math.max(160, stage.offsetHeight * 0.25);
    const shouldReveal = isFocused || window.scrollY > threshold || topbar.contains(document.activeElement);
    topbar.classList.toggle("is-revealed", shouldReveal);
  }

  function applyTransforms() {
    if (reducedMotion || document.body.classList.contains("studio-focused")) {
      clearLayerTransforms();
      return;
    }

    const stageH = Math.max(1, stage.offsetHeight);
    const scrollProgress = clamp(window.scrollY / stageH, 0, 1);

    // Clamped strictly inside 110% x 112% overscan margins
    const px = clamp(curX, -1, 1);
    const py = clamp(curY, -1, 1);

    if (layerScene) {
      const tx = px * -10;
      const ty = py * -7 + scrollProgress * 18;
      layerScene.style.transform = `translate3d(${tx.toFixed(2)}px, ${ty.toFixed(2)}px, 0)`;
    }
    if (layerTitle) {
      const tx = px * -4;
      const ty = py * -4 + scrollProgress * 44;
      layerTitle.style.transform = `translate3d(${tx.toFixed(2)}px, ${ty.toFixed(2)}px, 0)`;
    }
    if (layerMid) {
      const tx = px * 14;
      const ty = py * 9 + scrollProgress * -16;
      layerMid.style.transform = `translate3d(${tx.toFixed(2)}px, ${ty.toFixed(2)}px, 0)`;
    }
    if (layerNear) {
      const tx = px * 22;
      const ty = py * 12 + scrollProgress * -28;
      layerNear.style.transform = `translate3d(${tx.toFixed(2)}px, ${ty.toFixed(2)}px, 0)`;
    }
  }

  function tick() {
    if (reducedMotion || document.body.classList.contains("studio-focused")) {
      rafId = null;
      return;
    }
    curX += (targetX - curX) * 0.08;
    curY += (targetY - curY) * 0.08;
    applyTransforms();

    if (Math.abs(targetX - curX) > 0.002 || Math.abs(targetY - curY) > 0.002) {
      rafId = window.requestAnimationFrame(tick);
    } else {
      rafId = null;
    }
  }

  function scheduleTick() {
    if (reducedMotion || document.body.classList.contains("studio-focused")) return;
    if (rafId === null) {
      rafId = window.requestAnimationFrame(tick);
    }
  }

  window.addEventListener("pointermove", (e) => {
    if (reducedMotion || document.body.classList.contains("studio-focused")) return;
    const w = Math.max(1, window.innerWidth);
    const h = Math.max(1, window.innerHeight);
    targetX = clamp((e.clientX / w - 0.5) * 2, -1, 1);
    targetY = clamp((e.clientY / h - 0.5) * 2, -1, 1);
    scheduleTick();
  }, { passive: true });

  window.addEventListener("scroll", () => {
    updateHeaderReveal();
    applyTransforms();
  }, { passive: true });

  topbar?.addEventListener("focusin", updateHeaderReveal);
  topbar?.addEventListener("focusout", () => {
    setTimeout(updateHeaderReveal, 40);
  });

  const handleMotionPref = (e) => {
    reducedMotion = e.matches;
    if (reducedMotion) {
      targetX = 0;
      targetY = 0;
      curX = 0;
      curY = 0;
      clearLayerTransforms();
    }
  };
  if (typeof reducedMotionQuery.addEventListener === "function") {
    reducedMotionQuery.addEventListener("change", handleMotionPref);
  }

  function enterStudio(targetTab) {
    document.body.classList.add("studio-focused");
    localStorage.setItem("bms-welcomed", "1");
    updateHeaderReveal();
    window.scrollTo({ top: 0, behavior: "auto" });
    if (targetTab) {
      document.querySelector(`.seg-tab[data-tab="${targetTab}"]`)?.click();
    }
    window.dispatchEvent(new Event("resize"));
  }

  function showCover() {
    document.body.classList.remove("studio-focused");
    targetX = 0;
    targetY = 0;
    curX = 0;
    curY = 0;
    window.scrollTo({ top: 0, behavior: reducedMotion ? "auto" : "smooth" });
    updateHeaderReveal();
    applyTransforms();
  }

  btnEnter?.addEventListener("click", () => enterStudio("monitor"));

  btnSim?.addEventListener("click", async () => {
    btnSim.disabled = true;
    try {
      await fetch("/api/connect/sim", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ state: "calm" }),
      });
    } catch (_) {
      // Static demo fallback still navigates cleanly into simulator workspace
    } finally {
      btnSim.disabled = false;
      enterStudio("train");
    }
  });

  btnPair?.addEventListener("click", () => {
    enterStudio("monitor");
    window.BrainMuseumOnboarding?.openWelcome?.();
  });

  btnGuided?.addEventListener("click", () => {
    window.BrainMuseumOnboarding?.setMode?.("guided");
  });
  btnPro?.addEventListener("click", () => {
    window.BrainMuseumOnboarding?.setMode?.("pro");
  });

  brandBtn?.addEventListener("click", () => {
    if (document.body.classList.contains("studio-focused")) {
      showCover();
    }
  });

  // Expose API and ensure clean initial state
  window.BrainMuseumCover = { enterStudio, showCover };
  updateHeaderReveal();
})();
