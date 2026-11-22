#!/usr/bin/env node
/** CPF-5 SF-3 — Linux B4.1 seccomp BPF üretim. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf5-sandbox-sf3-linux-seccomp-v1";
const errors = [];

for (const rel of [
  "crates/lertiva-core/src/linux_seccomp.rs",
  "crates/lertiva-shell/src/cpf5_sandbox_sf3_linux_seccomp.rs",
  "testdata/shell/cpf5-sandbox-sf3-linux-seccomp-fixture.json",
  "docs/SANDBOX_SECCOMP_LINUX.md",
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
if (!chrome.includes("linux_seccomp_production")) {
  errors.push("shell-chrome.js: linux_seccomp_production tier missing");
}

if (errors.length) {
  console.error("verify-cpf5-sandbox-sf3-linux-seccomp: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf5_sandbox_sf3_", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-core sf3_ -q", { stdio: "inherit", cwd: root });

console.log(`verify-cpf5-sandbox-sf3-linux-seccomp: ok (${contract})`);