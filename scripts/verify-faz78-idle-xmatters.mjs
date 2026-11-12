#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/119-faz78-idle-xmatters.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz78] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_idle_signal.rs")) {
  console.error("[faz78] queue idle signal module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_idle_signal_view")) {
  console.error("[faz78] queue idle tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-event-notify-stale.mjs")) {
  console.error("[faz78] event notify stale missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-xmatters-note-tag-sync.mjs")) {
  console.error("[faz78] xMatters note tag sync missing");
  process.exit(1);
}

console.log("[faz78] OK");
