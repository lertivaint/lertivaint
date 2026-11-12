#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of ["docs/adr/489-faz435-swapchain-tick-azure.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz435] missing ${p}`);
    process.exit(1);
  }
}

if (
  !existsSync(
    "crates/lertiva-osr-gpu/src/vulkan_present_queue_swapchain_tick_align_stretch.rs"
  )
) {
  console.error("[faz435] swapchain tick align stretch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_swapchain_tick_align_stretch_view")) {
  console.error("[faz435] swapchain tick align stretch tauri missing");
  process.exit(1);
}

const libGpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!libGpu.includes("vk_present_queue_swapchain_tick_align_stretch = true")) {
  console.error("[faz435] swapchain tick align stretch wiring missing");
  process.exit(1);
}

execSync("node scripts/verify-grafana-audit-ship-completion-stale-notify.mjs", {
  stdio: "inherit",
});
execSync("node scripts/verify-branch-drift-azure-devops-work-item-label-sync.mjs", {
  stdio: "inherit",
});

console.log("[faz435] OK");
