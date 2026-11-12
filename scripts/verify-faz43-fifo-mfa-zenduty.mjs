#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/084-faz43-fifo-mfa-zenduty.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz43] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_mode_fifo.rs")) {
  console.error("[faz43] present mode FIFO module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_mode_fifo_view")) {
  console.error("[faz43] present mode FIFO tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/apply-grafana-audit-mfa-delete-lock.mjs")) {
  console.error("[faz43] MFA delete lock script missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-zenduty.mjs")) {
  console.error("[faz43] Zenduty bridge missing");
  process.exit(1);
}

console.log("[faz43] OK");
