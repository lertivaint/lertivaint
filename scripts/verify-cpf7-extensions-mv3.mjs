#!/usr/bin/env node
/** CPF-7 — MV3 uzantılar + C10/B10 zinciri. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const mainJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/main.js"),
  "utf8",
);
const extLib = fs.readFileSync(
  path.join(root, "crates/lertiva-extensions/src/lib.rs"),
  "utf8",
);

if (!lib.includes('EXPLORER_SHELL_FIX_WAVE: &str = "0.0.74-cpf7-extensions-mv3"')) {
  errors.push("lib.rs: EXPLORER_SHELL_FIX_WAVE must be 0.0.74-cpf7-extensions-mv3");
}
if (!lib.includes('SHELL_EXTENSIONS_CPF7_CONTRACT: &str = "cpf7-extensions-v1"')) {
  errors.push("lib.rs: SHELL_EXTENSIONS_CPF7_CONTRACT missing");
}
if (!lib.includes("shell_extensions_parity_status")) {
  errors.push("lib.rs: shell_extensions_parity_status command missing");
}

if (!mainJs.includes('CPF7_EXTENSIONS_CONTRACT = "cpf7-extensions-v1"')) {
  errors.push("main.js: CPF7_EXTENSIONS_CONTRACT missing");
}
if (!mainJs.includes("shell_extensions_parity_status")) {
  errors.push("main.js: bootstrap extensions parity missing");
}

for (const needle of [
  "CPF7_REFERENCE_GOLDEN_COUNT",
  "cpf7_reference_golden_ids",
  "cpf7_mv3_api_subset_ready",
]) {
  if (!extLib.includes(needle)) {
    errors.push(`lertiva-extensions: missing ${needle}`);
  }
}

const golden = path.join(root, "testdata/extensions/cpf7-reference-golden.json");
if (!fs.existsSync(golden)) {
  errors.push("testdata/extensions/cpf7-reference-golden.json missing");
} else {
  const ids = JSON.parse(fs.readFileSync(golden, "utf8")).extension_ids ?? [];
  if (ids.length !== 5) {
    errors.push("cpf7-reference-golden.json must list 5 extension_ids");
  }
}

const extDoc = path.join(root, "docs/EXTENSIONS_COMPETITOR_PARITY.md");
if (!fs.existsSync(extDoc)) {
  errors.push("EXTENSIONS_COMPETITOR_PARITY.md missing");
} else if (!fs.readFileSync(extDoc, "utf8").includes("CPF-7")) {
  errors.push("EXTENSIONS_COMPETITOR_PARITY.md: CPF-7 note missing");
}

if (errors.length) {
  console.error("verify-cpf7-extensions-mv3: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-c10-extensions-competitor.mjs", { stdio: "inherit", cwd: root });
console.log("verify-cpf7-extensions-mv3: ok");