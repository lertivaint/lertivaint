#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/211-faz170-frame-pacing-sumo.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz170] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_frame_pacing_latch_stretch.rs")) {
  console.error("[faz170] queue frame pacing latch stretch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_frame_pacing_latch_stretch_view")) {
  console.error("[faz170] queue frame pacing latch stretch tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-inventory-stale.mjs")) {
  console.error("[faz170] inventory stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-sumo-logic-event-tag-sync.mjs")) {
  console.error("[faz170] Sumo Logic event tag sync missing");
  process.exit(1);
}

const libGpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!libGpu.includes("vk_present_queue_frame_pacing_latch_stretch = true")) {
  console.error("[faz170] frame pacing display phase gate wiring missing");
  process.exit(1);
}

console.log("[faz170] OK");
