#!/usr/bin/env node
/** Faz 5 — parity dual view field protocol. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-explorer-faz5-parity-dual-v1";
const errors = [];

if (!fs.existsSync(path.join(root, "scripts/mac-explorer-faz5-parity-dual-field.sh"))) {
  errors.push("missing faz5 script");
}
const fixture = JSON.parse(
  fs.readFileSync(path.join(root, "testdata/osr/mac-explorer-faz5-parity-dual-fixture.json"), "utf8"),
);
if (fixture.contract !== contract) errors.push("fixture contract");
const ops = fs.readFileSync(path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md"), "utf8");
if (!ops.includes("Faz 5 — parity dual")) errors.push("ops Faz 5");
if (!fs.existsSync(path.join(root, "scripts/mac-explorer-cpf5-sandbox-field-100-terminal.sh"))) {
  errors.push("cpf5 terminal script");
}

if (errors.length) {
  console.error("verify-mac-explorer-faz5-parity-dual: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`verify-mac-explorer-faz5-parity-dual: ok (${contract})`);