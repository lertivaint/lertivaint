#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/068-faz27-window-present-deploy.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz27] missing ${p}`);
    process.exit(1);
  }
}

const gpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!gpu.includes("tauri_wgpu_window_present_enabled")) {
  console.error("[faz27] window present spike missing");
  process.exit(1);
}

if (!existsSync("docs/grafana/osr-e2e-prometheus-alerts.yml")) {
  console.error("[faz27] grafana alerts missing");
  process.exit(1);
}

const deploy = readFileSync(".github/workflows/deploy.yml", "utf8");
if (!deploy.includes("renderer_profile") || !deploy.includes("render-deploy-profile-env")) {
  console.error("[faz27] deploy profile wiring missing");
  process.exit(1);
}

const routes = readFileSync("crates/lertiva-integration-http/src/routes.rs", "utf8");
if (!routes.includes("/v1/status/deploy-profile")) {
  console.error("[faz27] deploy profile route missing");
  process.exit(1);
}

console.log("[faz27] OK");
