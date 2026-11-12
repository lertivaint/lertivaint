#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/076-faz35-present-sync-grafana-audit-gh-api.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz35] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_sync.rs")) {
  console.error("[faz35] present sync module missing");
  process.exit(1);
}

const apply = readFileSync("scripts/apply-github-branch-protection.mjs", "utf8");
if (!apply.includes('gh", ["api"') && !apply.includes("gh\", [\"api\"")) {
  if (!apply.includes("spawnSync") || !apply.includes("gh")) {
    console.error("[faz35] branch protect must invoke gh api");
    process.exit(1);
  }
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_sync_view")) {
  console.error("[faz35] present sync tauri missing");
  process.exit(1);
}

console.log("[faz35] OK");
