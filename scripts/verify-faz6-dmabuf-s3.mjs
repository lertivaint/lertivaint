#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/adr/046-dmabuf-fd-zero-copy-stand-in.md",
  "docs/adr/047-object-store-s3-compat.md",
  "crates/lertiva-bridge/src/object_store.rs",
]) {
  if (!existsSync(p)) {
    console.error(`[faz6-dmabuf-s3] missing ${p}`);
    process.exit(1);
  }
}

const core = readFileSync("crates/lertiva-core/src/osr_dmabuf.rs", "utf8");
if (!core.includes("fd_stand_in_enabled")) {
  console.error("[faz6-dmabuf-s3] missing fd_stand_in_enabled");
  process.exit(1);
}

const bridge = readFileSync("crates/lertiva-bridge/src/object_store.rs", "utf8");
if (!bridge.includes("resolve_object_store_base") || !bridge.includes("If-None-Match")) {
  console.error("[faz6-dmabuf-s3] object_store incomplete");
  process.exit(1);
}

console.log("[faz6-dmabuf-s3] OK");
