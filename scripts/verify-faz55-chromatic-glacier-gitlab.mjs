#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/096-faz55-chromatic-glacier-gitlab.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz55] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_chromatic_adaptation.rs")) {
  console.error("[faz55] chromatic adaptation module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_chromatic_adaptation_view")) {
  console.error("[faz55] chromatic tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-glacier-restore.mjs")) {
  console.error("[faz55] glacier restore notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-gitlab.mjs")) {
  console.error("[faz55] GitLab bridge missing");
  process.exit(1);
}

console.log("[faz55] OK");
