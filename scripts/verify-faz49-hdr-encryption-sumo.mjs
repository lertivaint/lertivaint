#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/090-faz49-hdr-encryption-sumo.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz49] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_hdr_metadata.rs")) {
  console.error("[faz49] HDR metadata module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_hdr_metadata_view")) {
  console.error("[faz49] HDR metadata tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/apply-grafana-audit-encryption-default.mjs")) {
  console.error("[faz49] encryption default script missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-sumo-logic.mjs")) {
  console.error("[faz49] Sumo Logic bridge missing");
  process.exit(1);
}

console.log("[faz49] OK");
