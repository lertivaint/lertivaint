#!/usr/bin/env node
/** CPF-5 program R3 — site isolation saha (multi-tab + active_site_slots). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];
const contract = "cpf5-sandbox-r3-site-field-v1";

const required = [
  "scripts/mac-explorer-cpf5-site-isolation-smoke.sh",
  "scripts/cpf5-sandbox-r3-site-isolation-mock-smoke.mjs",
  "scripts/cpf5-sandbox-r3-multi-tab-assert.mjs",
  "crates/lertiva-shell/src/cpf5_sandbox_r3_site_isolation.rs",
  "testdata/shell/cpf5-sandbox-r3-site-isolation-fixture.json",
  "docs/CPF5_SANDBOX_100.md",
];

for (const rel of required) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const smoke = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-cpf5-site-isolation-smoke.sh"),
  "utf8",
);
if (!smoke.includes(contract) || !smoke.includes("cpf5-site-isolation-smoke-last.json")) {
  errors.push("site isolation smoke: contract or record path missing");
}

const shellChrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
if (!shellChrome.includes("cpf5SandboxSiteIsolationLine")) {
  errors.push("shell-chrome.js: cpf5SandboxSiteIsolationLine missing");
}

for (const ftl of ["en.ftl", "tr.ftl"]) {
  const text = fs.readFileSync(
    path.join(root, "apps/explorer-desktop/ui/locales", ftl),
    "utf8",
  );
  if (!text.includes("shell-settings-sandbox-sites-isolated")) {
    errors.push(`${ftl}: shell-settings-sandbox-sites-isolated missing`);
  }
}

if (errors.length) {
  console.error("verify-cpf5-sandbox-r3-site-isolation-field: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/cpf5-sandbox-r3-site-isolation-mock-smoke.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpf5_sandbox_r3_", {
  stdio: "inherit",
  cwd: root,
});

console.log("verify-cpf5-sandbox-r3-site-isolation-field: ok");