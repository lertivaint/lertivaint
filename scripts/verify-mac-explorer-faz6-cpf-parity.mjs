#!/usr/bin/env node
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-explorer-faz6-cpf-parity-v1";
const errors = [];

if (!fs.existsSync(path.join(root, "scripts/mac-explorer-faz6-cpf-parity-field.sh"))) {
  errors.push("missing faz6 script");
}
const fixture = JSON.parse(
  fs.readFileSync(path.join(root, "testdata/osr/mac-explorer-faz6-cpf-parity-fixture.json"), "utf8"),
);
if (fixture.contract !== contract) errors.push("fixture");
if (!fs.readFileSync(path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md"), "utf8").includes("Faz 6")) {
  errors.push("ops Faz 6");
}

if (errors.length) {
  console.error("verify-mac-explorer-faz6-cpf-parity: FAIL");
  errors.forEach((e) => console.error(`  - ${e}`));
  process.exit(1);
}
console.log(`verify-mac-explorer-faz6-cpf-parity: ok (${contract})`);