#!/usr/bin/env node
/** CPF-5 SF-5 — CEF helper release matrix + B3 blocker. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf5-sandbox-sf5-cef-release-v1";
const errors = [];

for (const rel of [
  "scripts/mac-explorer-cpf5-cef-helper-release-gate.sh",
  "crates/lertiva-shell/src/cpf5_sandbox_sf5_cef_helper_release.rs",
  "testdata/shell/cpf5-sandbox-sf5-cef-release-fixture.json",
  "testdata/shell/cpf5-sandbox-r2-cef-helper-fixture.json",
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

const r2 = JSON.parse(
  fs.readFileSync(
    path.join(root, "testdata/shell/cpf5-sandbox-r2-cef-helper-fixture.json"),
    "utf8",
  ),
);
if (!Array.isArray(r2.release_matrix_arch_tags) || r2.release_matrix_arch_tags.length < 2) {
  errors.push("r2 fixture: release_matrix_arch_tags (aarch64 + x86_64)");
}

const matrix = fs.readFileSync(
  path.join(root, ".github/workflows/rust-matrix.yml"),
  "utf8",
);
if (!matrix.includes("mac-explorer-cpf5-cef-helper-release-gate.sh")) {
  errors.push("rust-matrix.yml: SF-5 release gate step missing");
}

if (errors.length) {
  console.error("verify-cpf5-sandbox-sf5-cef-helper-release: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf5_sandbox_sf5_", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf5-sandbox-r2-cef-helper-field.mjs", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf5-sandbox-sf5-cef-helper-release: ok (${contract})`);