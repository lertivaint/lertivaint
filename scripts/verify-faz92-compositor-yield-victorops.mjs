#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/133-faz92-compositor-yield-victorops.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz92] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_compositor_yield_gate.rs")) {
  console.error("[faz92] queue compositor yield gate module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_compositor_yield_gate_view")) {
  console.error("[faz92] queue compositor yield tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-checksum-manifest-stale.mjs")) {
  console.error("[faz92] checksum manifest stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-victorops-timeline-tag-sync.mjs")) {
  console.error("[faz92] VictorOps timeline tag sync missing");
  process.exit(1);
}

console.log("[faz92] OK");
