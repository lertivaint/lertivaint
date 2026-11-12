#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/125-faz84-device-dynatrace.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz84] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_device_relink_fence.rs")) {
  console.error("[faz84] queue device relink fence module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_device_relink_fence_view")) {
  console.error("[faz84] queue device relink tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-ship-completion-stale.mjs")) {
  console.error("[faz84] ship completion stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-dynatrace-event-tag-sync.mjs")) {
  console.error("[faz84] Dynatrace event tag sync missing");
  process.exit(1);
}

console.log("[faz84] OK");
