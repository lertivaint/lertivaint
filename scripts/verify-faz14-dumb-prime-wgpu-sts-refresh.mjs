#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/adr/055-faz14-dumb-prime-wgpu-sts-refresh.md",
  "crates/lertiva-bridge/src/object_store_sts_refresh.rs",
]) {
  if (!existsSync(p)) {
    console.error(`[faz14] missing ${p}`);
    process.exit(1);
  }
}

const core = readFileSync("crates/lertiva-core/src/osr_dmabuf.rs", "utf8");
if (!core.includes("kms_dumb_buffer_prime_enabled")) {
  console.error("[faz14] dumb prime missing");
  process.exit(1);
}

const gpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!gpu.includes("wgpu_create_external_texture_enabled")) {
  console.error("[faz14] create external texture missing");
  process.exit(1);
}

console.log("[faz14] OK");
