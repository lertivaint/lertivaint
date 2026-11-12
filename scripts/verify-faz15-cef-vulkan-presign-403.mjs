#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/adr/056-faz15-cef-vulkan-presign-403.md",
  "crates/lertiva-bridge/src/object_store_presign_refresh.rs",
]) {
  if (!existsSync(p)) {
    console.error(`[faz15] missing ${p}`);
    process.exit(1);
  }
}

const core = readFileSync("crates/lertiva-core/src/osr_dmabuf.rs", "utf8");
if (!core.includes("cef_dumb_buffer_handoff_enabled")) {
  console.error("[faz15] cef dumb handoff missing");
  process.exit(1);
}

const gpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!gpu.includes("vulkan_dumb_prime_import_enabled")) {
  console.error("[faz15] vulkan dumb prime missing");
  process.exit(1);
}

console.log("[faz15] OK");
