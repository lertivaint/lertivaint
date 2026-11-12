#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/060-faz19-scm-vk-real-jitter-cap.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz19] missing ${p}`);
    process.exit(1);
  }
}

const memfd = readFileSync("crates/lertiva-core/src/osr_fd_memfd.rs", "utf8");
if (!memfd.includes("cef_scm_dmabuf_validate_enabled")) {
  console.error("[faz19] scm dmabuf validate missing");
  process.exit(1);
}

const gpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!gpu.includes("vulkan_real_memory_bind_enabled")) {
  console.error("[faz19] vulkan real memory bind missing");
  process.exit(1);
}

const refresh = readFileSync(
  "crates/lertiva-bridge/src/object_store_presign_refresh.rs",
  "utf8",
);
if (!refresh.includes("presign_jitter_random_enabled")) {
  console.error("[faz19] presign jitter random missing");
  process.exit(1);
}
if (!refresh.includes("presign_backoff_max_ms")) {
  console.error("[faz19] presign backoff max missing");
  process.exit(1);
}

console.log("[faz19] OK");
