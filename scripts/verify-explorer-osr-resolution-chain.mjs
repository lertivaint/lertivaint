#!/usr/bin/env node
/** OSR üretim zinciri: view env ↔ SHM bütçe ↔ shell canvas layout. */
import { readFileSync } from "node:fs";

const errors = [];

function mustInclude(path, needle, label) {
  const text = readFileSync(path, "utf8");
  if (!text.includes(needle)) {
    errors.push(`${path}: missing ${label}`);
  }
}

mustInclude(
  "crates/lertiva-core/src/osr_shm.rs",
  "product_shm_byte_budget",
  "SHM budget helper",
);
mustInclude(
  "crates/lertiva-bridge/src/renderer_env.rs",
  "LERTIVAINT_OSR_SHM_MAX_BYTES",
  "renderer SHM max env",
);
mustInclude("apps/explorer-desktop/ui/main.js", "displayWidth", "layout uses display pixels");
mustInclude("apps/explorer-desktop/ui/main.js", "osrPreviewTooBlockyForFrame", "blocks 160px fallback");
mustInclude(
  "apps/explorer-desktop/src-tauri/src/lib.rs",
  "0.0.38-osr-resolution-chain",
  "shell wave",
);

if (!readFileSync("crates/lertiva-bridge/src/renderer_env.rs", "utf8").includes("1536")) {
  errors.push("renderer_env: default OSR view width 1536");
}

if (errors.length) {
  console.error("verify-explorer-osr-resolution-chain: FAIL");
  for (const e of errors) console.error(" -", e);
  process.exit(1);
}
console.log("verify-explorer-osr-resolution-chain: ok");