#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/135-faz94-retire-defer-gitlab.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz94] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_retire_defer_gate.rs")) {
  console.error("[faz94] queue retire defer gate module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_retire_defer_gate_view")) {
  console.error("[faz94] queue retire defer tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-replication-lag-stale.mjs")) {
  console.error("[faz94] replication lag stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-gitlab-mr-label-tag-sync.mjs")) {
  console.error("[faz94] GitLab MR label tag sync missing");
  process.exit(1);
}

console.log("[faz94] OK");
