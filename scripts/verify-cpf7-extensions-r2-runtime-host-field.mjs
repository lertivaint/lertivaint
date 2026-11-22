#!/usr/bin/env node
/** CPF-7 program R2 — runtime host Mac saha smoke sözleşmesi. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];
const contract = "cpf7-extensions-r2-runtime-host-field-v1";

const required = [
  "scripts/mac-explorer-cpf7-runtime-host-field-smoke.sh",
  "scripts/mac-explorer-cpf7-runtime-host-field-probe.mjs",
  "scripts/cpf7-extensions-r2-runtime-host-field-mock-smoke.mjs",
  "crates/lertiva-shell/src/cpf7_extensions_r2_runtime_host_field.rs",
  "testdata/shell/cpf7-extensions-r2-runtime-host-field-fixture.json",
  "docs/CPF7_EXTENSIONS_100.md",
  "scripts/run-extensions-product-smoke.sh",
];

for (const rel of required) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const smoke = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-cpf7-runtime-host-field-smoke.sh"),
  "utf8",
);
if (!smoke.includes(contract) || !smoke.includes("cpf7-runtime-host-field-last.json")) {
  errors.push("runtime-host-field-smoke.sh: contract or operator record missing");
}

const shellChrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
if (!shellChrome.includes("cpf7ExtensionsRuntimeHostFieldLine")) {
  errors.push("shell-chrome.js: cpf7ExtensionsRuntimeHostFieldLine missing");
}
if (!shellChrome.includes("dataset.cpf7RuntimeHostFieldR2")) {
  errors.push("shell-chrome.js: cpf7RuntimeHostFieldR2 dataset missing");
}

const doc = fs.readFileSync(path.join(root, "docs/CPF7_EXTENSIONS_100.md"), "utf8");
if (!doc.includes("verify-cpf7-extensions-r2-runtime-host-field.mjs")) {
  errors.push("CPF7_EXTENSIONS_100.md: R2 verify missing");
}

if (errors.length) {
  console.error("verify-cpf7-extensions-r2-runtime-host-field: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/cpf7-extensions-r2-runtime-host-field-mock-smoke.mjs", {
  stdio: "inherit",
  cwd: root,
});

console.log("verify-cpf7-extensions-r2-runtime-host-field: ok");