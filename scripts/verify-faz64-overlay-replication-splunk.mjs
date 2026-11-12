#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/105-faz64-overlay-replication-splunk.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz64] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_overlay_blend.rs")) {
  console.error("[faz64] overlay blend module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_overlay_blend_view")) {
  console.error("[faz64] overlay blend tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-replication-lag.mjs")) {
  console.error("[faz64] replication lag notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-splunk-saved-search.mjs")) {
  console.error("[faz64] Splunk saved search bridge missing");
  process.exit(1);
}

console.log("[faz64] OK");
