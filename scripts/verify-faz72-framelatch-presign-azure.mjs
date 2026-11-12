#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/113-faz72-framelatch-presign-azure.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz72] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_frame_latch_signal.rs")) {
  console.error("[faz72] frame latch signal module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_frame_latch_signal_view")) {
  console.error("[faz72] frame latch tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-presign-expiry-stale.mjs")) {
  console.error("[faz72] presign expiry stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-azure-devops-work-item-label-sync.mjs")) {
  console.error("[faz72] Azure DevOps work item label sync missing");
  process.exit(1);
}

console.log("[faz72] OK");
