#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/112-faz71-compositor-checksum-gitlab.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz71] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_compositor_layer_submit.rs")) {
  console.error("[faz71] compositor layer submit module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_compositor_layer_submit_view")) {
  console.error("[faz71] compositor submit tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-checksum-manifest-stale.mjs")) {
  console.error("[faz71] checksum manifest stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-gitlab-mr-label-sync.mjs")) {
  console.error("[faz71] GitLab MR label sync bridge missing");
  process.exit(1);
}

console.log("[faz71] OK");
