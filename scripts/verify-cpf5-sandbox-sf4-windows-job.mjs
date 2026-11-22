#!/usr/bin/env node
/** CPF-5 SF-4 — Windows Job Object üretim. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf5-sandbox-sf4-windows-job-v1";
const errors = [];

for (const rel of [
  "crates/lertiva-core/src/windows_sandbox.rs",
  "crates/lertiva-shell/src/cpf5_sandbox_sf4_windows_job.rs",
  "testdata/shell/cpf5-sandbox-sf4-windows-job-fixture.json",
  "docs/adr/469-cpf5-sf4-windows-renderer-sandbox.md",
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
  errors.push(`CPF5_SANDBOX_FIELD_100_PLAN.md: missing ${contract}`);
}

const chrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
if (!chrome.includes("windows_job_production")) {
  errors.push("shell-chrome.js: windows_job_production tier missing");
}

if (errors.length) {
  console.error("verify-cpf5-sandbox-sf4-windows-job: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf5_sandbox_sf4_", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-core sf4_ -q", { stdio: "inherit", cwd: root });

console.log(`verify-cpf5-sandbox-sf4-windows-job: ok (${contract})`);