#!/usr/bin/env node
/** P23 — #1393–#1395 günlük sürücü holistik dalga ship-lock zinciri. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-osr-daily-driver-holistic-wave-p23-v1";
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const hasWaveContract =
  lib.includes(`MAC_OSR_DAILY_DRIVER_HOLISTIC_WAVE_CONTRACT: &str = "${contract}"`) ||
  lib.includes(
    `MAC_OSR_DAILY_DRIVER_HOLISTIC_WAVE_CONTRACT: &str =\n    "${contract}"`,
  );
if (!hasWaveContract || !lib.includes(contract)) {
  errors.push("lib.rs: MAC_OSR_DAILY_DRIVER_HOLISTIC_WAVE_CONTRACT");
}

const waveVerifies = [
  "verify-mac-osr-deferred-plan-queue.mjs",
  "verify-mac-osr-renderer-mutex-scope.mjs",
  "verify-mac-explorer-gui-osr-e2e-ci.mjs",
  "verify-mac-osr-nav-ipc-recovery.mjs",
];
for (const name of waveVerifies) {
  if (!fs.existsSync(path.join(root, "scripts", name))) {
    errors.push(`missing ${name}`);
  }
}

const shipLockHolistic = [
  ...waveVerifies,
  "verify-mac-osr-strict-three-layer-gate.mjs",
];
for (const file of [
  "scripts/cpf0-ship-lock-verify.sh",
  "scripts/mac-explorer-intel-daily-ship-gate.sh",
  "scripts/mac-explorer-osr-program-complete-smoke.sh",
]) {
  const body = fs.readFileSync(path.join(root, file), "utf8");
  const hooks = file.endsWith("cpf0-ship-lock-verify.sh") ? shipLockHolistic : waveVerifies;
  for (const name of hooks) {
    if (!body.includes(name)) {
      errors.push(`${file}: missing ${name}`);
    }
  }
}

const intelGate = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-intel-daily-ship-gate.sh"),
  "utf8",
);
if (!intelGate.includes("mac-explorer-osr-strict-three-layer-gate.sh")) {
  errors.push("intel-daily-ship-gate: strict three-layer gate script");
}

const test = fs.readFileSync(path.join(root, "scripts/test.mjs"), "utf8");
for (const name of [...waveVerifies, "verify-mac-osr-daily-driver-holistic-wave.mjs"]) {
  if (!test.includes(name)) {
    errors.push(`test.mjs: missing ${name}`);
  }
}

if (errors.length) {
  console.error("verify-mac-osr-daily-driver-holistic-wave: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`verify-mac-osr-daily-driver-holistic-wave: ok (${contract})`);