#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/143-faz102-signal-stretch-jira.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz102] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_signal_stretch.rs")) {
  console.error("[faz102] queue signal stretch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_signal_stretch_view")) {
  console.error("[faz102] queue signal stretch tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-replicate-notify-stale.mjs")) {
  console.error("[faz102] replicate notify stale missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-jira-component-tag-sync.mjs")) {
  console.error("[faz102] Jira component tag sync missing");
  process.exit(1);
}

console.log("[faz102] OK");
