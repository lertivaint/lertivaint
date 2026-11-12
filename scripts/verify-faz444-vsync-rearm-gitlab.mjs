#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of ["docs/adr/498-faz444-vsync-rearm-gitlab.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz444] missing ${p}`);
    process.exit(1);
  }
}

if (
  !existsSync(
    "crates/lertiva-osr-gpu/src/vulkan_present_queue_vsync_rearm_latch_stretch.rs"
  )
) {
  console.error("[faz444] vsync rearm latch stretch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_vsync_rearm_latch_stretch_view")) {
  console.error("[faz444] vsync rearm latch stretch tauri missing");
  process.exit(1);
}

const libGpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!libGpu.includes("vk_present_queue_vsync_rearm_latch_stretch = true")) {
  console.error("[faz444] vsync rearm latch stretch wiring missing");
  process.exit(1);
}

execSync("node scripts/verify-grafana-audit-presign-get-stale-notify.mjs", {
  stdio: "inherit",
});
execSync("node scripts/verify-branch-drift-gitlab-mr-label-tag-sync.mjs", {
  stdio: "inherit",
});

console.log("[faz444] OK");
