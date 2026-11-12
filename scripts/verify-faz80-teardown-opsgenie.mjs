#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/121-faz80-teardown-opsgenie.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz80] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_teardown_signal.rs")) {
  console.error("[faz80] queue teardown signal module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_teardown_signal_view")) {
  console.error("[faz80] queue teardown tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-multipart-upload-stale.mjs")) {
  console.error("[faz80] multipart upload stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-opsgenie-escalation-tag-sync.mjs")) {
  console.error("[faz80] Opsgenie escalation tag sync missing");
  process.exit(1);
}

console.log("[faz80] OK");
