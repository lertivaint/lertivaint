#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/082-faz41-region-glacier-statuspage.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz41] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_region.rs")) {
  console.error("[faz41] present region module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_region_view")) {
  console.error("[faz41] present region tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/transition-grafana-audit-glacier.mjs")) {
  console.error("[faz41] glacier transition missing");
  process.exit(1);
}

if (!existsSync("scripts/update-branch-drift-statuspage.mjs")) {
  console.error("[faz41] statuspage update missing");
  process.exit(1);
}

console.log("[faz41] OK");
