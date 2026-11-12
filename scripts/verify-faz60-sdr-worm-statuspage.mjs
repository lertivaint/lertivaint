#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/101-faz60-sdr-worm-statuspage.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz60] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_sdr_fallback_curve.rs")) {
  console.error("[faz60] SDR fallback module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_sdr_fallback_curve_view")) {
  console.error("[faz60] SDR fallback tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-worm-lock-complete.mjs")) {
  console.error("[faz60] WORM lock complete notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-statuspage-component.mjs")) {
  console.error("[faz60] Statuspage component bridge missing");
  process.exit(1);
}

console.log("[faz60] OK");
