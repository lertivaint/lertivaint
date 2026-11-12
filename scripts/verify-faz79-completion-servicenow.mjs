#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/120-faz79-completion-servicenow.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz79] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_completion_fence.rs")) {
  console.error("[faz79] queue completion fence module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_completion_fence_view")) {
  console.error("[faz79] queue completion tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-replicate-notify-stale.mjs")) {
  console.error("[faz79] replicate notify stale missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-servicenow-catalog-tag-sync.mjs")) {
  console.error("[faz79] ServiceNow catalog tag sync missing");
  process.exit(1);
}

console.log("[faz79] OK");
