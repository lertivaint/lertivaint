#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/063-faz22-tauri-profile-metrics.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz22] missing ${p}`);
    process.exit(1);
  }
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_e2e_texture_view")) {
  console.error("[faz22] tauri e2e texture view missing");
  process.exit(1);
}

const env = readFileSync("crates/lertiva-bridge/src/renderer_env.rs", "utf8");
if (!env.includes("apply_production_renderer_profile")) {
  console.error("[faz22] production profile missing");
  process.exit(1);
}

const metrics = readFileSync("crates/lertiva-core/src/osr_e2e_metrics.rs", "utf8");
if (!metrics.includes("record_sigv4_presign_e2e")) {
  console.error("[faz22] e2e metrics missing");
  process.exit(1);
}

console.log("[faz22] OK");
