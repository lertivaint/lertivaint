#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of ["docs/adr/516-faz462-compositor-yield-victorops.md"]) {
  if (!existsSync(p)) {
    console.error(`[faz462] missing ${p}`);
    process.exit(1);
  }
}

if (
  !existsSync(
    "crates/lertiva-osr-gpu/src/vulkan_present_queue_compositor_yield_stretch.rs"
  )
) {
  console.error("[faz462] compositor yield stretch module missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("stage_osr_gpu_vk_present_queue_compositor_yield_stretch_view")) {
  console.error("[faz462] compositor yield stretch tauri missing");
  process.exit(1);
}

const libGpu = readFileSync("crates/lertiva-osr-gpu/src/lib.rs", "utf8");
if (!libGpu.includes("vk_present_queue_compositor_yield_stretch = true")) {
  console.error("[faz462] compositor yield stretch wiring missing");
  process.exit(1);
}

execSync("node scripts/verify-grafana-audit-checksum-manifest-stale-notify.mjs", {
  stdio: "inherit",
});
execSync("node scripts/verify-branch-drift-victorops-timeline-tag-sync.mjs", {
  stdio: "inherit",
});

console.log("[faz462] OK");
