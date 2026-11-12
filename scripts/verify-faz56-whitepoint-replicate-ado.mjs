#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/097-faz56-whitepoint-replicate-ado.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz56] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_white_point_trim.rs")) {
  console.error("[faz56] white point trim module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_white_point_trim_view")) {
  console.error("[faz56] white point tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-replicate.mjs")) {
  console.error("[faz56] replicate notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-azure-devops.mjs")) {
  console.error("[faz56] Azure DevOps bridge missing");
  process.exit(1);
}

console.log("[faz56] OK");
