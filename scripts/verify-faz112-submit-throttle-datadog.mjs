#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/153-faz112-submit-throttle-datadog.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz112] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_submit_throttle_stretch.rs")) {
  console.error("[faz112] queue submit throttle stretch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_submit_throttle_stretch_view")) {
  console.error("[faz112] queue submit throttle stretch tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-event-notify-stale.mjs")) {
  console.error("[faz112] event notify stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-datadog-monitor-tag-sync.mjs")) {
  console.error("[faz112] Datadog monitor tag sync missing");
  process.exit(1);
}

console.log("[faz112] OK");
