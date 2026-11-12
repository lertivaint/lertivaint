#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/149-faz108-submit-relink-xmatters.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz108] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_submit_relink_stretch.rs")) {
  console.error("[faz108] queue submit relink stretch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_submit_relink_stretch_view")) {
  console.error("[faz108] queue submit relink stretch tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-presign-expiry-stale.mjs")) {
  console.error("[faz108] presign expiry stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-xmatters-note-tag-sync.mjs")) {
  console.error("[faz108] xMatters note tag sync missing");
  process.exit(1);
}

console.log("[faz108] OK");
