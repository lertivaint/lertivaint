#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of ["docs/adr/472-faz418-frame-pacing-sumo.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz418] missing ${p}`);
    process.exit(1);
  }
}

if (
  !existsSync(
    "crates/lertiva-osr-gpu/src/vulkan_present_queue_frame_pacing_latch_stretch.rs"
  )
) {
  console.error("[faz418] frame pacing latch stretch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_frame_pacing_latch_stretch_view")) {
  console.error("[faz418] frame pacing latch stretch tauri missing");
  process.exit(1);
}

const libGpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!libGpu.includes("vk_present_queue_frame_pacing_latch_stretch = true")) {
  console.error("[faz418] frame pacing latch stretch wiring missing");
  process.exit(1);
}

execSync("node scripts/verify-grafana-audit-inventory-stale-notify.mjs", {
  stdio: "inherit",
});
execSync("node scripts/verify-branch-drift-sumo-logic-event-tag-sync.mjs", {
  stdio: "inherit",
});

console.log("[faz418] OK");
