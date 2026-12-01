#!/usr/bin/env node
/** Mac OSR repo program kapanışı — cpf0-ship-lock öncesi operatör zinciri. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-osr-repo-program-closure-v1";
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
if (!lib.includes("MAC_OSR_REPO_PROGRAM_CLOSURE_CONTRACT") || !lib.includes(contract)) {
  errors.push("lib.rs: MAC_OSR_REPO_PROGRAM_CLOSURE_CONTRACT");
}

const closureSh = path.join(root, "scripts/mac-explorer-osr-repo-program-closure.sh");
if (!fs.existsSync(closureSh)) {
  errors.push("mac-explorer-osr-repo-program-closure.sh missing");
} else {
  const sh = fs.readFileSync(closureSh, "utf8");
  for (const needle of [
    contract,
    "verify-mac-osr-tab-sync-program-complete.mjs",
    "verify-mac-osr-three-layer-program-signoff.mjs",
    "verify-mac-osr-holistic-program-complete.mjs",
    "verify-mac-osr-strict-three-layer-gate.mjs",
    "verify-cpf2-cpf3-tab-sync-bridge.mjs",
    "verify-shell-chrome-program-repo.mjs",
    "mac-explorer-runtime-probe.sh",
    "mac-explorer-quick-strings.sh",
    "cpf0-ship-lock-verify.sh",
  ]) {
    if (!sh.includes(needle)) {
      errors.push(`repo-program-closure.sh: missing ${needle}`);
    }
  }
}

const ops = fs.readFileSync(
  path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md"),
  "utf8",
);
if (!ops.includes("mac-explorer-osr-repo-program-closure.sh")) {
  errors.push("MAC_EXPLORER_OPERATIONS.md: repo program closure script");
}

const doc = fs.readFileSync(
  path.join(root, "docs/osr-three-layer-tab-sync.md"),
  "utf8",
);
if (!doc.includes("mac-explorer-osr-repo-program-closure.sh")) {
  errors.push("osr-three-layer-tab-sync.md: repo program closure");
}

const quick = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-quick-strings.sh"),
  "utf8",
);
const probe = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-runtime-probe.sh"),
  "utf8",
);
for (const [file, body] of [
  ["quick-strings.sh", quick],
  ["runtime-probe.sh", probe],
]) {
  for (const needle of [
    "mac-osr-holistic-program-complete-p22-v1",
    "mac-osr-strict-three-layer-gate-p22-v1",
    "cpf2-osr-multi-tab-lvos-v1",
    "cpf3-fluidity-tab-sync-v1",
  ]) {
    if (!body.includes(needle)) {
      errors.push(`${file}: missing ${needle}`);
    }
  }
}

if (errors.length) {
  console.error("verify-mac-osr-repo-program-closure: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`verify-mac-osr-repo-program-closure: ok (${contract})`);