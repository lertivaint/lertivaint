#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/453-faz412-vsync-rearm-gitlab.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz412] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_vsync_rearm_latch_stretch.rs")) {
  console.error("[faz412] queue vsync rearm latch stretch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_vsync_rearm_latch_stretch_view")) {
  console.error("[faz412] queue vsync rearm latch stretch tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-presign-get-stale.mjs")) {
  console.error("[faz412] presign get stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-gitlab-mr-label-tag-sync.mjs")) {
  console.error("[faz412] GitLab MR label tag sync missing");
  process.exit(1);
}

const libGpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!libGpu.includes("vk_present_queue_vsync_rearm_latch_stretch = true")) {
  console.error("[faz412] vsync rearm latch stretch wiring missing");
  process.exit(1);
}

console.log("[faz412] OK");
