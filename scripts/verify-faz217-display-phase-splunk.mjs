#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/258-faz217-display-phase-splunk.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz217] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_display_phase_lock_stretch.rs")) {
  console.error("[faz217] queue display phase lock stretch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_display_phase_lock_stretch_view")) {
  console.error("[faz217] queue display phase lock stretch tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-access-log-gap-stale.mjs")) {
  console.error("[faz217] access log gap stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-splunk-saved-search-tag-sync.mjs")) {
  console.error("[faz217] Splunk saved search tag sync missing");
  process.exit(1);
}

const libGpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!libGpu.includes("vk_present_queue_display_phase_lock_stretch = true")) {
  console.error("[faz217] display phase submit throttle gate wiring missing");
  process.exit(1);
}

console.log("[faz217] OK");
