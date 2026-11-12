#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/088-faz47-sharedimage-worm-azure.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz47] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_shared_image.rs")) {
  console.error("[faz47] present shared image module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_shared_image_view")) {
  console.error("[faz47] present shared image tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/apply-grafana-audit-worm-lock.mjs")) {
  console.error("[faz47] worm lock script missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-azure-monitor.mjs")) {
  console.error("[faz47] Azure Monitor bridge missing");
  process.exit(1);
}

console.log("[faz47] OK");
