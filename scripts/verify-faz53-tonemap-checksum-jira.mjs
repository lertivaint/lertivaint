#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/094-faz53-tonemap-checksum-jira.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz53] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_tonemap_lut.rs")) {
  console.error("[faz53] tonemap LUT module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_tonemap_lut_view")) {
  console.error("[faz53] tonemap tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/manifest-grafana-audit-checksum.mjs")) {
  console.error("[faz53] checksum manifest missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-jira.mjs")) {
  console.error("[faz53] Jira bridge missing");
  process.exit(1);
}

console.log("[faz53] OK");
