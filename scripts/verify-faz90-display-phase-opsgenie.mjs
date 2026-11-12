#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/131-faz90-display-phase-opsgenie.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz90] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_display_phase_lock.rs")) {
  console.error("[faz90] queue display phase lock module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_display_phase_lock_view")) {
  console.error("[faz90] queue display phase lock tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-multipart-upload-stale.mjs")) {
  console.error("[faz90] multipart upload stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-opsgenie-escalation-tag-sync.mjs")) {
  console.error("[faz90] Opsgenie escalation tag sync missing");
  process.exit(1);
}

console.log("[faz90] OK");
