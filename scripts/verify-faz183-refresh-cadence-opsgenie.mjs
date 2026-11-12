#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/224-faz183-refresh-cadence-opsgenie.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz183] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_refresh_cadence_stretch.rs")) {
  console.error("[faz183] queue refresh cadence stretch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_refresh_cadence_stretch_view")) {
  console.error("[faz183] queue refresh cadence stretch tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-replicate-notify-stale.mjs")) {
  console.error("[faz183] replicate notify stale missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-opsgenie-escalation-tag-sync.mjs")) {
  console.error("[faz183] Opsgenie escalation tag sync missing");
  process.exit(1);
}

const libGpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!libGpu.includes("vk_present_queue_refresh_cadence_stretch = true")) {
  console.error("[faz183] refresh cadence compositor gate wiring missing");
  process.exit(1);
}

console.log("[faz183] OK");
