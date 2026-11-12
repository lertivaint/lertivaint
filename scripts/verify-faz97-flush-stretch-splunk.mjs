#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/138-faz97-flush-stretch-splunk.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz97] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_flush_stretch.rs")) {
  console.error("[faz97] queue flush stretch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_flush_stretch_view")) {
  console.error("[faz97] queue flush stretch tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-glacier-restore-stale.mjs")) {
  console.error("[faz97] glacier restore stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-splunk-index-tag-sync.mjs")) {
  console.error("[faz97] Splunk index tag sync missing");
  process.exit(1);
}

console.log("[faz97] OK");
