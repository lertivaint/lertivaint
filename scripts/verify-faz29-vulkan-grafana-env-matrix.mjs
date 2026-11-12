#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/070-faz29-vulkan-grafana-env-matrix.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz29] missing ${p}`);
    process.exit(1);
  }
}

const gpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!gpu.includes("vulkan_present_queue_enabled")) {
  console.error("[faz29] vulkan present queue missing");
  process.exit(1);
}

const deploy = readFileSync(".github/workflows/deploy.yml", "utf8");
if (!deploy.includes("matrix:") || !deploy.includes("staging")) {
  console.error("[faz29] deploy environment matrix missing");
  process.exit(1);
}

const routes = readFileSync("crates/lertiva-integration-http/src/routes.rs", "utf8");
if (!routes.includes("/v1/status/grafana-contact-provision")) {
  console.error("[faz29] grafana contact provision route missing");
  process.exit(1);
}

console.log("[faz29] OK");
