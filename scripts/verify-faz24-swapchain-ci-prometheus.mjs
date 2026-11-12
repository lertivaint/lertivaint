#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/065-faz24-swapchain-ci-prometheus.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz24] missing ${p}`);
    process.exit(1);
  }
}

const gpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!gpu.includes("tauri_wgpu_swapchain_present_enabled")) {
  console.error("[faz24] swapchain present missing");
  process.exit(1);
}

const routes = readFileSync("crates/lertiva-integration-http/src/routes.rs", "utf8");
if (!routes.includes("/v1/metrics/prometheus")) {
  console.error("[faz24] prometheus route missing");
  process.exit(1);
}

const workflow = readFileSync(".github/workflows/rust-matrix.yml", "utf8");
if (!workflow.includes("profile-verify")) {
  console.error("[faz24] CI profile matrix missing");
  process.exit(1);
}

console.log("[faz24] OK");
