#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/098-faz57-contrast-inventory-opsgenie.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz57] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_contrast_reserve.rs")) {
  console.error("[faz57] contrast reserve module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_contrast_reserve_view")) {
  console.error("[faz57] contrast tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-inventory-delivery.mjs")) {
  console.error("[faz57] inventory delivery notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-opsgenie-escalation.mjs")) {
  console.error("[faz57] Opsgenie escalation missing");
  process.exit(1);
}

console.log("[faz57] OK");
