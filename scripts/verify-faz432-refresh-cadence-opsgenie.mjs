#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of ["docs/adr/486-faz432-refresh-cadence-opsgenie.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz432] missing ${p}`);
    process.exit(1);
  }
}

if (
  !existsSync(
    "crates/lertiva-osr-gpu/src/vulkan_present_queue_refresh_cadence_stretch.rs"
  )
) {
  console.error("[faz432] refresh cadence stretch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_refresh_cadence_stretch_view")) {
  console.error("[faz432] refresh cadence stretch tauri missing");
  process.exit(1);
}

const libGpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!libGpu.includes("vk_present_queue_refresh_cadence_stretch = true")) {
  console.error("[faz432] refresh cadence stretch wiring missing");
  process.exit(1);
}

execSync("node scripts/verify-grafana-audit-replicate-notify-stale-notify.mjs", {
  stdio: "inherit",
});
execSync("node scripts/verify-branch-drift-opsgenie-escalation-tag-sync.mjs", {
  stdio: "inherit",
});

console.log("[faz432] OK");
