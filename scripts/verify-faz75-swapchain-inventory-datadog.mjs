#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/116-faz75-swapchain-inventory-datadog.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz75] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_swapchain_retire_handshake.rs")) {
  console.error("[faz75] swapchain retire handshake module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_swapchain_retire_handshake_view")) {
  console.error("[faz75] swapchain retire tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-inventory-delivery-stale.mjs")) {
  console.error("[faz75] inventory delivery stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-datadog-monitor-tag-sync.mjs")) {
  console.error("[faz75] Datadog monitor tag sync missing");
  process.exit(1);
}

console.log("[faz75] OK");
