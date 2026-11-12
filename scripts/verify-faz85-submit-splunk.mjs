#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/126-faz85-submit-splunk.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz85] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_submit_relink_handshake.rs")) {
  console.error("[faz85] queue submit relink handshake module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_submit_relink_handshake_view")) {
  console.error("[faz85] queue submit relink tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-replication-lag-stale.mjs")) {
  console.error("[faz85] replication lag stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-splunk-saved-search-tag-sync.mjs")) {
  console.error("[faz85] Splunk saved search tag sync missing");
  process.exit(1);
}

console.log("[faz85] OK");
