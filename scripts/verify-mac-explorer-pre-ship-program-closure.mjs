#!/usr/bin/env node
/** Mac pre-ship program kapanışı — apply-local-build + repo closure zinciri. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-explorer-pre-ship-program-closure-v1";
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
if (!lib.includes("MAC_EXPLORER_PRE_SHIP_PROGRAM_CLOSURE_CONTRACT") || !lib.includes(contract)) {
  errors.push("lib.rs: MAC_EXPLORER_PRE_SHIP_PROGRAM_CLOSURE_CONTRACT");
}

const preShipSh = path.join(root, "scripts/mac-explorer-pre-ship-program-closure.sh");
if (!fs.existsSync(preShipSh)) {
  errors.push("mac-explorer-pre-ship-program-closure.sh missing");
} else {
  const sh = fs.readFileSync(preShipSh, "utf8");
  for (const needle of [
    contract,
    "mac-explorer-apply-local-build.sh",
    "mac-explorer-osr-repo-program-closure.sh",
    "mac-explorer-intel-daily-ship-gate.sh",
    "cpf0-ship-lock-verify.sh",
    "--skip-build",
    "--mac-field",
  ]) {
    if (!sh.includes(needle)) {
      errors.push(`pre-ship-program-closure.sh: missing ${needle}`);
    }
  }
}

const repoVerify = fs.readFileSync(
  path.join(root, "scripts/verify-mac-osr-repo-program-closure.mjs"),
  "utf8",
);
if (!repoVerify.includes("verify-shell-chrome-program-repo.mjs")) {
  errors.push("verify-mac-osr-repo-program-closure: shell-chrome repo hook");
}

const ops = fs.readFileSync(
  path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md"),
  "utf8",
);
if (!ops.includes("mac-explorer-pre-ship-program-closure.sh")) {
  errors.push("MAC_EXPLORER_OPERATIONS.md: pre-ship program closure");
}

if (errors.length) {
  console.error("verify-mac-explorer-pre-ship-program-closure: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`verify-mac-explorer-pre-ship-program-closure: ok (${contract})`);