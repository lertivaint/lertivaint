#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/107-faz66-hdr-legalhold-newrelic.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz66] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_hdr_static_metadata_block.rs")) {
  console.error("[faz66] HDR static metadata module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_hdr_static_metadata_block_view")) {
  console.error("[faz66] HDR static metadata tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-legal-hold-pending.mjs")) {
  console.error("[faz66] legal hold pending notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-newrelic-deployment-marker.mjs")) {
  console.error("[faz66] New Relic deployment marker bridge missing");
  process.exit(1);
}

console.log("[faz66] OK");
