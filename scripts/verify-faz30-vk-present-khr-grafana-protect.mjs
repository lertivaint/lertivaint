#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/071-faz30-vk-present-khr-grafana-protect.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz30] missing ${p}`);
    process.exit(1);
  }
}

const gpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!gpu.includes("vulkan_queue_present_khr_enabled")) {
  console.error("[faz30] vkQueuePresentKHR spike missing");
  process.exit(1);
}

if (!existsSync("scripts/apply-grafana-contact.mjs")) {
  console.error("[faz30] grafana apply script missing");
  process.exit(1);
}

if (!existsSync("docs/deploy/environment-protection-rules.json")) {
  console.error("[faz30] environment protection rules missing");
  process.exit(1);
}

console.log("[faz30] OK");
