#!/usr/bin/env node
/** Linux CI: P100 wave10 sign-off — doc + disk-LVOS smoke helpers kilitli. */
import { readFileSync, existsSync } from "node:fs";

const errors = [];

function mustInclude(path, needle, label) {
  const text = readFileSync(path, "utf8");
  if (!text.includes(needle)) {
    errors.push(`${path}: missing ${label}`);
  }
}

const requiredScripts = [
  "scripts/bundled-lvos-chain-assert.mjs",
  "scripts/bundled-dpr-viewport-assert.mjs",
  "scripts/bundled-osr-blank-frame-assert.mjs",
  "scripts/test-bundled-smoke-chain-nav.mjs",
];

for (const p of requiredScripts) {
  if (!existsSync(p)) {
    errors.push(`${p}: missing sign-off smoke helper`);
  }
}

mustInclude(
  "docs/EXPLORER_OSR_COMPETITOR_PARITY.md",
  "wave10-signoff",
  "wave10 sign-off anchor",
);
mustInclude(
  "docs/EXPLORER_OSR_COMPETITOR_PARITY.md",
  "0.0.63-osr-parity-p100-wave10",
  "wave10 product stripe",
);
mustInclude(
  "docs/EXPLORER_OSR_COMPETITOR_PARITY.md",
  "bundled-lvos-chain-assert.mjs",
  "LVOS disk assert doc",
);
mustInclude(
  "scripts/run-explorer-osr-parity-contract.sh",
  "verify-osr-p100-parity-signoff.mjs",
  "parity contract runs signoff verify",
);

const doc = readFileSync("docs/EXPLORER_OSR_COMPETITOR_PARITY.md", "utf8");
const locked = (doc.match(/\|\s\*\*100%\*\*\s\|/g) || []).length;
if (locked < 4) {
  errors.push(
    "docs/EXPLORER_OSR_COMPETITOR_PARITY.md: four parity rows must show | **100%** |",
  );
}

if (errors.length) {
  console.error("verify-osr-p100-parity-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log("verify-osr-p100-parity-signoff: ok");