#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/078-faz37-wsi-sigv4-drift-grafana.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz37] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_wsi_surface.rs")) {
  console.error("[faz37] wsi module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_wsi_surface_view")) {
  console.error("[faz37] wsi tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/put-grafana-audit-sigv4.mjs")) {
  console.error("[faz37] sigv4 put script missing");
  process.exit(1);
}

if (!existsSync("scripts/apply-branch-drift-grafana-alert.mjs")) {
  console.error("[faz37] drift grafana script missing");
  process.exit(1);
}

console.log("[faz37] OK");
