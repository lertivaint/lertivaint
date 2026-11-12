#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/144-faz103-teardown-stretch-gitlab.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz103] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_teardown_stretch.rs")) {
  console.error("[faz103] queue teardown stretch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_teardown_stretch_view")) {
  console.error("[faz103] queue teardown stretch tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-replication-lag-stale.mjs")) {
  console.error("[faz103] replication lag stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-gitlab-mr-label-tag-sync.mjs")) {
  console.error("[faz103] GitLab MR label tag sync missing");
  process.exit(1);
}

console.log("[faz103] OK");
