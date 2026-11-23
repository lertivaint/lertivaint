#!/usr/bin/env node
/** Shell Intel saha program kapanışı — CPF Intel + kabuk program stack (C2→B2). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "shell-intel-field-program-signoff-v1";
const errors = [];

for (const rel of [
  "testdata/shell/shell-intel-field-program-signoff-fixture.json",
  "scripts/mac-explorer-shell-intel-field-program-signoff-smoke.sh",
  "scripts/verify-cpf-intel-field-program-signoff.mjs",
  "scripts/verify-cpfshellb2programkapanis-program-signoff.mjs",
  "docs/SHELL_COMPETITOR_PARITY.md",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const fixture = JSON.parse(
  fs.readFileSync(
    path.join(root, "testdata/shell/shell-intel-field-program-signoff-fixture.json"),
    "utf8",
  ),
);
if (fixture.contract !== contract) {
  errors.push(`fixture contract expected ${contract}`);
}
if (fixture.depends_on !== "cpf-intel-field-program-signoff-v1") {
  errors.push("fixture depends_on cpf intel field program");
}

const smoke = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-shell-intel-field-program-signoff-smoke.sh"),
  "utf8",
);
if (!smoke.includes("verify-shell-intel-field-program-signoff.mjs")) {
  errors.push("shell intel program smoke: missing verify-shell-intel-field-program-signoff.mjs");
}

const ops = fs.readFileSync(path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md"), "utf8");
if (!ops.includes("verify-shell-intel-field-program-signoff.mjs")) {
  errors.push("MAC_EXPLORER_OPERATIONS.md: shell intel field program verify");
}

if (errors.length) {
  console.error("verify-shell-intel-field-program-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-cpf-intel-field-program-signoff.mjs", {
  cwd: root,
  stdio: "inherit",
});

const shellStack = [
  "verify-cpfc2program-program-signoff.mjs",
  "verify-cpfshellchromeprogram-program-signoff.mjs",
  "verify-cpfshellprogramkapanis-program-signoff.mjs",
  "verify-cpfshellchromeprogramcomplete-program-signoff.mjs",
  "verify-cpfshellrealcompetitorprogram-program-signoff.mjs",
  "verify-real-competitor-ux.mjs",
  "verify-c2-shell-competitor.mjs",
  "verify-cpfshellc2programkapanis-program-signoff.mjs",
  "verify-b2-shell-e2e.mjs",
  "verify-cpfshellb2programkapanis-program-signoff.mjs",
];

for (const script of shellStack) {
  execSync(`node scripts/${script}`, { cwd: root, stdio: "inherit" });
}

console.log(`verify-shell-intel-field-program-signoff: ok (${contract})`);