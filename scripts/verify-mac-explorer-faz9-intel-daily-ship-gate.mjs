#!/usr/bin/env node
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-explorer-faz9-intel-daily-ship-gate-v1";
const errors = [];

if (!fs.existsSync(path.join(root, "scripts/mac-explorer-faz9-intel-daily-ship-gate-field.sh"))) {
  errors.push("missing faz9 script");
}
if (!fs.existsSync(path.join(root, "scripts/mac-explorer-intel-daily-ship-gate.sh"))) {
  errors.push("missing intel-daily-ship-gate");
}
const fixture = JSON.parse(
  fs.readFileSync(
    path.join(root, "testdata/osr/mac-explorer-faz9-intel-daily-ship-gate-fixture.json"),
    "utf8",
  ),
);
if (fixture.contract !== contract) errors.push("fixture contract");
const opsPath = path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md");
const ops = fs.existsSync(opsPath) ? fs.readFileSync(opsPath, "utf8") : "";
if (!ops.includes("Faz 9 — intel daily ship gate")) {
  if (process.env.CI) {
    errors.push("ops Faz 9");
  } else {
    console.warn(
      "verify-mac-explorer-faz9-intel-daily-ship-gate: WARN ops Faz 9 (main sparse — merge sonrası pull veya docs checkout)",
    );
  }
}

if (errors.length) {
  console.error("verify-mac-explorer-faz9-intel-daily-ship-gate: FAIL");
  errors.forEach((e) => console.error(`  - ${e}`));
  process.exit(1);
}
console.log(`verify-mac-explorer-faz9-intel-daily-ship-gate: ok (${contract})`);