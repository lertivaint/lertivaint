#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/222-faz181-present-resubmit-gate-dynatrace.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz181] missing ${p}`);
    process.exit(1);
  }
}

if (
  !existsSync(
    "crates/lertiva-osr-gpu/src/vulkan_present_queue_present_resubmit_gate_stretch.rs"
  )
) {
  console.error("[faz181] queue present resubmit gate stretch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_present_resubmit_gate_stretch_view")) {
  console.error("[faz181] queue present resubmit gate stretch tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-multipart-upload-stale.mjs")) {
  console.error("[faz181] multipart upload stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-dynatrace-deployment-marker-tag-sync.mjs")) {
  console.error("[faz181] Dynatrace deployment marker tag sync missing");
  process.exit(1);
}

const libGpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!libGpu.includes("vk_present_queue_present_resubmit_gate_stretch = true")) {
  console.error("[faz181] present resubmit gate vsync gate wiring missing");
  process.exit(1);
}

console.log("[faz181] OK");
