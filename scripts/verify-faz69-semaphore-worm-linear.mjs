#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/110-faz69-semaphore-worm-linear.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz69] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_semaphore_pool_warmup.rs")) {
  console.error("[faz69] semaphore pool warmup module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_semaphore_pool_warmup_view")) {
  console.error("[faz69] semaphore warmup tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-worm-lock-pending.mjs")) {
  console.error("[faz69] worm lock pending notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-linear-label-sync.mjs")) {
  console.error("[faz69] Linear label sync bridge missing");
  process.exit(1);
}

console.log("[faz69] OK");
