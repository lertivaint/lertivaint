#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/136-faz95-swapchain-recycle-azure.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz95] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_swapchain_recycle_defer.rs")) {
  console.error("[faz95] queue swapchain recycle defer module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_swapchain_recycle_defer_view")) {
  console.error("[faz95] queue swapchain recycle defer tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-inventory-stale.mjs")) {
  console.error("[faz95] inventory stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-azure-devops-work-item-label-tag-sync.mjs")) {
  console.error("[faz95] Azure DevOps work item label tag sync missing");
  process.exit(1);
}

console.log("[faz95] OK");
