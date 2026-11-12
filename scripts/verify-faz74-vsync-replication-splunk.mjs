#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/115-faz74-vsync-replication-splunk.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz74] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_vsync_arm.rs")) {
  console.error("[faz74] vsync arm module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_vsync_arm_view")) {
  console.error("[faz74] vsync arm tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-replication-lag-stale.mjs")) {
  console.error("[faz74] replication lag stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-splunk-saved-search-tag-sync.mjs")) {
  console.error("[faz74] Splunk saved search tag sync missing");
  process.exit(1);
}

console.log("[faz74] OK");
