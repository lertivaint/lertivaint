#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/081-faz40-recreate-version-opsgenie.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz40] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_swapchain_recreate.rs")) {
  console.error("[faz40] swapchain recreate module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_swapchain_recreate_view")) {
  console.error("[faz40] recreate tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/version-grafana-audit-object.mjs")) {
  console.error("[faz40] audit versioning missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-opsgenie.mjs")) {
  console.error("[faz40] opsgenie bridge missing");
  process.exit(1);
}

console.log("[faz40] OK");
