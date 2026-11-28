#!/usr/bin/env node
/** Faz 4 — CPF-3 fluidity field protocol. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-explorer-faz4-cpf3-fluidity-v1";
const errors = [];

const script = path.join(root, "scripts/mac-explorer-faz4-cpf3-fluidity-field.sh");
if (!fs.existsSync(script)) errors.push("missing faz4 script");
const fixture = JSON.parse(
  fs.readFileSync(
    path.join(root, "testdata/osr/mac-explorer-faz4-cpf3-fluidity-fixture.json"),
    "utf8",
  ),
);
if (fixture.contract !== contract) errors.push("fixture contract");
if (!fs.readFileSync(path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md"), "utf8").includes("Faz 4")) {
  errors.push("ops Faz 4");
}
if (!fs.existsSync(path.join(root, "scripts/mac-explorer-cpf3-field-100-signoff.sh"))) {
  errors.push("cpf3 signoff script");
}

if (errors.length) {
  console.error("verify-mac-explorer-faz4-cpf3-fluidity: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`verify-mac-explorer-faz4-cpf3-fluidity: ok (${contract})`);