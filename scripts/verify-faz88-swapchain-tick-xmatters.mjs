#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/129-faz88-swapchain-tick-xmatters.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz88] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_swapchain_tick_align.rs")) {
  console.error("[faz88] queue swapchain tick align module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_swapchain_tick_align_view")) {
  console.error("[faz88] queue swapchain tick align tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-event-notify-stale.mjs")) {
  console.error("[faz88] event notify stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-xmatters-note-tag-sync.mjs")) {
  console.error("[faz88] xMatters note tag sync missing");
  process.exit(1);
}

console.log("[faz88] OK");
