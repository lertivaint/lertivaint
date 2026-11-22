#!/usr/bin/env node
/** CPF-6 program R2 — golden URL Mac saha smoke sözleşmesi. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];
const contract = "cpf6-web-compat-r2-golden-field-v1";

const required = [
  "scripts/mac-explorer-cpf6-golden-field-smoke.sh",
  "scripts/mac-explorer-cpf6-golden-field-probe.mjs",
  "scripts/cpf6-web-compat-r2-golden-field-mock-smoke.mjs",
  "crates/lertiva-shell/src/cpf6_web_compat_r2_golden_field.rs",
  "testdata/shell/cpf6-web-compat-r2-golden-field-fixture.json",
  "docs/CPF6_WEB_COMPAT_100.md",
  "scripts/mac-explorer-golden-url-smoke.sh",
];

for (const rel of required) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const smoke = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-cpf6-golden-field-smoke.sh"),
  "utf8",
);
if (!smoke.includes(contract) || !smoke.includes("cpf6-golden-smoke-last.json")) {
  errors.push("golden-field-smoke.sh: contract or operator record missing");
}

const shellChrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
if (!shellChrome.includes("cpf6WebCompatGoldenSmokeFieldLine")) {
  errors.push("shell-chrome.js: cpf6WebCompatGoldenSmokeFieldLine missing");
}
if (!shellChrome.includes("dataset.cpf6GoldenSmokeFieldR2")) {
  errors.push("shell-chrome.js: cpf6GoldenSmokeFieldR2 dataset missing");
}

const doc = fs.readFileSync(path.join(root, "docs/CPF6_WEB_COMPAT_100.md"), "utf8");
if (!doc.includes("verify-cpf6-web-compat-r2-golden-field.mjs")) {
  errors.push("CPF6_WEB_COMPAT_100.md: R2 verify missing");
}

if (errors.length) {
  console.error("verify-cpf6-web-compat-r2-golden-field: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/cpf6-web-compat-r2-golden-field-mock-smoke.mjs", {
  stdio: "inherit",
  cwd: root,
});

console.log("verify-cpf6-web-compat-r2-golden-field: ok");