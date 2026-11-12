#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/adr/052-faz11-exporter-external-sts.md",
  "crates/lertiva-bridge/src/object_store_sts_assume.rs",
]) {
  if (!existsSync(p)) {
    console.error(`[faz11] missing ${p}`);
    process.exit(1);
  }
}

const core = readFileSync("crates/lertiva-core/src/osr_dmabuf.rs", "utf8");
if (!core.includes("dma_buf_exporter_enabled")) {
  console.error("[faz11] exporter missing");
  process.exit(1);
}

const gpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!gpu.includes("wgpu_external_texture_bind_enabled")) {
  console.error("[faz11] external bind missing");
  process.exit(1);
}

console.log("[faz11] OK");
