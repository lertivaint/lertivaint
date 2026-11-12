#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/adr/053-faz12-kms-wgpu-sts-live.md",
  "crates/lertiva-bridge/src/object_store_sts_live.rs",
]) {
  if (!existsSync(p)) {
    console.error(`[faz12] missing ${p}`);
    process.exit(1);
  }
}

const core = readFileSync("crates/lertiva-core/src/osr_dmabuf.rs", "utf8");
if (!core.includes("kms_dmabuf_export_enabled")) {
  console.error("[faz12] kms export missing");
  process.exit(1);
}

const gpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!gpu.includes("wgpu_external_texture_api_enabled")) {
  console.error("[faz12] external texture api missing");
  process.exit(1);
}

console.log("[faz12] OK");
