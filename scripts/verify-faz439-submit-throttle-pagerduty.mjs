#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of ["docs/adr/493-faz439-submit-throttle-pagerduty.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz439] missing ${p}`);
    process.exit(1);
  }
}

if (
  !existsSync(
    "crates/lertiva-osr-gpu/src/vulkan_present_queue_submit_throttle_stretch.rs"
  )
) {
  console.error("[faz439] submit throttle stretch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_submit_throttle_stretch_view")) {
  console.error("[faz439] submit throttle stretch tauri missing");
  process.exit(1);
}

const libGpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!libGpu.includes("vk_present_queue_submit_throttle_stretch = true")) {
  console.error("[faz439] submit throttle stretch wiring missing");
  process.exit(1);
}

execSync("node scripts/verify-grafana-audit-access-log-gap-stale-notify.mjs", {
  stdio: "inherit",
});
execSync("node scripts/verify-branch-drift-pagerduty-schedule-tag-sync.mjs", {
  stdio: "inherit",
});

console.log("[faz439] OK");
