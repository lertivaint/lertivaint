#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/092-faz51-gamma-accesslog-xmatters.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz51] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_gamma_ramp.rs")) {
  console.error("[faz51] gamma ramp module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_gamma_ramp_view")) {
  console.error("[faz51] gamma ramp tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/ship-grafana-audit-access-log.mjs")) {
  console.error("[faz51] access log ship missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-xmatters.mjs")) {
  console.error("[faz51] xMatters bridge missing");
  process.exit(1);
}

console.log("[faz51] OK");
