#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/083-faz42-timing-legalhold-incidentio.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz42] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_timing.rs")) {
  console.error("[faz42] present timing module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_timing_view")) {
  console.error("[faz42] present timing tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/apply-grafana-audit-legal-hold.mjs")) {
  console.error("[faz42] legal hold script missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-incidentio.mjs")) {
  console.error("[faz42] incident.io bridge missing");
  process.exit(1);
}

console.log("[faz42] OK");
