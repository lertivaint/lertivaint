#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/128-faz87-vsync-sumo.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz87] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_vsync_rearm_latch.rs")) {
  console.error("[faz87] queue vsync rearm latch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_vsync_rearm_latch_view")) {
  console.error("[faz87] queue vsync rearm tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-access-log-gap-stale.mjs")) {
  console.error("[faz87] access log gap stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-sumo-logic-event-tag-sync.mjs")) {
  console.error("[faz87] Sumo Logic event tag sync missing");
  process.exit(1);
}

console.log("[faz87] OK");
