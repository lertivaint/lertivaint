#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/130-faz89-frame-pacing-servicenow.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz89] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_frame_pacing_latch.rs")) {
  console.error("[faz89] queue frame pacing latch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_frame_pacing_latch_view")) {
  console.error("[faz89] queue frame pacing latch tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-replicate-notify-stale.mjs")) {
  console.error("[faz89] replicate notify stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-servicenow-catalog-tag-sync.mjs")) {
  console.error("[faz89] ServiceNow catalog tag sync missing");
  process.exit(1);
}

console.log("[faz89] OK");
