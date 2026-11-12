#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/127-faz86-resubmit-datadog.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz86] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_present_resubmit_gate.rs")) {
  console.error("[faz86] queue present resubmit gate module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_present_resubmit_gate_view")) {
  console.error("[faz86] queue present resubmit tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-inventory-delivery-stale.mjs")) {
  console.error("[faz86] inventory delivery stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-datadog-monitor-tag-sync.mjs")) {
  console.error("[faz86] Datadog monitor tag sync missing");
  process.exit(1);
}

console.log("[faz86] OK");
