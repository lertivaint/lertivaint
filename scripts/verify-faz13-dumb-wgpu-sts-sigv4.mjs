#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/adr/054-faz13-dumb-wgpu-sts-sigv4.md",
  "crates/lertiva-bridge/src/object_store_sts_sigv4.rs",
]) {
  if (!existsSync(p)) {
    console.error(`[faz13] missing ${p}`);
    process.exit(1);
  }
}

const core = readFileSync("crates/lertiva-core/src/osr_dmabuf.rs", "utf8");
if (!core.includes("kms_dumb_buffer_ioctl_enabled")) {
  console.error("[faz13] dumb buffer ioctl missing");
  process.exit(1);
}

const gpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!gpu.includes("wgpu_external_texture_create_enabled")) {
  console.error("[faz13] external texture create missing");
  process.exit(1);
}

const sts = readFileSync("crates/lertiva-bridge/src/object_store_sts_sigv4.rs", "utf8");
if (!sts.includes("assume_role_sigv4_enabled")) {
  console.error("[faz13] sts sigv4 missing");
  process.exit(1);
}

console.log("[faz13] OK");
