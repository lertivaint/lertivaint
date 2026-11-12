#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/064-faz23-tauri-http-profile.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz23] missing ${p}`);
    process.exit(1);
  }
}

const gpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!gpu.includes("tauri_wgpu_external_texture_enabled")) {
  console.error("[faz23] tauri external texture missing");
  process.exit(1);
}

const env = readFileSync("crates/lertiva-bridge/src/renderer_env.rs", "utf8");
if (!env.includes("production_renderer_profile_catalog")) {
  console.error("[faz23] profile catalog missing");
  process.exit(1);
}

const routes = readFileSync("crates/lertiva-integration-http/src/routes.rs", "utf8");
if (!routes.includes("/v1/metrics/osr-e2e")) {
  console.error("[faz23] metrics route missing");
  process.exit(1);
}

console.log("[faz23] OK");
