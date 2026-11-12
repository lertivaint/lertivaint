#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/079-faz38-swapchain-presign-slack.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz38] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_swapchain_extent.rs")) {
  console.error("[faz38] swapchain extent module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_swapchain_extent_view")) {
  console.error("[faz38] swapchain extent tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/presign-get-grafana-audit.mjs")) {
  console.error("[faz38] audit presign GET missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-branch-drift-slack.mjs")) {
  console.error("[faz38] drift slack webhook missing");
  process.exit(1);
}

console.log("[faz38] OK");
