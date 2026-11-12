#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/adr/048-faz7-cef-dmabuf-wgpu-s3-presign.md",
  "crates/lertiva-renderer/src/engine/cef_osr.rs",
]) {
  if (!existsSync(p)) {
    console.error(`[faz7] missing ${p}`);
    process.exit(1);
  }
}

const core = readFileSync("crates/lertiva-core/src/osr_dmabuf.rs", "utf8");
if (!core.includes("cef_accelerated_fd_stand_in_enabled")) {
  console.error("[faz7] missing cef_accelerated_fd_stand_in_enabled");
  process.exit(1);
}

const gpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!gpu.includes("upload_from_drm_prime_fd")) {
  console.error("[faz7] missing upload_from_drm_prime_fd");
  process.exit(1);
}

const bridge = readFileSync("crates/lertiva-bridge/src/object_store.rs", "utf8");
if (!bridge.includes("resolve_object_get_url") || !bridge.includes("PRESIGN_TEMPLATE")) {
  console.error("[faz7] presign incomplete");
  process.exit(1);
}

console.log("[faz7] OK");
