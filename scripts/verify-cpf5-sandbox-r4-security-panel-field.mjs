#!/usr/bin/env node
/** CPF-5 program R4 — güvenlik paneli saha (mixed content + izinler). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const required = [
  "scripts/mac-explorer-cpf5-security-panel-field-smoke.sh",
  "scripts/cpf5-sandbox-r4-security-panel-mock-smoke.mjs",
  "crates/lertiva-shell/src/cpf5_sandbox_r4_security_panel.rs",
  "testdata/shell/cpf5-sandbox-r4-security-panel-fixture.json",
  "docs/CPF5_SANDBOX_100.md",
  "scripts/verify-cpf5r3-security-panel.mjs",
];

for (const rel of required) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const shellChrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
for (const fn of ["cpf5SandboxPermissionsLine", "cpf5SandboxMixedContentLine"]) {
  if (!shellChrome.includes(fn)) {
    errors.push(`shell-chrome.js: ${fn} missing`);
  }
}

for (const ftl of ["en.ftl", "tr.ftl"]) {
  const text = fs.readFileSync(
    path.join(root, "apps/explorer-desktop/ui/locales", ftl),
    "utf8",
  );
  for (const key of [
    "shell-settings-sandbox-mixed-content-policy",
    "shell-settings-sandbox-perms-ready",
  ]) {
    if (!text.includes(`${key} =`)) {
      errors.push(`${ftl}: ${key} missing`);
    }
  }
}

if (errors.length) {
  console.error("verify-cpf5-sandbox-r4-security-panel-field: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/cpf5-sandbox-r4-security-panel-mock-smoke.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpf5_sandbox_r4_", {
  stdio: "inherit",
  cwd: root,
});

console.log("verify-cpf5-sandbox-r4-security-panel-field: ok");