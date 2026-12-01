#!/usr/bin/env node
/** P7 — Mac OSR tab-sync program CPF-0 ship-lock entegrasyonu. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const contract = "mac-osr-ship-lock-p7-v1";
const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
if (!lib.includes(`MAC_OSR_SHIP_LOCK_INTEGRATION_CONTRACT: &str = "${contract}"`)) {
  errors.push("lib.rs: MAC_OSR_SHIP_LOCK_INTEGRATION_CONTRACT");
}

const shipLock = fs.readFileSync(
  path.join(root, "scripts/cpf0-ship-lock-verify.sh"),
  "utf8",
);
for (const needle of [
  "verify-mac-osr-tab-sync-signoff.mjs",
  "verify-mac-osr-daily-driver-signoff-chain.mjs",
  "verify-mac-osr-program-signoff.mjs",
  "verify-mac-osr-ship-lock-integration.mjs",
  "verify-mac-osr-program-signoff-chain.mjs",
  "verify-mac-osr-intel-paste-program-bridge.mjs",
  "verify-mac-osr-holistic-program-complete.mjs",
  "verify-mac-osr-strict-three-layer-gate.mjs",
  "verify-mac-osr-deferred-plan-queue.mjs",
  "verify-mac-osr-renderer-mutex-scope.mjs",
  "verify-mac-explorer-gui-osr-e2e-ci.mjs",
  "verify-mac-osr-nav-ipc-recovery.mjs",
  "verify-mac-osr-daily-driver-holistic-wave.mjs",
  "verify-cpf2-cpf3-tab-sync-bridge.mjs",
]) {
  if (!shipLock.includes(needle)) {
    errors.push(`cpf0-ship-lock-verify.sh: missing ${needle}`);
  }
}

const complete = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-osr-program-complete-smoke.sh"),
  "utf8",
);
if (!complete.includes("verify-mac-osr-program-signoff.mjs")) {
  errors.push("osr-program-complete-smoke: mac osr program signoff verify");
}

if (errors.length) {
  console.error("verify-mac-osr-ship-lock-integration: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log("verify-mac-osr-ship-lock-integration: ok");