#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/adr/050-faz9-drm-vulkan-iam.md",
  "crates/lertiva-bridge/src/object_store_presign_iam.rs",
]) {
  if (!existsSync(p)) {
    console.error(`[faz9] missing ${p}`);
    process.exit(1);
  }
}

const core = readFileSync("crates/lertiva-core/src/osr_dmabuf.rs", "utf8");
if (!core.includes("drm_prime_fd") || !core.includes("real_prime_fd_enabled")) {
  console.error("[faz9] drm prime fd incomplete");
  process.exit(1);
}

const gpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!gpu.includes("vulkan_dma_buf_import_enabled")) {
  console.error("[faz9] vulkan import missing");
  process.exit(1);
}

console.log("[faz9] OK");
