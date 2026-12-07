/**
 * Brain Museum Studio — Low-Poly 3D Fox Forest Sanctuary
 *
 * 100% offline, 60 FPS faceted 3D polygon world driven by live EEG/PPG/HRV
 * neurofeedback and optional head-tilt steering (with keyboard/mouse fallback).
 *
 * Concentrate on any of the 5 glowing forest landmarks to charge a 3D resonance
 * tether until the low-poly fox interacts with it, blooming the clearing with
 * light, harmonic pentatonic chimes, and neuroplasticity reward feedback.
 */
(() => {
  const canvas = document.getElementById("fox-canvas");
  if (!canvas) return;

  const ui = {
    stage: document.getElementById("fox-stage"),
    btnFull: document.getElementById("btn-fox-fullscreen"),
    btnExitFull: document.getElementById("btn-fox-exit-full"),
    chkAudio: document.getElementById("chk-fox-audio"),
    selBiome: document.getElementById("sel-fox-biome"),
    shrinePills: document.getElementById("fox-shrine-pills"),
    hudTop: document.getElementById("fox-hud-top"),
    hudPrompt: document.getElementById("fox-hud-prompt"),
    hudPathways: document.getElementById("fox-hud-pathways"),
  };

  // --- Lightweight Web Audio Pentatonic Chimes ---
  let actx = null;
  const CHORD = [261.63, 329.63, 392.0, 493.88, 587.33, 659.25];
  function playBloomChord() {
    if (!ui.chkAudio?.checked) return;
    try {
      const AC = window.AudioContext || window.webkitAudioContext;
      if (!AC) return;
      if (!actx) actx = new AC();
      if (actx.state === "suspended") actx.resume();
      const t0 = actx.currentTime;
      CHORD.forEach((freq, i) => {
        const osc = actx.createOscillator();
        const g = actx.createGain();
        osc.type = i % 2 === 0 ? "sine" : "triangle";
        osc.frequency.setValueAtTime(freq, t0 + i * 0.06);
        g.gain.setValueAtTime(0.0001, t0 + i * 0.06);
        g.gain.exponentialRampToValueAtTime(0.045, t0 + i * 0.06 + 0.08);
        g.gain.exponentialRampToValueAtTime(0.0001, t0 + i * 0.06 + 1.6);
        osc.connect(g).connect(actx.destination);
        osc.start(t0 + i * 0.06);
        osc.stop(t0 + i * 0.06 + 1.7);
      });
    } catch (_) {}
  }

  // --- Live BCI & Trainer State ---
  const bci = {
    focus: 42,
    calm: 52,
    alpha: 28,
    yawDps: 0,
    tiltY: 0,
    trainerActive: false,
    inReward: false,
    artifactPaused: false,
    programId: "calm_stress_relief",
  };

  const keys = { left: false, right: false, boost: false };
  window.addEventListener("keydown", (e) => {
    if (document.getElementById("panel-train")?.classList.contains("hidden")) return;
    if (e.key === "ArrowLeft" || e.key === "a" || e.key === "A") keys.left = true;
    if (e.key === "ArrowRight" || e.key === "d" || e.key === "D") keys.right = true;
    if (e.code === "Space" && document.activeElement?.tagName !== "INPUT") {
      e.preventDefault();
      keys.boost = true;
    }
  });
  window.addEventListener("keyup", (e) => {
    if (e.key === "ArrowLeft" || e.key === "a" || e.key === "A") keys.left = false;
    if (e.key === "ArrowRight" || e.key === "d" || e.key === "D") keys.right = false;
    if (e.code === "Space") keys.boost = false;
  });

  // --- World State ---
  const fox = {
    x: 0,
    z: 0,
    vx: 0,
    walkPhase: 0,
    hopY: 0,
    hopVy: 0,
    earPerk: 0,
    yaw: 0,
    headYaw: 0,
  };

  let clickedTargetX = null;
  let clickedTargetExpiry = 0;

  const LANDMARKS = [
    { id: "shrine",  short: "Shrine",  name: "Ancient Lantern Shrine",    program: "executive_function", x: -3.2, z: 22,  color: [255, 184, 77],  glow: "#ffb84d", charge: 0, activated: false, cooldown: 0 },
    { id: "pond",    short: "Pond",    name: "Lotus Spirit Pond",         program: "calm_stress_relief", x:  3.4, z: 48,  color: [48, 213, 200],  glow: "#30d5c8", charge: 0, activated: false, cooldown: 0 },
    { id: "crystal", short: "Crystal", name: "Resonance Crystal Monolith",program: "mood_uplift_faa",    x: -3.0, z: 76,  color: [244, 114, 182], glow: "#f472b6", charge: 0, activated: false, cooldown: 0 },
    { id: "arch",    short: "Arch",    name: "Whispering Wind Arch",      program: "deep_rest_sleep",    x:  0.0, z: 104, color: [251, 146, 60],  glow: "#fb923c", charge: 0, activated: false, cooldown: 0 },
    { id: "tree",    short: "Tree",    name: "Starlight Firefly Tree",    program: "creative_flow",      x:  3.2, z: 132, color: [167, 139, 250], glow: "#a78bfa", charge: 0, activated: false, cooldown: 0 },
  ];
  const LOOP_LEN = 152;
  let pathwaysActivated = 0;
  let lastScreenLandmarks = [];

  function renderShrinePills() {
    if (!ui.shrinePills) return;
    ui.shrinePills.innerHTML = LANDMARKS.map((lm) => {
      const cls = lm.activated ? "shrine-pill awake" : "shrine-pill";
      return `<span class="${cls}" title="${lm.name}" style="--shrine-col:${lm.glow}"><span class="shrine-dot"></span>${lm.short}</span>`;
    }).join("");
  }
  renderShrinePills();

  canvas.addEventListener("click", (e) => {
    const rect = canvas.getBoundingClientRect();
    const cx = e.clientX - rect.left;
    const cy = e.clientY - rect.top;
    // Pick closest visible projected landmark within 85px, otherwise steer toward click side
    let chosen = null;
    let bestD = 85;
    for (const item of lastScreenLandmarks) {
      const d = Math.hypot(item.sx - cx, item.sy - cy);
      if (d < bestD) {
        bestD = d;
        chosen = item.lm;
      }
    }
    if (chosen) {
      activeLandmark = chosen;
      clickedTargetX = chosen.x * 0.65;
      clickedTargetExpiry = performance.now() + 4500;
      chosen.cooldown = 0;
      chosen.charge = Math.max(chosen.charge, 0.08);
    } else {
      const normX = (cx / Math.max(1, rect.width)) * 2 - 1;
      clickedTargetX = Math.max(-4.2, Math.min(4.2, normX * 4.2));
      clickedTargetExpiry = performance.now() + 2600;
    }
  });

  // Procedurally scattered low-poly pine trees & boulders along the trail
  const trees = [];
  for (let i = 0; i < 64; i++) {
    const z = (i / 64) * LOOP_LEN;
    const side = i % 2 === 0 ? -1 : 1;
    const dist = 5.4 + ((i * 37) % 100) / 14;
    const scale = 0.85 + ((i * 53) % 100) / 140;
    const hueShift = ((i * 19) % 24) - 12;
    trees.push({ x: side * dist, z, scale, hueShift });
  }
  const boulders = [];
  for (let i = 0; i < 24; i++) {
    const z = (i / 24) * LOOP_LEN + 3;
    const side = i % 2 === 0 ? 1 : -1;
    boulders.push({ x: side * (4.4 + (i % 5) * 1.1), z, r: 0.45 + (i % 3) * 0.22 });
  }
  const fireflies = Array.from({ length: 48 }, (_, i) => ({
    x: (Math.sin(i * 12.7) * 11),
    y: 0.7 + (i % 7) * 0.55,
    z: (i / 48) * LOOP_LEN,
    phase: i * 0.9,
  }));
  let bloomParticles = [];

  // --- Minimal Flat-Shaded 3D Projection Helpers ---
  const SUN_DIR = norm3([0.45, 0.78, -0.42]);
  function norm3(v) {
    const l = Math.hypot(v[0], v[1], v[2]) || 1;
    return [v[0] / l, v[1] / l, v[2] / l];
  }
  function shadeRGB(base, normal, boost = 0) {
    const dot = Math.max(0, normal[0] * SUN_DIR[0] + normal[1] * SUN_DIR[1] + normal[2] * SUN_DIR[2]);
    const lit = Math.min(1.35, 0.46 + 0.62 * dot + boost);
    return `rgb(${Math.min(255, Math.round(base[0] * lit))},${Math.min(255, Math.round(base[1] * lit))},${Math.min(255, Math.round(base[2] * lit))})`;
  }
  function triNormal(a, b, c) {
    const ux = b[0] - a[0], uy = b[1] - a[1], uz = b[2] - a[2];
    const vx = c[0] - a[0], vy = c[1] - a[1], vz = c[2] - a[2];
    return norm3([uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx]);
  }

  let dims = null;
  function prep() {
    if (dims) return dims;
    const dpr = window.devicePixelRatio || 1;
    const rect = canvas.getBoundingClientRect();
    const w = Math.max(320, Math.floor(rect.width));
    const h = Math.max(240, Math.floor(rect.height));
    if (canvas.width !== Math.floor(w * dpr) || canvas.height !== Math.floor(h * dpr)) {
      canvas.width = Math.floor(w * dpr);
      canvas.height = Math.floor(h * dpr);
    }
    const ctx = canvas.getContext("2d");
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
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

  function wrapDz(objZ, camZ) {
    let dz = objZ - camZ;
    while (dz < -12) dz += LOOP_LEN;
    while (dz > LOOP_LEN - 12) dz -= LOOP_LEN;
    return dz;
  }

  function emitBloom(wx, wy, wz, color) {
    for (let i = 0; i < 36; i++) {
      const ang = (i / 36) * Math.PI * 2 + Math.random() * 0.3;
      const spd = 1.4 + Math.random() * 3.0;
      bloomParticles.push({
        x: wx, y: wy, z: wz,
        vx: Math.cos(ang) * spd,
        vy: 1.8 + Math.random() * 3.2,
        vz: Math.sin(ang) * spd,
        life: 1.8 + Math.random() * 0.9,
        maxLife: 2.4,
        color,
      });
    }
  }

  function addBox(polys, cx, cy, cz, sx, sy, sz, color, rotY = 0, boost = 0) {
    const hx = sx / 2, hy = sy / 2, hz = sz / 2;
    const c = Math.cos(rotY), s = Math.sin(rotY);
    const pts = [
      [-hx, -hy, -hz], [hx, -hy, -hz], [hx, hy, -hz], [-hx, hy, -hz],
      [-hx, -hy,  hz], [hx, -hy,  hz], [hx, hy,  hz], [-hx, hy,  hz],
    ].map(([px, py, pz]) => [cx + px * c - pz * s, cy + py, cz + px * s + pz * c]);
    const faces = [
      [0, 1, 2, 3], [5, 4, 7, 6], [4, 0, 3, 7], [1, 5, 6, 2], [3, 2, 6, 7],
    ];
    for (const f of faces) {
      const a = pts[f[0]], b = pts[f[1]], cc = pts[f[2]], d = pts[f[3]];
      const n = triNormal(a, b, cc);
      polys.push({ pts: [a, b, cc, d], color: shadeRGB(color, n, boost), depth: (a[2] + b[2] + cc[2] + d[2]) * 0.25 });
    }
  }

  function addPyramid(polys, cx, by, cz, r, h, sides, color, boost = 0, spin = 0) {
    const apex = [cx, by + h, cz];
    for (let i = 0; i < sides; i++) {
      const a0 = spin + (i / sides) * Math.PI * 2;
      const a1 = spin + ((i + 1) / sides) * Math.PI * 2;
      const p0 = [cx + Math.cos(a0) * r, by, cz + Math.sin(a0) * r];
      const p1 = [cx + Math.cos(a1) * r, by, cz + Math.sin(a1) * r];
      const n = triNormal(p0, p1, apex);
      polys.push({ pts: [p0, p1, apex], color: shadeRGB(color, n, boost), depth: (p0[2] + p1[2] + apex[2]) / 3 });
    }
  }

  function addOctahedron(polys, cx, cy, cz, r, h, color, spin, boost) {
    addPyramid(polys, cx, cy, cz, r, h, 5, color, boost, spin);
    // Lower inverted pyramid
    const tip = [cx, cy - h * 0.85, cz];
    for (let i = 0; i < 5; i++) {
      const a0 = spin + (i / 5) * Math.PI * 2;
      const a1 = spin + ((i + 1) / 5) * Math.PI * 2;
      const p0 = [cx + Math.cos(a0) * r, cy, cz + Math.sin(a0) * r];
      const p1 = [cx + Math.cos(a1) * r, cy, cz + Math.sin(a1) * r];
      const n = triNormal(p1, p0, tip);
      polys.push({ pts: [p1, p0, tip], color: shadeRGB(color, n, boost * 0.8), depth: (p0[2] + p1[2] + tip[2]) / 3 });
    }
  }

  let activeLandmark = null;
  let lastTs = performance.now();
  let tGlobal = 0;

  function step(dt) {
    tGlobal += dt;

    // Determine whether user is currently in concentrating / reward state
    const concentrating = keys.boost || (
      !bci.artifactPaused && (bci.trainerActive ? bci.inReward : (bci.focus >= 46 || bci.calm >= 56))
    );

    // Steering: keyboard, head-tilt, or gentle auto-guide toward nearest upcoming landmark
    let steer = 0;
    if (keys.left) steer -= 1;
    if (keys.right) steer += 1;
    if (steer === 0 && Math.abs(bci.tiltY) > 0.14) steer = Math.max(-1, Math.min(1, bci.tiltY * 2.1));

    // Find closest upcoming landmark within 16 units
    activeLandmark = null;
    let bestDist = 14.5;
    for (const lm of LANDMARKS) {
      if (lm.cooldown > 0) lm.cooldown = Math.max(0, lm.cooldown - dt);
      const dz = wrapDz(lm.z, fox.z);
      if (dz > -2.5 && dz < 14.5) {
        const d = Math.hypot(lm.x - fox.x, dz);
        if (d < bestDist) {
          bestDist = d;
          activeLandmark = lm;
        }
      }
    }

    // Gentle path-assist toward clicked target or landmark when user isn't manually steering
    if (steer === 0 && clickedTargetX !== null && performance.now() < clickedTargetExpiry) {
      steer = Math.max(-0.7, Math.min(0.7, (clickedTargetX - fox.x) * 0.6));
    } else if (steer === 0 && activeLandmark && activeLandmark.cooldown <= 0) {
      const targetX = activeLandmark.x * 0.55;
      steer = Math.max(-0.55, Math.min(0.55, (targetX - fox.x) * 0.45));
    }

    fox.x = Math.max(-4.5, Math.min(4.5, fox.x + steer * dt * 3.4));
    fox.yaw = steer * 0.28;

    // Forward speed slows gently while charging a landmark so the fox lingers beside it
    const isCharging = activeLandmark && activeLandmark.cooldown <= 0 && wrapDz(activeLandmark.z, fox.z) < 9.5;
    const baseSpeed = isCharging ? 1.05 : (2.3 + (bci.calm / 100) * 1.1);
    fox.z = (fox.z + baseSpeed * dt) % LOOP_LEN;
    fox.walkPhase += dt * baseSpeed * 3.8;
    fox.earPerk += ((concentrating ? 1 : 0) - fox.earPerk) * Math.min(1, dt * 6);

    // Fox head turns gently toward active charging landmark
    let desiredHeadYaw = fox.yaw;
    if (isCharging && activeLandmark && concentrating) {
      desiredHeadYaw = Math.max(-0.55, Math.min(0.55, (activeLandmark.x - fox.x) * 0.14));
    }
    fox.headYaw += (desiredHeadYaw - fox.headYaw) * Math.min(1, dt * 5);

    // Hop physics
    fox.hopY += fox.hopVy * dt;
    fox.hopVy -= 14.0 * dt;
    if (fox.hopY < 0) { fox.hopY = 0; fox.hopVy = 0; }

    // Mind-concentration charging on nearby landmark
    if (isCharging && activeLandmark) {
      if (concentrating) {
        activeLandmark.charge = Math.min(1.0, activeLandmark.charge + dt * 0.34);
        if (activeLandmark.charge >= 1.0) {
          activeLandmark.charge = 0;
          activeLandmark.activated = true;
          activeLandmark.cooldown = 18.0;
          pathwaysActivated += 1;
          fox.hopVy = 4.6;
          emitBloom(activeLandmark.x, 1.8, activeLandmark.z, activeLandmark.glow);
          playBloomChord();
          renderShrinePills();
          fetch("/api/trainer/pathway", { method: "POST" }).catch(() => {});
          if (ui.hudPathways) ui.hudPathways.textContent = `Pathways: ${pathwaysActivated}`;
        }
      } else {
        activeLandmark.charge = Math.max(0, activeLandmark.charge - dt * 0.14);
      }
    }

    // Update bloom particles
    for (const p of bloomParticles) {
      p.x += p.vx * dt;
      p.y += p.vy * dt;
      p.z += p.vz * dt;
      p.vy -= 2.2 * dt;
      p.life -= dt;
    }
    bloomParticles = bloomParticles.filter((p) => p.life > 0);

    // HUD updates
    if (ui.hudPrompt) {
      if (bci.artifactPaused) {
        ui.hudPrompt.textContent = "Pause — relax your jaw or blink gently (Artifact Gate active)";
      } else if (isCharging && activeLandmark) {
        const pct = Math.round(activeLandmark.charge * 100);
        ui.hudPrompt.textContent = pct > 0
          ? `Concentrating on ${activeLandmark.name} · ${pct}% charged…`
          : `Approaching ${activeLandmark.name} — concentrate (or hold Space) to activate`;
      } else {
        ui.hudPrompt.textContent = "Guide your fox through the polygon forest · Concentrate on glowing shrines to build pathways";
      }
    }
    if (ui.hudTop) {
      const modeTxt = bci.trainerActive ? (bci.inReward ? "IN REWARD ZONE" : "SEEKING ZONE") : "FREE ROAM";
      ui.hudTop.textContent = `${modeTxt} · Calm ${Math.round(bci.calm)} · Focus ${Math.round(bci.focus)} · Pathways ${pathwaysActivated}`;
    }
  }

  function resolveBiome(calmNorm) {
    const pick = ui.selBiome?.value || "auto";
    if (pick !== "auto") return pick;
    if (calmNorm >= 0.65 || pathwaysActivated >= 2) return "aurora";
    if (calmNorm >= 0.42) return "dawn";
    return "twilight";
  }

  function draw() {
    const { ctx, w, h } = prep();
    const calmNorm = Math.min(1, bci.calm / 85);
    const biome = resolveBiome(calmNorm);

    // 1. Dynamic Biome Sky Gradient
    const palettes = {
      twilight: ["#111428", "#2d2546", "#6b4761"],
      dawn:     ["#141e38", "#3a4d6b", "#c07d6d"],
      aurora:   ["#071426", "#113247", "#235c6b"],
      sunset:   ["#1a1026", "#542a4e", "#b55d52"],
    };
    const [s0, s1, s2] = palettes[biome] || palettes.twilight;
    const sky = ctx.createLinearGradient(0, 0, 0, h * 0.62);
    sky.addColorStop(0, s0);
    sky.addColorStop(0.55, s1);
    sky.addColorStop(1, s2);
    ctx.fillStyle = sky;
    ctx.fillRect(0, 0, w, h);

    // Animated Aurora Borealis ribbons in Aurora biome or high Calm
    if (biome === "aurora" || calmNorm >= 0.60) {
      ctx.save();
      const auroraAlpha = biome === "aurora" ? 0.34 : (calmNorm - 0.55) * 0.65;
      for (let band = 0; band < 2; band++) {
        const grad = ctx.createLinearGradient(0, h * 0.05, 0, h * 0.42);
        grad.addColorStop(0, `rgba(48, 213, 200, ${auroraAlpha.toFixed(2)})`);
        grad.addColorStop(0.5, `rgba(94, 234, 212, ${(auroraAlpha * 0.7).toFixed(2)})`);
        grad.addColorStop(1, "rgba(167, 139, 250, 0)");
        ctx.fillStyle = grad;
        ctx.beginPath();
        ctx.moveTo(0, h * 0.42);
        for (let x = 0; x <= w + 40; x += 36) {
          const wave = Math.sin(x * 0.011 + tGlobal * (0.55 + band * 0.25) + band * 2.0) * 26;
          ctx.lineTo(x, h * (0.12 + band * 0.06) + wave);
        }
        ctx.lineTo(w, h * 0.42);
        ctx.closePath();
        ctx.fill();
      }
      ctx.restore();
    }

    // Soft glowing moon / sun orb
    const moonX = w * 0.76, moonY = h * 0.22;
    const moonGlow = ctx.createRadialGradient(moonX, moonY, 8, moonX, moonY, 95);
    moonGlow.addColorStop(0, "rgba(254, 243, 199, 0.95)");
    moonGlow.addColorStop(0.35, "rgba(253, 224, 171, 0.28)");
    moonGlow.addColorStop(1, "rgba(253, 224, 171, 0)");
    ctx.fillStyle = moonGlow;
    ctx.beginPath(); ctx.arc(moonX, moonY, 95, 0, Math.PI * 2); ctx.fill();

    // Twinkling stars
    ctx.fillStyle = "rgba(255,255,255,0.55)";
    for (let i = 0; i < 34; i++) {
      const sx = ((i * 197.3) % w);
      const sy = ((i * 89.7) % (h * 0.36));
      const tw = 0.6 + 0.4 * Math.sin(tGlobal * 2 + i);
      ctx.globalAlpha = tw * 0.7;
      ctx.fillRect(sx, sy, 2, 2);
    }
    ctx.globalAlpha = 1;

    // 2. Layered Low-Poly Mountain Silhouettes
    const horizonY = h * 0.52;
    const drawMtn = (col, amp, freq, shift) => {
      ctx.fillStyle = col;
      ctx.beginPath();
      ctx.moveTo(0, horizonY + 40);
      for (let x = 0; x <= w + 60; x += 68) {
        const ridge = Math.abs(Math.sin(x * freq + shift)) * amp + Math.cos(x * freq * 1.7) * (amp * 0.3);
        ctx.lineTo(x, horizonY - ridge);
      }
      ctx.lineTo(w, horizonY + 40);
      ctx.closePath();
      ctx.fill();
    };
    drawMtn("#1d263b", 68, 0.006, 0.4);
    drawMtn("#152232", 42, 0.009, 2.1);

    // 3. Calming Low-Poly Meadow Ground
    const ground = ctx.createLinearGradient(0, horizonY, 0, h);
    ground.addColorStop(0, "#173038");
    ground.addColorStop(0.5, "#1d3d3c");
    ground.addColorStop(1, "#14292b");
    ctx.fillStyle = ground;
    ctx.fillRect(0, horizonY, w, h - horizonY);

    // Camera parameters (third-person behind the fox)
    const camX = fox.x * 0.65;
    const camY = 2.65 + Math.sin(tGlobal * 1.2) * 0.06;
    const camZ = fox.z - 6.4;
    const fov = Math.min(w, h) * 0.92;

    const project = (pt) => {
      const rx = pt[0] - camX;
      const ry = pt[1] - camY;
      const rz = pt[2] - camZ;
      if (rz <= 0.35) return null;
      return [w * 0.5 + (rx / rz) * fov, horizonY - (ry / rz) * fov, rz];
    };

    // Winding Low-Poly Trail Strips & Shimmering Creek alongside trail
    for (let seg = 1; seg < 24; seg++) {
      const z0 = camZ + seg * 2.4;
      const z1 = z0 + 2.4;
      const fade = Math.max(0, 1 - seg / 24);
      const p0 = project([-1.7, 0.01, z0]), p1 = project([1.7, 0.01, z0]);
      const p2 = project([1.7, 0.01, z1]), p3 = project([-1.7, 0.01, z1]);
      if (p0 && p1 && p2 && p3) {
        ctx.fillStyle = seg % 2 === 0
          ? `rgba(42, 74, 72, ${(0.55 * fade).toFixed(2)})`
          : `rgba(52, 86, 80, ${(0.50 * fade).toFixed(2)})`;
        ctx.beginPath();
        ctx.moveTo(p0[0], p0[1]); ctx.lineTo(p1[0], p1[1]);
        ctx.lineTo(p2[0], p2[1]); ctx.lineTo(p3[0], p3[1]);
        ctx.closePath(); ctx.fill();
      }

      // Shimmering Low-Poly Forest Creek (meanders gently on the right flank)
      const cx0 = 4.6 + Math.sin(z0 * 0.09) * 0.9;
      const cx1 = 4.6 + Math.sin(z1 * 0.09) * 0.9;
      const w0 = project([cx0 - 1.0, 0.02, z0]), w1 = project([cx0 + 1.0, 0.02, z0]);
      const w2 = project([cx1 + 1.0, 0.02, z1]), w3 = project([cx1 - 1.0, 0.02, z1]);
      if (w0 && w1 && w2 && w3) {
        const shim = 0.08 * Math.sin(tGlobal * 3.0 + seg * 0.8);
        ctx.fillStyle = `rgba(48, 196, 205, ${((0.36 + shim) * fade).toFixed(2)})`;
        ctx.beginPath();
        ctx.moveTo(w0[0], w0[1]); ctx.lineTo(w1[0], w1[1]);
        ctx.lineTo(w2[0], w2[1]); ctx.lineTo(w3[0], w3[1]);
        ctx.closePath(); ctx.fill();
      }
    }

    // Glowing Foot-Aura beneath Fox during concentration / reward
    if ((bci.trainerActive && bci.inReward) || (activeLandmark && activeLandmark.charge > 0.02)) {
      const auraProj = project([fox.x, 0.03, fox.z]);
      if (auraProj) {
        const rX = 34 + Math.sin(tGlobal * 4) * 4;
        const gAura = ctx.createRadialGradient(auraProj[0], auraProj[1], 4, auraProj[0], auraProj[1], rX);
        gAura.addColorStop(0, "rgba(48, 213, 200, 0.55)");
        gAura.addColorStop(1, "rgba(48, 213, 200, 0)");
        ctx.fillStyle = gAura;
        ctx.beginPath();
        ctx.ellipse(auraProj[0], auraProj[1], rX, rX * 0.42, 0, 0, Math.PI * 2);
        ctx.fill();
      }
    }

    // 4. Collect 3D Low-Poly Geometry (Trees, Boulders, Landmarks, Articulated Fox)
    const polys = [];

    // Pine trees
    for (const tr of trees) {
      const dz = wrapDz(tr.z, camZ);
      if (dz < 1.5 || dz > 58) continue;
      const wz = camZ + dz;
      const s = tr.scale;
      const green = [36 + tr.hueShift, 96 + tr.hueShift, 82];
      addBox(polys, tr.x, 0.45 * s, wz, 0.32 * s, 0.9 * s, 0.32 * s, [96, 68, 52]);
      addPyramid(polys, tr.x, 0.85 * s, wz, 1.45 * s, 2.2 * s, 5, green);
      addPyramid(polys, tr.x, 2.1 * s, wz, 1.12 * s, 1.9 * s, 5, [green[0] + 10, green[1] + 14, green[2] + 8]);
      addPyramid(polys, tr.x, 3.2 * s, wz, 0.72 * s, 1.5 * s, 5, [green[0] + 22, green[1] + 24, green[2] + 14]);
    }

    // Boulders
    for (const b of boulders) {
      const dz = wrapDz(b.z, camZ);
      if (dz < 1.5 || dz > 48) continue;
      addPyramid(polys, b.x, 0, camZ + dz, b.r * 1.2, b.r * 0.95, 5, [86, 98, 108]);
    }

    // Wooden Low-Poly Footbridge over the Creek (placed near z = 64 & z = 140)
    for (const bz of [64, 140]) {
      const dz = wrapDz(bz, camZ);
      if (dz > 1.5 && dz < 52) {
        const wz = camZ + dz;
        const bcx = 4.6 + Math.sin(bz * 0.09) * 0.9;
        addBox(polys, bcx, 0.16, wz, 2.6, 0.16, 1.45, [132, 92, 62], 0.05);
        addBox(polys, bcx - 1.15, 0.45, wz - 0.62, 0.14, 0.62, 0.14, [104, 72, 48]);
        addBox(polys, bcx + 1.15, 0.45, wz - 0.62, 0.14, 0.62, 0.14, [104, 72, 48]);
        addBox(polys, bcx - 1.15, 0.45, wz + 0.62, 0.14, 0.62, 0.14, [104, 72, 48]);
        addBox(polys, bcx + 1.15, 0.45, wz + 0.62, 0.14, 0.62, 0.14, [104, 72, 48]);
      }
    }

    // 5 Interactive Mind-Activated Forest Landmarks
    let tetherTargetScreen = null;
    lastScreenLandmarks = [];
    for (const lm of LANDMARKS) {
      const dz = wrapDz(lm.z, camZ);
      if (dz < 1.2 || dz > 56) continue;
      const wz = camZ + dz;
      const boost = lm.charge * 0.65 + (lm.cooldown > 0 ? 0.45 : 0);
      const bob = Math.sin(tGlobal * 2.2 + lm.z) * 0.22;

      // Pedestal base
      addBox(polys, lm.x, 0.35, wz, 1.4, 0.7, 1.4, [72, 82, 98], 0.3, boost * 0.25);
      // Floating faceted crystal / shrine top
      addOctahedron(polys, lm.x, 2.0 + bob, wz, 0.78, 1.25, lm.color, tGlobal * (0.8 + lm.charge * 2.5), boost);

      const sp = project([lm.x, 2.0 + bob, wz]);
      if (sp) {
        lastScreenLandmarks.push({ sx: sp[0], sy: sp[1], lm });
        if (lm === activeLandmark && dz < 14) {
          tetherTargetScreen = { sp, lm };
        }
      }
    }

    // Articulated Low-Poly Fox
    const fy = fox.hopY;
    const fz = fox.z;
    const orange = [234, 118, 52];
    const cream = [248, 240, 224];
    const dark = [44, 36, 42];
    const legSwing = Math.sin(fox.walkPhase) * 0.24;

    // Torso & Chest
    addBox(polys, fox.x, 0.72 + fy, fz, 0.56, 0.48, 1.15, orange, fox.yaw, 0.08);
    addBox(polys, fox.x, 0.66 + fy, fz + 0.46, 0.46, 0.36, 0.32, cream, fox.yaw, 0.05);
    // Head + Snout (rotates gently toward active landmark)
    addBox(polys, fox.x, 1.06 + fy, fz + 0.66, 0.46, 0.38, 0.48, orange, fox.headYaw, 0.12);
    addBox(polys, fox.x, 0.98 + fy, fz + 0.96, 0.24, 0.18, 0.28, cream, fox.headYaw, 0.1);
    addBox(polys, fox.x, 1.00 + fy, fz + 1.11, 0.10, 0.09, 0.08, dark, fox.headYaw);
    // Perking Pointed Ears
    const earH = 0.34 + fox.earPerk * 0.12;
    addPyramid(polys, fox.x - 0.15, 1.22 + fy, fz + 0.62, 0.11, earH, 4, orange, 0.14);
    addPyramid(polys, fox.x + 0.15, 1.22 + fy, fz + 0.62, 0.11, earH, 4, orange, 0.14);
    // 4 Trotting Legs
    addBox(polys, fox.x - 0.18, 0.26 + fy, fz + 0.36 + legSwing, 0.14, 0.52, 0.14, dark, fox.yaw);
    addBox(polys, fox.x + 0.18, 0.26 + fy, fz + 0.36 - legSwing, 0.14, 0.52, 0.14, dark, fox.yaw);
    addBox(polys, fox.x - 0.18, 0.26 + fy, fz - 0.36 - legSwing, 0.14, 0.52, 0.14, dark, fox.yaw);
    addBox(polys, fox.x + 0.18, 0.26 + fy, fz - 0.36 + legSwing, 0.14, 0.52, 0.14, dark, fox.yaw);
    // Fluffy Swaying White-Tipped Tail
    const tailSway = Math.sin(fox.walkPhase * 0.75) * 0.18;
    addBox(polys, fox.x + tailSway, 0.84 + fy, fz - 0.80, 0.28, 0.26, 0.62, orange, fox.yaw + tailSway, 0.1);
    addBox(polys, fox.x + tailSway * 1.4, 0.90 + fy, fz - 1.15, 0.22, 0.22, 0.28, cream, fox.yaw + tailSway, 0.15);

    // Painter's sort back-to-front & render flat-shaded polygons
    polys.sort((a, b) => b.depth - a.depth);
    for (const poly of polys) {
      const proj = poly.pts.map(project);
      if (proj.some((p) => !p)) continue;
      ctx.fillStyle = poly.color;
      ctx.beginPath();
      ctx.moveTo(proj[0][0], proj[0][1]);
      for (let i = 1; i < proj.length; i++) ctx.lineTo(proj[i][0], proj[i][1]);
      ctx.closePath();
      ctx.fill();
    }

    // 5. Ambient Fireflies & Bloom Particles
    for (const ff of fireflies) {
      const dz = wrapDz(ff.z, camZ);
      if (dz < 1.5 || dz > 46) continue;
      const p = project([ff.x + Math.sin(tGlobal + ff.phase) * 0.6, ff.y + Math.cos(tGlobal * 1.4 + ff.phase) * 0.3, camZ + dz]);
      if (!p) continue;
      const r = Math.max(1.2, (10 / p[2]));
      ctx.fillStyle = "rgba(253, 224, 71, 0.78)";
      ctx.beginPath(); ctx.arc(p[0], p[1], r, 0, Math.PI * 2); ctx.fill();
    }
    for (const bp of bloomParticles) {
      const dz = wrapDz(bp.z, camZ);
      const p = project([bp.x, bp.y, camZ + dz]);
      if (!p) continue;
      ctx.globalAlpha = Math.max(0, bp.life / bp.maxLife);
      ctx.fillStyle = bp.color;
      const r = Math.max(2, 16 / p[2]);
      ctx.beginPath(); ctx.arc(p[0], p[1], r, 0, Math.PI * 2); ctx.fill();
    }
    ctx.globalAlpha = 1;

    // 6. Glowing Mind-Resonance Tether & Charge Ring when concentrating on a landmark
    if (tetherTargetScreen) {
      const { sp, lm } = tetherTargetScreen;
      const foxHead = project([fox.x, 1.15 + fy, fz + 0.66]);
      const ringR = Math.max(20, Math.min(54, 240 / sp[2]));

      // Dashed base ring
      ctx.save();
      ctx.strokeStyle = "rgba(255,255,255,0.25)";
      ctx.lineWidth = 3;
      ctx.beginPath(); ctx.arc(sp[0], sp[1], ringR, 0, Math.PI * 2); ctx.stroke();

      // Active charge arc
      if (lm.charge > 0.01) {
        ctx.strokeStyle = lm.glow;
        ctx.lineWidth = 4.5;
        ctx.beginPath();
        ctx.arc(sp[0], sp[1], ringR, -Math.PI / 2, -Math.PI / 2 + lm.charge * Math.PI * 2);
        ctx.stroke();

        // Luminous tether from Fox's mind to landmark
        if (foxHead) {
          ctx.strokeStyle = lm.glow;
          ctx.globalAlpha = 0.45 + 0.35 * Math.sin(tGlobal * 8);
          ctx.lineWidth = 2.5;
          ctx.beginPath();
          ctx.moveTo(foxHead[0], foxHead[1]);
          ctx.quadraticCurveTo((foxHead[0] + sp[0]) / 2, Math.min(foxHead[1], sp[1]) - 36, sp[0], sp[1]);
          ctx.stroke();
        }
      }

      // Landmark floating label
      ctx.globalAlpha = 0.92;
      ctx.fillStyle = "#f8fafc";
      ctx.font = "600 12px -apple-system, BlinkMacSystemFont, Inter, sans-serif";
      ctx.textAlign = "center";
      ctx.fillText(lm.name, sp[0], sp[1] - ringR - 10);
      ctx.restore();
    }
  }

  function loop(now) {
    const dt = Math.min(0.05, (now - lastTs) / 1000);
    lastTs = now;
    const panel = document.getElementById("panel-train");
    if (panel && !panel.classList.contains("hidden")) {
      step(dt);
      draw();
    }
    requestAnimationFrame(loop);
  }
  requestAnimationFrame(loop);

  window.BrainMuseumFoxWorld = {
    onFrame(frame) {
      const m = frame.metrics || {};
      bci.focus = m.focus || 0;
      bci.calm = m.calm || 0;
      bci.alpha = frame.bands?.relative?.alpha || 0;
      if (frame.imu?.accel) bci.tiltY = Number(frame.imu.accel[1]) || 0;
      if (frame.trainer) {
        bci.trainerActive = frame.trainer.phase === "training";
        bci.inReward = !!frame.trainer.in_reward;
        bci.artifactPaused = !!frame.trainer.artifact_paused;
        bci.programId = frame.trainer.program_id || bci.programId;
      }
    },
    getPathways: () => pathwaysActivated,
  };
})();
