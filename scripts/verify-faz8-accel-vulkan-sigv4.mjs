#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/adr/049-faz8-accel-shim-vulkan-sigv4.md",
  "native/cef_osr_shim/lertiva_cef_osr.h",
  "crates/lertiva-bridge/src/object_store_sigv4.rs",
]) {
  if (!existsSync(p)) {
    console.error(`[faz8] missing ${p}`);
    process.exit(1);
  }
}

const header = readFileSync("native/cef_osr_shim/lertiva_cef_osr.h", "utf8");
if (!header.includes("lertiva_cef_osr_navigate2")) {
  console.error("[faz8] missing navigate2");
  process.exit(1);
}

const gpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!gpu.includes("probe_vulkan_dma_buf_ext")) {
  console.error("[faz8] missing vulkan probe");
  process.exit(1);
}

const fd = readFileSync("crates/lertiva-core/src/osr_fd_memfd.rs", "utf8");
if (!fd.includes("send_raw_bgra_fd")) {
  console.error("[faz8] missing raw bgra scm");
  process.exit(1);
}

console.log("[faz8] OK");
