#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/085-faz44-idle-replication-splunk.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz44] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_wait_idle.rs")) {
  console.error("[faz44] present wait idle module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_wait_idle_view")) {
  console.error("[faz44] present wait idle tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/apply-grafana-audit-replication-lock.mjs")) {
  console.error("[faz44] replication lock script missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-splunk-hec.mjs")) {
  console.error("[faz44] Splunk HEC bridge missing");
  process.exit(1);
}

console.log("[faz44] OK");
