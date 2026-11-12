#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/091-faz50-colorspace-inventory-victorops.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz50] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_color_space.rs")) {
  console.error("[faz50] color space module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_color_space_view")) {
  console.error("[faz50] color space tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/run-grafana-audit-inventory-verify.mjs")) {
  console.error("[faz50] inventory verify script missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-victorops.mjs")) {
  console.error("[faz50] VictorOps bridge missing");
  process.exit(1);
}

console.log("[faz50] OK");
