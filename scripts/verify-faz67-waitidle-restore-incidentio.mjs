#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of ["docs/adr/108-faz67-waitidle-restore-incidentio.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz67] missing ${p}`);
    process.exit(1);
  }
}

if (!existsSync("crates/lertiva-osr-gpu/src/vulkan_present_wait_idle_barrier.rs")) {
  console.error("[faz67] wait idle barrier module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_wait_idle_barrier_view")) {
  console.error("[faz67] wait idle barrier tauri missing");
  process.exit(1);
}

if (!existsSync("scripts/notify-grafana-audit-restore-point-expiry.mjs")) {
  console.error("[faz67] restore point expiry notify missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-incidentio-timeline-note.mjs")) {
  console.error("[faz67] Incident.io timeline note bridge missing");
  process.exit(1);
}

console.log("[faz67] OK");
