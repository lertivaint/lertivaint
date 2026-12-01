#!/usr/bin/env node
/** P17 — OSR üç katman sekme zinciri program kapanışı (P11–P16). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-osr-tab-sync-program-complete-p17-v1";
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
if (!lib.includes("MAC_OSR_TAB_SYNC_PROGRAM_COMPLETE_CONTRACT") || !lib.includes(contract)) {
  errors.push("lib.rs: MAC_OSR_TAB_SYNC_PROGRAM_COMPLETE_CONTRACT");
}

const completeSh = path.join(
  root,
  "scripts/mac-explorer-osr-tab-sync-program-complete.sh",
);
if (!fs.existsSync(completeSh)) {
  errors.push("mac-explorer-osr-tab-sync-program-complete.sh missing");
} else {
  const sh = fs.readFileSync(completeSh, "utf8");
  if (!sh.includes(contract)) {
    errors.push("tab-sync-program-complete.sh: contract string");
  }
  for (const needle of [
    "verify-mac-osr-same-site-multi-tab.mjs",
    "verify-mac-osr-ui-paint-guard.mjs",
    "verify-mac-osr-committed-tab-telemetry.mjs",
    "verify-mac-osr-multi-window-routing.mjs",
    "verify-mac-osr-input-cef-lag.mjs",
    "verify-cpf2-cpf3-tab-sync-bridge.mjs",
    "mac-explorer-osr-daily-driver-signoff-chain.sh",
  ]) {
    if (!sh.includes(needle)) {
      errors.push(`tab-sync-program-complete.sh: missing ${needle}`);
    }
  }
  if (!sh.includes("--mac-field")) {
    errors.push("tab-sync-program-complete.sh: --mac-field saha hook");
  }
}

const dailySh = path.join(root, "scripts/mac-explorer-osr-daily-driver-program-complete.sh");
if (fs.existsSync(dailySh)) {
  const daily = fs.readFileSync(dailySh, "utf8");
  if (!daily.includes("verify-mac-osr-tab-sync-program-complete.mjs")) {
    errors.push("daily-driver-program-complete.sh: P17 verify hook");
  }
}

const doc = fs.readFileSync(
  path.join(root, "docs/osr-three-layer-tab-sync.md"),
  "utf8",
);
if (!doc.includes("P17")) {
  errors.push("osr-three-layer-tab-sync.md: P17 section");
}
if (!doc.includes("verify-cpf2-cpf3-tab-sync-bridge.mjs")) {
  errors.push("osr-three-layer-tab-sync.md: CPF-2/CPF-3 tab-sync bridge");
}

const smoke = path.join(root, "scripts/mac-explorer-osr-program-complete-smoke.sh");
if (fs.existsSync(smoke)) {
  const smokeTxt = fs.readFileSync(smoke, "utf8");
  if (!smokeTxt.includes("verify-mac-osr-tab-sync-program-complete.mjs")) {
    errors.push("program-complete-smoke: P17 verify");
  }
  if (!smokeTxt.includes("verify-mac-osr-input-cef-lag.mjs")) {
    errors.push("program-complete-smoke: P16 verify in repo chain");
  }
}

if (errors.length) {
  console.error("verify-mac-osr-tab-sync-program-complete: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`verify-mac-osr-tab-sync-program-complete: ok (${contract})`);