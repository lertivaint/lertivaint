#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/099-faz58-pq-legalhold-newrelic.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz58] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_perceptual_quantizer.rs")) {
  console.error("[faz58] PQ module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_perceptual_quantizer_view")) {
  console.error("[faz58] PQ tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-legal-hold-release.mjs")) {
  console.error("[faz58] legal hold release notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-newrelic-issue.mjs")) {
  console.error("[faz58] New Relic issue bridge missing");
  process.exit(1);
}

console.log("[faz58] OK");
