#!/usr/bin/env node
/** P10 — Mac OSR günlük sürücü program kapanış rubriği (P0–P9 + P17 P11–P16 kapısı). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-osr-daily-driver-program-complete-v1";
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
if (
  !lib.includes("MAC_OSR_DAILY_DRIVER_PROGRAM_COMPLETE_CONTRACT") ||
  !lib.includes(contract)
) {
  errors.push("lib.rs: MAC_OSR_DAILY_DRIVER_PROGRAM_COMPLETE_CONTRACT");
}
if (
  !lib.includes("MAC_OSR_TAB_SYNC_PROGRAM_COMPLETE_CONTRACT") ||
  !lib.includes("mac-osr-tab-sync-program-complete-p17-v1")
) {
  errors.push("lib.rs: MAC_OSR_TAB_SYNC_PROGRAM_COMPLETE_CONTRACT");
}
if (
  !lib.includes("MAC_OSR_THREE_LAYER_PROGRAM_SIGNOFF_CONTRACT") ||
  !lib.includes("mac-osr-three-layer-program-signoff-p18-v1")
) {
  errors.push("lib.rs: MAC_OSR_THREE_LAYER_PROGRAM_SIGNOFF_CONTRACT");
}
if (
  !lib.includes("MAC_OSR_FIELD_PROGRAM_RECORD_CONTRACT") ||
  !lib.includes("mac-osr-field-program-record-p19-v1")
) {
  errors.push("lib.rs: MAC_OSR_FIELD_PROGRAM_RECORD_CONTRACT");
}
if (
  !lib.includes("MAC_OSR_INTEL_PASTE_PROGRAM_BRIDGE_CONTRACT") ||
  !lib.includes("mac-osr-intel-paste-program-bridge-p20-v1")
) {
  errors.push("lib.rs: MAC_OSR_INTEL_PASTE_PROGRAM_BRIDGE_CONTRACT");
}
if (
  !lib.includes("MAC_OSR_PROGRAM_SIGNOFF_CHAIN_CONTRACT") ||
  !lib.includes("mac-osr-program-signoff-chain-p21-v1")
) {
  errors.push("lib.rs: MAC_OSR_PROGRAM_SIGNOFF_CHAIN_CONTRACT");
}
if (
  !lib.includes("MAC_OSR_HOLISTIC_PROGRAM_COMPLETE_CONTRACT") ||
  !lib.includes("mac-osr-holistic-program-complete-p22-v1")
) {
  errors.push("lib.rs: MAC_OSR_HOLISTIC_PROGRAM_COMPLETE_CONTRACT");
}
if (
  !lib.includes("MAC_OSR_DAILY_DRIVER_HOLISTIC_WAVE_CONTRACT") ||
  !lib.includes("mac-osr-daily-driver-holistic-wave-p23-v1")
) {
  errors.push("lib.rs: MAC_OSR_DAILY_DRIVER_HOLISTIC_WAVE_CONTRACT");
}

const completeSh = path.join(
  root,
  "scripts/mac-explorer-osr-daily-driver-program-complete.sh",
);
if (!fs.existsSync(completeSh)) {
  errors.push("mac-explorer-osr-daily-driver-program-complete.sh missing");
} else {
  const sh = fs.readFileSync(completeSh, "utf8");
  for (const needle of [
    "verify-mac-osr-daily-driver-program-complete.mjs",
    "verify-mac-osr-tab-sync-program-complete.mjs",
    "verify-mac-osr-three-layer-program-signoff.mjs",
    "mac-explorer-osr-program-complete-smoke.sh",
    "verify-cpf2-cpf3-tab-sync-bridge.mjs",
    "mac-explorer-osr-daily-driver-signoff-chain.sh",
    "--mac-field",
  ]) {
    if (!sh.includes(needle)) {
      errors.push(`program-complete.sh: missing ${needle}`);
    }
  }
}

const doc = fs.readFileSync(
  path.join(root, "docs/osr-three-layer-tab-sync.md"),
  "utf8",
);
if (!doc.includes("P10")) {
  errors.push("osr-three-layer-tab-sync.md: P10 section");
}

for (const script of [
  "verify-mac-osr-tab-sync-signoff.mjs",
  "verify-mac-osr-daily-driver-signoff-chain.mjs",
  "verify-mac-osr-program-signoff.mjs",
  "verify-mac-osr-ship-lock-integration.mjs",
  "verify-mac-osr-intel-field-bridge.mjs",
  "verify-mac-osr-runtime-probe.mjs",
  "verify-mac-osr-ui-paint-guard.mjs",
  "verify-mac-osr-committed-tab-telemetry.mjs",
  "verify-mac-osr-multi-window-routing.mjs",
  "verify-mac-osr-input-cef-lag.mjs",
  "verify-mac-osr-tab-sync-program-complete.mjs",
  "verify-mac-osr-three-layer-program-signoff.mjs",
  "mac-explorer-osr-three-layer-program-signoff.sh",
  "verify-mac-osr-field-program-record.mjs",
  "mac-explorer-osr-field-program-record.sh",
  "verify-mac-osr-intel-paste-program-bridge.mjs",
  "verify-mac-osr-program-signoff-chain.mjs",
  "mac-explorer-osr-program-signoff-chain.sh",
  "verify-mac-osr-holistic-program-complete.mjs",
  "mac-explorer-osr-holistic-program-complete.sh",
  "mac-explorer-osr-strict-three-layer-gate.sh",
  "verify-mac-osr-deferred-plan-queue.mjs",
  "verify-mac-osr-renderer-mutex-scope.mjs",
  "verify-mac-explorer-gui-osr-e2e-ci.mjs",
  "verify-mac-osr-nav-ipc-recovery.mjs",
  "verify-mac-osr-daily-driver-holistic-wave.mjs",
]) {
  if (!fs.existsSync(path.join(root, "scripts", script))) {
    errors.push(`missing ${script}`);
  }
}

const test = fs.readFileSync(path.join(root, "scripts/test.mjs"), "utf8");
if (!test.includes("verify-mac-osr-daily-driver-program-complete.mjs")) {
  errors.push("test.mjs: verify-mac-osr-daily-driver-program-complete");
}

if (errors.length) {
  console.error("verify-mac-osr-daily-driver-program-complete: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`verify-mac-osr-daily-driver-program-complete: ok (${contract})`);