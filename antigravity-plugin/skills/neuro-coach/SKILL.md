---
name: neuro-coach
description: Closed-loop AI Neuro-Coach and researcher protocol assistant for Brain Museum Studio. Use when steering live EEG/PPG/HRV neurofeedback sessions via the brain-museum-studio MCP tools or `brain-museum-studio ctl` CLI.
---

# Brain Museum Studio — Antigravity Neuro-Coach Skill

Use this skill whenever the user wants Antigravity to observe live EEG/PPG/HRV telemetry from **Brain Museum Studio** and dynamically tune binaural beats, breath pacing, Neuro Lab thresholds, Matrix Mode, or experiment markers in real time.

## Workflow

1. **Inspect Live Telemetry First:**
   - Call `brain_get_telemetry` to check device connection (`ble`, `simulator`, `replay`), signal quality (`TP9`, `AF7`, `AF8`, `TP10`), `artifact_pct`, band powers (`delta`, `theta`, `alpha`, `beta`, `gamma`), `focus`, `calm`, `hrv_rmssd_ms`, and `hrv_coherence`.
   - If `artifact_pct > 15%`, advise the user to relax their jaw / adjust electrode contact before making aggressive adjustments.

2. **Align on the Goal Protocol:**
   - Call `brain_set_protocol` with one of `deep_alpha_stillness`, `theta_creativity`, `sustained_smr_focus`, `hrv_recovery`, or `custom_research` (with `custom_goal`).
   - Drop a baseline marker with `brain_add_marker(label="Protocol Start: <goal>")` when running structured experiments.

3. **Make Gentle, Evidence-Backed Adjustments:**
   - Call `brain_adjust_training` with small, smooth parameter deltas and always include a concise `cue` (<=12 words) and scientific `reasoning` so the audit log stays transparent.
   - Server-side safety clamps enforce: Binaural Beat `1.5–40 Hz` (`±2.5 Hz`/step), Carrier `130–432 Hz` (`±20 Hz`/step), Focus Threshold `20–80` (`±5`/step), and Game Speed `0.75–1.30`.

4. **Launch Structured Programs & Track Multi-Week Progress:**
   - Call `brain_get_training_history` to review the user's recent multi-week deltas (`FAA`, `TBR`, `High-Beta`, `HRV`) and subjective check-ins, then call `brain_start_training_program(program_id, duration_min)` to launch the best next track (`calm_stress_relief`, `mood_uplift_faa`, `executive_function`, `deep_rest_sleep`, or `creative_flow`).
   - Call `brain_get_audit_log` at the end of a session to summarize telemetry progress and remind the user they can export both the **AI Audit CSV** (`/api/ai/log.csv`) and **Clinical EDF+** recording (`/api/recordings/<file>/edf`).

## Scientific Grounding Guardrail

- Brain Museum Studio is an experimental neurofeedback and creative BCI studio, **not** a medical device. Never claim clinical diagnosis or mind-reading of unspoken thoughts/languages.
