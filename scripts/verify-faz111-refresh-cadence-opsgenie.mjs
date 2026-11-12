#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/152-faz111-refresh-cadence-opsgenie.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz111] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_refresh_cadence_stretch.rs")) {
  console.error("[faz111] queue refresh cadence stretch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_refresh_cadence_stretch_view")) {
  console.error("[faz111] queue refresh cadence stretch tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-replicate-notify-stale.mjs")) {
  console.error("[faz111] replicate notify stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-opsgenie-escalation-tag-sync.mjs")) {
  console.error("[faz111] Opsgenie escalation tag sync missing");
  process.exit(1);
}

console.log("[faz111] OK");
