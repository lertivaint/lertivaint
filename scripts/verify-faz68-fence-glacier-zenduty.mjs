#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/109-faz68-fence-glacier-zenduty.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz68] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_fence_recycle_batch.rs")) {
  console.error("[faz68] fence recycle batch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_fence_recycle_batch_view")) {
  console.error("[faz68] fence recycle batch tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-glacier-archive.mjs")) {
  console.error("[faz68] glacier archive notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-zenduty-oncall-override.mjs")) {
  console.error("[faz68] Zenduty on-call override bridge missing");
  process.exit(1);
}

console.log("[faz68] OK");
