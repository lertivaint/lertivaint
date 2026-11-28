#!/usr/bin/env node
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-explorer-faz8-intel-autopilot-v1";
const errors = [];

if (!fs.existsSync(path.join(root, "scripts/mac-explorer-faz8-intel-autopilot-field.sh"))) {
  errors.push("missing faz8 script");
}
const fixture = JSON.parse(
  fs.readFileSync(path.join(root, "testdata/osr/mac-explorer-faz8-intel-autopilot-fixture.json"), "utf8"),
);
if (fixture.contract !== contract) errors.push("fixture");
const ops = fs.readFileSync(path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md"), "utf8");
if (!ops.includes("Faz 8 — intel operator autopilot")) errors.push("ops Faz 8");

if (errors.length) {
  console.error("verify-mac-explorer-faz8-intel-autopilot: FAIL");
  errors.forEach((e) => console.error(`  - ${e}`));
  process.exit(1);
}
console.log(`verify-mac-explorer-faz8-intel-autopilot: ok (${contract})`);