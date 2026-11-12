#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/058-faz17-cef-vulkan-exp-backoff.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz17] missing ${p}`);
    process.exit(1);
  }
}

const core = readFileSync("crates/lertiva-core/src/osr_dmabuf.rs", "utf8");
if (!core.includes("cef_real_dmabuf_fd_enabled")) {
  console.error("[faz17] cef real dmabuf missing");
  process.exit(1);
}

const gpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!gpu.includes("vulkan_memory_bind_enabled")) {
  console.error("[faz17] vulkan memory bind missing");
  process.exit(1);
}

const refresh = readFileSync(
  "crates/lertiva-bridge/src/object_store_presign_refresh.rs",
  "utf8",
);
if (!refresh.includes("presign_backoff_exponential_enabled")) {
  console.error("[faz17] exponential backoff missing");
  process.exit(1);
}

console.log("[faz17] OK");
