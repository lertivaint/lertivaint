#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of ["docs/adr/487-faz433-display-phase-datadog.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz433] missing ${p}`);
    process.exit(1);
  }
}

if (
  !existsSync(
    "crates/lertiva-osr-gpu/src/vulkan_present_queue_display_phase_lock_stretch.rs"
  )
) {
  console.error("[faz433] display phase lock stretch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_display_phase_lock_stretch_view")) {
  console.error("[faz433] display phase lock stretch tauri missing");
  process.exit(1);
}

const libGpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!libGpu.includes("vk_present_queue_display_phase_lock_stretch = true")) {
  console.error("[faz433] display phase lock stretch wiring missing");
  process.exit(1);
}

execSync("node scripts/verify-grafana-audit-event-notify-stale-notify.mjs", {
  stdio: "inherit",
});
execSync("node scripts/verify-branch-drift-datadog-monitor-tag-sync.mjs", {
  stdio: "inherit",
});

console.log("[faz433] OK");
