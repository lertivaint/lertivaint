#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/146-faz105-reinit-stretch-datadog.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz105] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_reinit_stretch.rs")) {
  console.error("[faz105] queue reinit stretch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_reinit_stretch_view")) {
  console.error("[faz105] queue reinit stretch tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-access-log-gap-stale.mjs")) {
  console.error("[faz105] access log gap stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-datadog-monitor-tag-sync.mjs")) {
  console.error("[faz105] Datadog monitor tag sync missing");
  process.exit(1);
}

console.log("[faz105] OK");
