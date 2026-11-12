#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/074-faz33-dispatch-grafana-org-branch-api.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz33] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_dispatch.rs")) {
  console.error("[faz33] vulkan_dispatch missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_dispatch_present_view")) {
  console.error("[faz33] dispatch tauri command missing");
  process.exit(1);
}

const routes = readFileSync("crates/lertiva-integration-http/src/routes.rs", "utf8");
if (!routes.includes("/v1/status/grafana-org-secrets")) {
  console.error("[faz33] org secrets route missing");
  process.exit(1);
}

console.log("[faz33] OK");
