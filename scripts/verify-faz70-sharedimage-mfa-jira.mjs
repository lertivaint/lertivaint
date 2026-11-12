#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/111-faz70-sharedimage-mfa-jira.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz70] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_shared_image_handoff.rs")) {
  console.error("[faz70] shared image handoff module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_shared_image_handoff_view")) {
  console.error("[faz70] shared image handoff tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-mfa-delete-pending.mjs")) {
  console.error("[faz70] MFA delete pending notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-jira-component-sync.mjs")) {
  console.error("[faz70] Jira component sync bridge missing");
  process.exit(1);
}

console.log("[faz70] OK");
