#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/061-faz20-cef-live-wgpu-sts.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz20] missing ${p}`);
    process.exit(1);
  }
}

const dmabuf = readFileSync("crates/lertiva-core/src/osr_dmabuf.rs", "utf8");
if (!dmabuf.includes("cef_accelerated_paint_live_enabled")) {
  console.error("[faz20] cef accelerated paint live missing");
  process.exit(1);
}

const renderer = readFileSync("crates/lertiva-renderer/src/lib.rs", "utf8");
if (!renderer.includes("record_cef_accelerated_paint_live_tick")) {
  console.error("[faz20] renderer live loop missing");
  process.exit(1);
}

const gpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!gpu.includes("wgpu_validated_prime_import_enabled")) {
  console.error("[faz20] wgpu validated prime import missing");
  process.exit(1);
}

const sts = readFileSync("crates/lertiva-bridge/src/object_store_sts_refresh.rs", "utf8");
if (!sts.includes("sts_refresh_coalesce_enabled")) {
  console.error("[faz20] sts refresh coalesce missing");
  process.exit(1);
}

console.log("[faz20] OK");
