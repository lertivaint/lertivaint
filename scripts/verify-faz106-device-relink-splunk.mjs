#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/147-faz106-device-relink-splunk.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz106] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_device_relink_stretch.rs")) {
  console.error("[faz106] queue device relink stretch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_device_relink_stretch_view")) {
  console.error("[faz106] queue device relink stretch tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-inventory-delivery-stale.mjs")) {
  console.error("[faz106] inventory delivery stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-splunk-saved-search-tag-sync.mjs")) {
  console.error("[faz106] Splunk saved search tag sync missing");
  process.exit(1);
}

console.log("[faz106] OK");
