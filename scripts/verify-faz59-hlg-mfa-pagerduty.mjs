#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/100-faz59-hlg-mfa-pagerduty.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz59] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_hlg_ootf.rs")) {
  console.error("[faz59] HLG OOTF module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_hlg_ootf_view")) {
  console.error("[faz59] HLG tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-mfa-delete-complete.mjs")) {
  console.error("[faz59] MFA delete complete notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-pagerduty-schedule.mjs")) {
  console.error("[faz59] PagerDuty schedule bridge missing");
  process.exit(1);
}

console.log("[faz59] OK");
