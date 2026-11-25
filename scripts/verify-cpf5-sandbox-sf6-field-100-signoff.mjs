#!/usr/bin/env node
/** CPF-5 SF-6 / R8 — SDL + çapraz platform saha %100 signoff. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf5-sandbox-field-100-signoff-v1";
const errors = [];

for (const rel of [
  "crates/lertiva-shell/src/cpf5_sandbox_sf6_field_100_signoff.rs",
  "testdata/shell/cpf5-sandbox-field-100-signoff-fixture.json",
  "scripts/cpf5-sandbox-field-100-mock-smoke.mjs",
  "scripts/mac-explorer-cpf5-sandbox-field-100-signoff.sh",
  "scripts/mac-explorer-cpf5-sandbox-field-100-terminal.sh",
  "docs/CPF5_SANDBOX_100.md",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const plan = fs.readFileSync(
  path.join(root, "docs/CPF5_SANDBOX_FIELD_100_PLAN.md"),
  "utf8",
);
if (!plan.includes(contract)) {
  errors.push(`plan missing ${contract}`);
}
const sandbox100 = fs.readFileSync(
  path.join(root, "docs/CPF5_SANDBOX_100.md"),
  "utf8",
);
if (!sandbox100.includes("cpf5-sandbox-saha-export-v1")) {
  errors.push("CPF5_SANDBOX_100.md: saha export protocol");
}
const opsPath = path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md");
if (fs.existsSync(opsPath)) {
  const ops = fs.readFileSync(opsPath, "utf8");
  if (!ops.includes("mac-explorer-parity-faz1-faz2-operator.sh")) {
    errors.push("MAC_EXPLORER_OPERATIONS.md: faz1-faz2 operator script");
  }
}
if (!fs.existsSync(path.join(root, "scripts/mac-explorer-parity-faz1-faz2-operator.sh"))) {
  errors.push("missing scripts/mac-explorer-parity-faz1-faz2-operator.sh");
}

const sandboxRs = fs.readFileSync(
  path.join(root, "crates/lertiva-core/src/sandbox.rs"),
  "utf8",
);
for (const needle of [
  "cpf5_field_completeness_ceiling",
  "CPF5_FIELD_MACOS_DAILY_MIN_PERCENT",
  "cpf5_field_100_operator_targets_met",
]) {
  if (!sandboxRs.includes(needle)) {
    errors.push(`sandbox.rs missing ${needle}`);
  }
}

if (errors.length) {
  console.error("verify-cpf5-sandbox-sf6-field-100-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-cpf5r4-sdl-release.mjs", { stdio: "inherit", cwd: root });
execSync("node scripts/cpf5-sandbox-field-100-mock-smoke.mjs", { stdio: "inherit", cwd: root });
execSync("cargo test -p lertiva-shell cpf5_sandbox_sf6_", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf5-sandbox-sf6-field-100-signoff: ok (${contract})`);