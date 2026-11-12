#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/067-faz26-live-surface-grafana-check.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz26] missing ${p}`);
    process.exit(1);
  }
}

const gpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!gpu.includes("tauri_wgpu_surface_live_enabled")) {
  console.error("[faz26] live surface spike missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_live_surface_view")) {
  console.error("[faz26] tauri live surface command missing");
  process.exit(1);
}

const routes = readFileSync("crates/lertiva-integration-http/src/routes.rs", "utf8");
if (!routes.includes("/v1/status/grafana-cloud")) {
  console.error("[faz26] grafana cloud route missing");
  process.exit(1);
}

const check = readFileSync(".github/workflows/check.yml", "utf8");
if (!check.includes("renderer-profile-matrix") || !check.includes("integration-profile-smoke")) {
  console.error("[faz26] check workflow profile jobs missing");
  process.exit(1);
}

console.log("[faz26] OK");
