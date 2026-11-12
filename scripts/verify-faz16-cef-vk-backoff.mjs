#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/057-faz16-cef-vk-backoff.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz16] missing ${p}`);
    process.exit(1);
  }
}

const core = readFileSync("crates/lertiva-core/src/osr_dmabuf.rs", "utf8");
if (!core.includes("cef_accelerated_dumb_fd_enabled")) {
  console.error("[faz16] cef accelerated dumb fd missing");
  process.exit(1);
}

const gpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!gpu.includes("vk_import_memory_fd_khr_enabled")) {
  console.error("[faz16] vk import memory fd missing");
  process.exit(1);
}

const refresh = readFileSync(
  "crates/lertiva-bridge/src/object_store_presign_refresh.rs",
  "utf8",
);
if (!refresh.includes("presign_backoff_enabled")) {
  console.error("[faz16] presign backoff missing");
  process.exit(1);
}

console.log("[faz16] OK");
