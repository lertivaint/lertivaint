#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/095-faz54-widegamut-auditnotify-linear.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz54] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_wide_gamut_matrix.rs")) {
  console.error("[faz54] wide-gamut matrix module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_wide_gamut_matrix_view")) {
  console.error("[faz54] wide-gamut tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-event.mjs")) {
  console.error("[faz54] audit event notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-linear.mjs")) {
  console.error("[faz54] Linear bridge missing");
  process.exit(1);
}

console.log("[faz54] OK");
