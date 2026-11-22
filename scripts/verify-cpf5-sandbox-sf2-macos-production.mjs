#!/usr/bin/env node
/** CPF-5 SF-2 — macOS üretim sandbox varsayılan + ayar toggle. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf5-sandbox-sf2-production-v1";
const errors = [];

const required = [
  "testdata/shell/cpf5-sandbox-sf2-production-fixture.json",
  "crates/lertiva-shell/src/cpf5_sandbox_sf2_production.rs",
  "docs/CPF5_SANDBOX_FIELD_100_PLAN.md",
];

for (const rel of required) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const plan = fs.readFileSync(
  path.join(root, "docs/CPF5_SANDBOX_FIELD_100_PLAN.md"),
  "utf8",
);
if (!plan.includes(contract)) {
  errors.push(`CPF5_SANDBOX_FIELD_100_PLAN.md: missing ${contract}`);
}

for (const ftl of ["en.ftl", "tr.ftl"]) {
  const text = fs.readFileSync(
    path.join(root, "apps/explorer-desktop/ui/locales", ftl),
    "utf8",
  );
  if (!text.includes("shell-settings-production-sandbox")) {
    errors.push(`${ftl}: shell-settings-production-sandbox missing`);
  }
}

if (errors.length) {
  console.error("verify-cpf5-sandbox-sf2-macos-production: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf5_sandbox_sf2_", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-core sf2_embedded --quiet", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf5-sandbox-sf2-macos-production: ok (${contract})`);