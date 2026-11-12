#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/103-faz62-metadata-presign-xmatters.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz62] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_metadata_embed_tag.rs")) {
  console.error("[faz62] metadata embed tag module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_metadata_embed_tag_view")) {
  console.error("[faz62] metadata tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-presign-expiry.mjs")) {
  console.error("[faz62] presign expiry notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-xmatters-note.mjs")) {
  console.error("[faz62] xMatters note bridge missing");
  process.exit(1);
}

console.log("[faz62] OK");
