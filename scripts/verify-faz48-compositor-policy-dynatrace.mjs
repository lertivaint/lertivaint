#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/089-faz48-compositor-policy-dynatrace.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz48] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_compositor_layer.rs")) {
  console.error("[faz48] compositor layer module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_compositor_layer_view")) {
  console.error("[faz48] compositor layer tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/apply-grafana-audit-bucket-policy-lock.mjs")) {
  console.error("[faz48] bucket policy lock script missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-dynatrace-events.mjs")) {
  console.error("[faz48] Dynatrace bridge missing");
  process.exit(1);
}

console.log("[faz48] OK");
