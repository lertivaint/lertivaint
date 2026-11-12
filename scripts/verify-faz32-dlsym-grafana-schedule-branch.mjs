#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/073-faz32-dlsym-grafana-schedule-branch.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz32] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_dlsym.rs")) {
  console.error("[faz32] vulkan_dlsym module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_dlsym_present_view")) {
  console.error("[faz32] tauri dlsym command missing");
  process.exit(1);
}

const routes = readFileSync("crates/lertiva-integration-http/src/routes.rs", "utf8");
if (!routes.includes("/v1/status/vulkan-dlsym")) {
  console.error("[faz32] vulkan dlsym http route missing");
  process.exit(1);
}

console.log("[faz32] OK");
