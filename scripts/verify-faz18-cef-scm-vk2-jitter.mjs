#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/059-faz18-cef-scm-vk2-jitter.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz18] missing ${p}`);
    process.exit(1);
  }
}

const memfd = readFileSync("crates/lertiva-core/src/osr_fd_memfd.rs", "utf8");
if (!memfd.includes("send_cef_prime_fd")) {
  console.error("[faz18] cef scm send missing");
  process.exit(1);
}

const gpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!gpu.includes("vulkan_bind_image_memory2_enabled")) {
  console.error("[faz18] vkBindImageMemory2 missing");
  process.exit(1);
}

const refresh = readFileSync(
  "crates/lertiva-bridge/src/object_store_presign_refresh.rs",
  "utf8",
);
if (!refresh.includes("presign_backoff_jitter_enabled")) {
  console.error("[faz18] presign jitter missing");
  process.exit(1);
}

console.log("[faz18] OK");
