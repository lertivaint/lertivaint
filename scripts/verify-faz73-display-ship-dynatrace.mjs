#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/114-faz73-display-ship-dynatrace.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz73] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_display_refresh_tick.rs")) {
  console.error("[faz73] display refresh tick module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_display_refresh_tick_view")) {
  console.error("[faz73] display refresh tick tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-ship-completion-stale.mjs")) {
  console.error("[faz73] ship completion stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-dynatrace-event-tag-sync.mjs")) {
  console.error("[faz73] Dynatrace event tag sync missing");
  process.exit(1);
}

console.log("[faz73] OK");
