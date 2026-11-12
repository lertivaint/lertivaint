#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/087-faz46-semaphore-restore-newrelic.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz46] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_semaphore_pool.rs")) {
  console.error("[faz46] present semaphore pool module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_semaphore_pool_view")) {
  console.error("[faz46] present semaphore pool tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/apply-grafana-audit-restore-point.mjs")) {
  console.error("[faz46] audit restore point script missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-newrelic-events.mjs")) {
  console.error("[faz46] New Relic events bridge missing");
  process.exit(1);
}

console.log("[faz46] OK");
