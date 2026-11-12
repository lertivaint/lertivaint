#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/077-faz36-acquire-audit-store-drift.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz36] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_acquire_next_image.rs")) {
  console.error("[faz36] acquire module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_acquire_next_image_view")) {
  console.error("[faz36] acquire tauri missing");
  process.exit(1);
}

console.log("[faz36] OK");
