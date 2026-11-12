#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/122-faz81-reset-pagerduty.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz81] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_reset_barrier.rs")) {
  console.error("[faz81] queue reset barrier module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_reset_barrier_view")) {
  console.error("[faz81] queue reset barrier tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-checksum-manifest-stale.mjs")) {
  console.error("[faz81] checksum manifest stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-pagerduty-schedule-tag-sync.mjs")) {
  console.error("[faz81] PagerDuty schedule tag sync missing");
  process.exit(1);
}

console.log("[faz81] OK");
