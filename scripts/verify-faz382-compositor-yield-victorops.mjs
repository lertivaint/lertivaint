#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/423-faz382-compositor-yield-victorops.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz382] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_compositor_yield_stretch.rs")) {
  console.error("[faz382] queue compositor yield stretch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_compositor_yield_stretch_view")) {
  console.error("[faz382] queue compositor yield stretch tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-checksum-manifest-stale.mjs")) {
  console.error("[faz382] checksum manifest stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-victorops-timeline-tag-sync.mjs")) {
  console.error("[faz382] VictorOps timeline tag sync missing");
  process.exit(1);
}

const libGpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!libGpu.includes("vk_present_queue_compositor_yield_stretch = true")) {
  console.error("[faz382] compositor yield stretch wiring missing");
  process.exit(1);
}

console.log("[faz382] OK");
