#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/adr/066-faz25-surface-grafana-smoke.md",
  "docs/grafana/osr-e2e-dashboard.json",
  "scripts/smoke-integration-production-profiles.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[faz25] missing ${p}`);
    process.exit(1);
  }
}

const gpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!gpu.includes("tauri_wgpu_surface_swapchain_enabled")) {
  console.error("[faz25] surface swapchain spike missing");
  process.exit(1);
}

const routes = readFileSync("crates/lertiva-integration-http/src/routes.rs", "utf8");
if (!routes.includes("/v1/status/renderer-profile")) {
  console.error("[faz25] renderer profile route missing");
  process.exit(1);
}

const dash = readFileSync("docs/grafana/osr-e2e-dashboard.json", "utf8");
if (!dash.includes("lertivaint_osr_e2e_wired_spike_total")) {
  console.error("[faz25] grafana dashboard incomplete");
  process.exit(1);
}

console.log("[faz25] OK");
