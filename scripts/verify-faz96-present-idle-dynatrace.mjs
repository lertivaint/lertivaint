#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/137-faz96-present-idle-dynatrace.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz96] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_present_idle_stretch.rs")) {
  console.error("[faz96] queue present idle stretch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_present_idle_stretch_view")) {
  console.error("[faz96] queue present idle stretch tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-glacier-archive-stale.mjs")) {
  console.error("[faz96] glacier archive stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-dynatrace-event-tag-sync.mjs")) {
  console.error("[faz96] Dynatrace event tag sync missing");
  process.exit(1);
}

console.log("[faz96] OK");
