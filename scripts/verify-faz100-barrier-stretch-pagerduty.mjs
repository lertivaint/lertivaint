#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/141-faz100-barrier-stretch-pagerduty.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz100] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_barrier_stretch.rs")) {
  console.error("[faz100] queue barrier stretch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_barrier_stretch_view")) {
  console.error("[faz100] queue barrier stretch tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-checksum-manifest-stale.mjs")) {
  console.error("[faz100] checksum manifest stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-pagerduty-schedule-tag-sync.mjs")) {
  console.error("[faz100] PagerDuty schedule tag sync missing");
  process.exit(1);
}

console.log("[faz100] OK");
