#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/134-faz93-submit-throttle-jira.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz93] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_submit_throttle_gate.rs")) {
  console.error("[faz93] queue submit throttle gate module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_submit_throttle_gate_view")) {
  console.error("[faz93] queue submit throttle tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-presign-expiry-stale.mjs")) {
  console.error("[faz93] presign expiry stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-jira-component-tag-sync.mjs")) {
  console.error("[faz93] Jira component tag sync missing");
  process.exit(1);
}

console.log("[faz93] OK");
