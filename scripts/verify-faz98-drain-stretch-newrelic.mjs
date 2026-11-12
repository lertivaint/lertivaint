#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/139-faz98-drain-stretch-newrelic.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz98] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_drain_stretch.rs")) {
  console.error("[faz98] queue drain stretch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_drain_stretch_view")) {
  console.error("[faz98] queue drain stretch tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-restore-point-expiry-stale.mjs")) {
  console.error("[faz98] restore point expiry stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-newrelic-event-tag-sync.mjs")) {
  console.error("[faz98] New Relic event tag sync missing");
  process.exit(1);
}

console.log("[faz98] OK");
