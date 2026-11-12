#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of ["docs/adr/515-faz461-present-resubmit-dynatrace.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz461] missing ${p}`);
    process.exit(1);
  }
}

if (
  !existsSync(
    "crates/lertiva-osr-gpu/src/vulkan_present_queue_present_resubmit_gate_stretch.rs"
  )
) {
  console.error("[faz461] present resubmit gate stretch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_present_resubmit_gate_stretch_view")) {
  console.error("[faz461] present resubmit gate stretch tauri missing");
  process.exit(1);
}

const libGpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!libGpu.includes("vk_present_queue_present_resubmit_gate_stretch = true")) {
  console.error("[faz461] present resubmit gate stretch wiring missing");
  process.exit(1);
}

execSync("node scripts/verify-grafana-audit-multipart-upload-stale-notify.mjs", {
  stdio: "inherit",
});
execSync(
  "node scripts/verify-branch-drift-dynatrace-deployment-marker-tag-sync.mjs",
  { stdio: "inherit" }
);

console.log("[faz461] OK");
