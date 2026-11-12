#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/145-faz104-reset-stretch-opsgenie.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz104] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_reset_stretch.rs")) {
  console.error("[faz104] queue reset stretch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_reset_stretch_view")) {
  console.error("[faz104] queue reset stretch tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-multipart-upload-stale.mjs")) {
  console.error("[faz104] multipart upload stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-opsgenie-escalation-tag-sync.mjs")) {
  console.error("[faz104] Opsgenie escalation tag sync missing");
  process.exit(1);
}

console.log("[faz104] OK");
