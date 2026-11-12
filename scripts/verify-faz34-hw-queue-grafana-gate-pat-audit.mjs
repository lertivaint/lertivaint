#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/075-faz34-hw-queue-grafana-gate-pat-audit.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz34] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_hw_queue_submit.rs")) {
  console.error("[faz34] hw queue submit module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_hw_queue_submit_view")) {
  console.error("[faz34] tauri hw submit command missing");
  process.exit(1);
}

console.log("[faz34] OK");
