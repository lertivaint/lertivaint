#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/106-faz65-damage-inventory-datadog.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz65] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_damage_region_clip.rs")) {
  console.error("[faz65] damage region clip module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_damage_region_clip_view")) {
  console.error("[faz65] damage region tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-inventory-stale.mjs")) {
  console.error("[faz65] inventory stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-datadog-monitor-mute.mjs")) {
  console.error("[faz65] Datadog monitor mute bridge missing");
  process.exit(1);
}

console.log("[faz65] OK");
