#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/118-faz77-flush-victorops.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz77] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_flush_barrier.rs")) {
  console.error("[faz77] queue flush barrier module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_flush_barrier_view")) {
  console.error("[faz77] queue flush tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-access-log-ship-stale.mjs")) {
  console.error("[faz77] access log ship stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-victorops-timeline-tag-sync.mjs")) {
  console.error("[faz77] VictorOps timeline tag sync missing");
  process.exit(1);
}

console.log("[faz77] OK");
