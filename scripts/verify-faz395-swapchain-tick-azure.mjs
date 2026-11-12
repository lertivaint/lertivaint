#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/436-faz395-swapchain-tick-azure.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz395] missing ${p}`);
    process.exit(1);
  }
}

if (
  !existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_swapchain_tick_align_stretch.rs")
) {
  console.error("[faz395] queue swapchain tick align stretch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_swapchain_tick_align_stretch_view")) {
  console.error("[faz395] queue swapchain tick align stretch tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-ship-completion-stale.mjs")) {
  console.error("[faz395] ship completion stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-azure-devops-work-item-label-sync.mjs")) {
  console.error("[faz395] Azure DevOps work item label sync missing");
  process.exit(1);
}

const libGpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!libGpu.includes("vk_present_queue_swapchain_tick_align_stretch = true")) {
  console.error("[faz395] swapchain tick align stretch wiring missing");
  process.exit(1);
}

console.log("[faz395] OK");
