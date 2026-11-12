#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/086-faz45-fence-inventory-datadog.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz45] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_fence_recycle.rs")) {
  console.error("[faz45] present fence recycle module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_fence_recycle_view")) {
  console.error("[faz45] present fence recycle tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/manifest-grafana-audit-inventory.mjs")) {
  console.error("[faz45] audit inventory manifest script missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-datadog-events.mjs")) {
  console.error("[faz45] Datadog events bridge missing");
  process.exit(1);
}

console.log("[faz45] OK");
