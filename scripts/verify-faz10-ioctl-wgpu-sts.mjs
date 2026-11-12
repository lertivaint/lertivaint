#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/adr/051-faz10-ioctl-wgpu-sts.md",
  "crates/lertiva-bridge/src/object_store_sts.rs",
]) {
  if (!existsSync(p)) {
    console.error(`[faz10] missing ${p}`);
    process.exit(1);
  }
}

const core = readFileSync("crates/lertiva-core/src/osr_dmabuf.rs", "utf8");
if (!core.includes("probe_dma_buf_sync") || !core.includes("dma_buf_ioctl_status")) {
  console.error("[faz10] dma buf ioctl incomplete");
  process.exit(1);
}

const gpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!gpu.includes("wgpu_texture_bind_enabled")) {
  console.error("[faz10] wgpu bind missing");
  process.exit(1);
}

console.log("[faz10] OK");
