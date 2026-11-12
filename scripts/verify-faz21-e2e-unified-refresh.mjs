#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/062-faz21-e2e-unified-refresh.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz21] missing ${p}`);
    process.exit(1);
  }
}

const dmabuf = readFileSync("crates/lertiva-core/src/osr_dmabuf.rs", "utf8");
if (!dmabuf.includes("cef_scm_wgpu_e2e_enabled")) {
  console.error("[faz21] cef scm wgpu e2e missing");
  process.exit(1);
}

const renderer = readFileSync("crates/lertiva-renderer/src/lib.rs", "utf8");
if (!renderer.includes("renderer_shim_fd_scm_sent")) {
  console.error("[faz21] renderer e2e hop missing");
  process.exit(1);
}

const gpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!gpu.includes("cef_scm_wgpu_e2e_bind_spike")) {
  console.error("[faz21] gpu e2e bind missing");
  process.exit(1);
}

const unified = readFileSync(
  "crates/lertiva-bridge/src/object_store_unified_refresh.rs",
  "utf8",
);
if (!unified.includes("unified_credential_refresh_enabled")) {
  console.error("[faz21] unified refresh missing");
  process.exit(1);
}

console.log("[faz21] OK");
