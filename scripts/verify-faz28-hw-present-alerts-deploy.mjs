#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/069-faz28-hw-present-alerts-deploy.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz28] missing ${p}`);
    process.exit(1);
  }
}

const gpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!gpu.includes("tauri_wgpu_hw_present_enabled")) {
  console.error("[faz28] hw present spike missing");
  process.exit(1);
}

const deploy = readFileSync(".github/workflows/deploy.yml", "utf8");
if (!deploy.includes("DEPLOY_RENDERER_PROFILE")) {
  console.error("[faz28] deploy secret profile missing");
  process.exit(1);
}

const routes = readFileSync("crates/lertiva-integration-http/src/routes.rs", "utf8");
if (!routes.includes("/v1/status/grafana-alerts")) {
  console.error("[faz28] grafana alerts route missing");
  process.exit(1);
}

const alerts = readFileSync("docs/grafana/osr-e2e-prometheus-alerts.yml", "utf8");
if (!alerts.includes("notify: slack-explorer")) {
  console.error("[faz28] alert notify labels missing");
  process.exit(1);
}

console.log("[faz28] OK");
