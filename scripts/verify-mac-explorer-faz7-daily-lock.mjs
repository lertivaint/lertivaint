#!/usr/bin/env node
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-explorer-faz7-daily-lock-v1";
const errors = [];

if (!fs.existsSync(path.join(root, "scripts/mac-explorer-faz7-daily-lock-field.sh"))) {
  errors.push("missing faz7 script");
}
const fixture = JSON.parse(
  fs.readFileSync(path.join(root, "testdata/osr/mac-explorer-faz7-daily-lock-fixture.json"), "utf8"),
);
if (fixture.contract !== contract) errors.push("fixture contract");
const ops = fs.readFileSync(path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md"), "utf8");
if (!ops.includes("Faz 7 — daily lock")) errors.push("ops Faz 7");

if (errors.length) {
  console.error("verify-mac-explorer-faz7-daily-lock: FAIL");
  errors.forEach((e) => console.error(`  - ${e}`));
  process.exit(1);
}
console.log(`verify-mac-explorer-faz7-daily-lock: ok (${contract})`);