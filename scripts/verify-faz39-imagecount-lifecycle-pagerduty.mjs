#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/080-faz39-imagecount-lifecycle-pagerduty.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz39] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_swapchain_image_count.rs")) {
  console.error("[faz39] image count module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_swapchain_image_count_view")) {
  console.error("[faz39] image count tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/tag-grafana-audit-lifecycle.mjs")) {
  console.error("[faz39] audit lifecycle tag missing");
  process.exit(1);
}

if (!existsSync("scripts/route-branch-drift-pagerduty.mjs")) {
  console.error("[faz39] pagerduty route missing");
  process.exit(1);
}

console.log("[faz39] OK");
