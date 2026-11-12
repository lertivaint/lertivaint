#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/102-faz61-displaylut-checksum-victorops.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz61] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_display_mapping_lut.rs")) {
  console.error("[faz61] display mapping LUT module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_display_mapping_lut_view")) {
  console.error("[faz61] display LUT tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-checksum-manifest.mjs")) {
  console.error("[faz61] checksum manifest notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-victorops-timeline.mjs")) {
  console.error("[faz61] VictorOps timeline missing");
  process.exit(1);
}

console.log("[faz61] OK");
