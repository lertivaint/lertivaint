#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/132-faz91-refresh-cadence-pagerduty.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz91] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_refresh_cadence_gate.rs")) {
  console.error("[faz91] queue refresh cadence gate module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_refresh_cadence_gate_view")) {
  console.error("[faz91] queue refresh cadence tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-ship-completion-stale.mjs")) {
  console.error("[faz91] ship completion stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-pagerduty-schedule-tag-sync.mjs")) {
  console.error("[faz91] PagerDuty schedule tag sync missing");
  process.exit(1);
}

console.log("[faz91] OK");
