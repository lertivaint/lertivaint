#!/usr/bin/env node
/** parity-faz-operator-sequence-v1 — prepare / holistic / close scriptleri + doküman. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "parity-faz-operator-sequence-v1";
const errors = [];

for (const rel of [
  "docs/PARITY_FAZ_OPERATOR_SEQUENCE.md",
  "scripts/mac-explorer-parity-faz-operator.sh",
  "scripts/mac-explorer-parity-holistic-test.sh",
  "scripts/mac-explorer-parity-program-close.sh",
  "scripts/mac-explorer-parity-faz1-faz2-operator.sh",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const doc = fs.readFileSync(
  path.join(root, "docs/PARITY_FAZ_OPERATOR_SEQUENCE.md"),
  "utf8",
);
for (const needle of [
  contract,
  "mac-explorer-parity-holistic-test.sh",
  "mac-explorer-parity-program-close.sh",
  "cpf3-fluidity-saha-measure-v1",
  "cpf5-sandbox-saha-export-v1",
]) {
  if (!doc.includes(needle)) {
    errors.push(`PARITY_FAZ_OPERATOR_SEQUENCE.md missing ${needle}`);
  }
}

const holistic = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-parity-holistic-test.sh"),
  "utf8",
);
if (!holistic.includes("parity-faz-holistic-test-v1")) {
  errors.push("holistic script contract");
}
if (!holistic.includes("verify-cpf-consumer-surface-program.mjs")) {
  errors.push("holistic: consumer surface verify");
}

const closeSh = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-parity-program-close.sh"),
  "utf8",
);
if (!closeSh.includes("parity-faz-program-close-v1")) {
  errors.push("program-close contract");
}
if (!closeSh.includes("mac-explorer-intel-field-saha-suite.sh")) {
  errors.push("program-close: intel saha suite");
}

const ops = fs.readFileSync(
  path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md"),
  "utf8",
);
if (!ops.includes("mac-explorer-parity-faz-operator.sh")) {
  errors.push("MAC_EXPLORER_OPERATIONS.md: parity faz operator");
}

if (errors.length) {
  console.error("verify-parity-faz-operator-sequence: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log(`verify-parity-faz-operator-sequence: ok (${contract})`);