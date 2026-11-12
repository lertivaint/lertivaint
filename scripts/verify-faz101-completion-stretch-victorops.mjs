#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/142-faz101-completion-stretch-victorops.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz101] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_completion_stretch.rs")) {
  console.error("[faz101] queue completion stretch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_completion_stretch_view")) {
  console.error("[faz101] queue completion stretch tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-ship-completion-stale.mjs")) {
  console.error("[faz101] ship completion stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-victorops-timeline-tag-sync.mjs")) {
  console.error("[faz101] VictorOps timeline tag sync missing");
  process.exit(1);
}

console.log("[faz101] OK");
