#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/150-faz109-present-resubmit-servicenow.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz109] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_present_resubmit_stretch.rs")) {
  console.error("[faz109] queue present resubmit stretch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_present_resubmit_stretch_view")) {
  console.error("[faz109] queue present resubmit stretch tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-legal-hold-pending-stale.mjs")) {
  console.error("[faz109] legal hold pending stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-servicenow-catalog-tag-sync.mjs")) {
  console.error("[faz109] ServiceNow catalog tag sync missing");
  process.exit(1);
}

console.log("[faz109] OK");
