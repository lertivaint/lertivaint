#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/093-faz52-eotf-multipart-servicenow.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz52] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_eotf_curve.rs")) {
  console.error("[faz52] EOTF module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_eotf_curve_view")) {
  console.error("[faz52] EOTF tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/upload-grafana-audit-multipart.mjs")) {
  console.error("[faz52] multipart upload missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-servicenow.mjs")) {
  console.error("[faz52] ServiceNow bridge missing");
  process.exit(1);
}

console.log("[faz52] OK");
