#!/usr/bin/env node
/** P9 — Mac OSR contract markers in runtime-probe binary check. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-osr-runtime-probe-p9-v1";
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
if (!lib.includes(`MAC_OSR_RUNTIME_PROBE_CONTRACT: &str = "${contract}"`)) {
  errors.push("lib.rs: MAC_OSR_RUNTIME_PROBE_CONTRACT");
}

const probe = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-runtime-probe.sh"),
  "utf8",
);
for (const needle of [
  "mac-osr-tab-sync-signoff-v1",
  "mac-osr-ship-lock-p7-v1",
  "mac-osr-intel-field-bridge-p8-v1",
  contract,
  "mac-osr-same-site-tab-p11-v1",
  "mac-osr-ui-paint-guard-p13-v1",
  "mac-osr-committed-tab-p14-v1",
  "mac-osr-multi-window-p15-v1",
  "mac-osr-input-cef-lag-p16-v1",
  "mac-osr-tab-sync-program-complete-p17-v1",
  "mac-osr-three-layer-program-signoff-p18-v1",
  "mac-osr-field-program-record-p19-v1",
  "mac-osr-intel-paste-program-bridge-p20-v1",
  "mac-osr-program-signoff-chain-p21-v1",
  "mac-osr-holistic-program-complete-p22-v1",
  "mac-osr-strict-three-layer-gate-p22-v1",
  "cpf2-osr-multi-tab-lvos-v1",
  "cpf3-fluidity-tab-sync-v1",
]) {
  if (!probe.includes(needle)) {
    errors.push(`runtime-probe.sh: missing marker ${needle}`);
  }
}

const inputDiag = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-osr-input-diagnose.sh"),
  "utf8",
);
if (!inputDiag.includes("verify-mac-osr-runtime-probe.mjs")) {
  errors.push("osr-input-diagnose: should reference verify-mac-osr-runtime-probe for operators");
}

const quick = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-quick-strings.sh"),
  "utf8",
);
for (const needle of [
  "mac-osr-holistic-program-complete-p22-v1",
  "mac-osr-strict-three-layer-gate-p22-v1",
]) {
  if (!quick.includes(needle)) {
    errors.push(`quick-strings.sh: missing ${needle}`);
  }
}

if (errors.length) {
  console.error("verify-mac-osr-runtime-probe: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`verify-mac-osr-runtime-probe: ok (${contract})`);