#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/104-faz63-framestamp-ship-servicenow.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz63] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_frame_stamp_hash.rs")) {
  console.error("[faz63] frame stamp hash module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_frame_stamp_hash_view")) {
  console.error("[faz63] frame stamp tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-ship-completion.mjs")) {
  console.error("[faz63] ship completion notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-servicenow-catalog.mjs")) {
  console.error("[faz63] ServiceNow catalog bridge missing");
  process.exit(1);
}

console.log("[faz63] OK");
