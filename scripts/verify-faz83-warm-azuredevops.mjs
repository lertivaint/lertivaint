#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/124-faz83-warm-azuredevops.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz83] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_warm_resume_signal.rs")) {
  console.error("[faz83] queue warm resume signal module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_warm_resume_signal_view")) {
  console.error("[faz83] queue warm resume tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-presign-expiry-stale.mjs")) {
  console.error("[faz83] presign expiry stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-azure-devops-work-item-label-sync.mjs")) {
  console.error("[faz83] Azure DevOps work item label sync missing");
  process.exit(1);
}

console.log("[faz83] OK");
