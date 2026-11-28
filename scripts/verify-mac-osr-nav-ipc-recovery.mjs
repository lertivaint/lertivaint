#!/usr/bin/env node
/** NoReply / IpcTimedOut — kabuk recover + CEF profil + concurrent smoke kapısı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-osr-nav-ipc-recovery-v1";
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
if (!lib.includes(`MAC_OSR_NAV_IPC_RECOVERY_CONTRACT: &str = "${contract}"`)) {
  errors.push("lib.rs: MAC_OSR_NAV_IPC_RECOVERY_CONTRACT");
}
for (const needle of [
  "BridgeError::IpcTimedOut",
  "prepare_cef_user_data_recover_dir",
  "maybe_recover_cef_profile_after_prior_ipc_failure",
  "explorer_nav_operator_hint",
  "operator_hint",
  "navigate_tab cef-user-data-recover",
]) {
  if (!lib.includes(needle)) {
    errors.push(`lib.rs: missing ${needle}`);
  }
}

const preflight = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-smoke-preflight.sh"),
  "utf8",
);
if (!preflight.includes("LERTIVAINT_ALLOW_CONCURRENT_SMOKE")) {
  errors.push("smoke-preflight: concurrent smoke guard");
}

const readDiag = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-read-osr-nav-diag.sh"),
  "utf8",
);
if (!readDiag.includes("operator_hint")) {
  errors.push("read-osr-nav-diag.sh: operator_hint echo");
}

if (errors.length) {
  console.error("verify-mac-osr-nav-ipc-recovery: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`verify-mac-osr-nav-ipc-recovery: ok (${contract})`);