#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/140-faz99-warmup-stretch-opsgenie.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz99] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_queue_warmup_stretch.rs")) {
  console.error("[faz99] queue warmup stretch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_warmup_stretch_view")) {
  console.error("[faz99] queue warmup stretch tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-presign-get-stale.mjs")) {
  console.error("[faz99] presign get stale notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-opsgenie-escalation-tag-sync.mjs")) {
  console.error("[faz99] Opsgenie escalation tag sync missing");
  process.exit(1);
}

console.log("[faz99] OK");
