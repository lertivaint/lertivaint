#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/123-faz82-reinit-victorops.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz82] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_reinit_handshake.rs")) {
  console.error("[faz82] queue reinit handshake module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_reinit_handshake_view")) {
  console.error("[faz82] queue reinit tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-inventory-delivery-stale.mjs")) {
  console.error("[faz82] inventory delivery stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-victorops-timeline-tag-sync.mjs")) {
  console.error("[faz82] VictorOps timeline tag sync missing");
  process.exit(1);
}

console.log("[faz82] OK");
