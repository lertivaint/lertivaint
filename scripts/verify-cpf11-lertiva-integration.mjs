#!/usr/bin/env node
/** CPF-11 — Lertiva Zip/Arc/Page + C6/B6 zinciri. */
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
const bridgeRs = fs.readFileSync(
  path.join(root, "crates/lertiva-bridge/src/lertiva_integration_production.rs"),
  "utf8",
);

if (!lib.includes('EXPLORER_SHELL_FIX_WAVE: &str = "0.0.78-cpf11-lertiva"')) {
  errors.push("lib.rs: EXPLORER_SHELL_FIX_WAVE must be 0.0.78-cpf11-lertiva");
}
if (!lib.includes('SHELL_LERTIVA_CPF11_CONTRACT: &str = "cpf11-lertiva-v1"')) {
  errors.push("lib.rs: SHELL_LERTIVA_CPF11_CONTRACT missing");
}
if (!lib.includes("shell_lertiva_parity_status")) {
  errors.push("lib.rs: shell_lertiva_parity_status command missing");
}

if (!mainJs.includes('CPF11_LERTIVA_CONTRACT = "cpf11-lertiva-v1"')) {
  errors.push("main.js: CPF11_LERTIVA_CONTRACT missing");
}
if (!mainJs.includes("shell_lertiva_parity_status")) {
  errors.push("main.js: bootstrap lertiva parity missing");
}
for (const needle of ["updateLertivaPresignBanner", "lertiva_production_gate"]) {
  if (!mainJs.includes(needle)) {
    errors.push(`main.js: missing ${needle}`);
  }
}

for (const needle of [
  "cpf11_roundtrip_fixture",
  "cpf11_zip_arc_page_contract_ready",
  "cpf11_handlers_satisfied",
]) {
  if (!bridgeRs.includes(needle)) {
    errors.push(`lertiva_integration_production.rs: missing ${needle}`);
  }
}

const fixture = path.join(root, "testdata/lertiva/cpf11-roundtrip-fixture.json");
if (!fs.existsSync(fixture)) {
  errors.push("testdata/lertiva/cpf11-roundtrip-fixture.json missing");
}

const doc = path.join(root, "docs/LERTIVA_COMPETITOR_PARITY.md");
if (!fs.readFileSync(doc, "utf8").includes("CPF-11")) {
  errors.push("LERTIVA_COMPETITOR_PARITY.md: CPF-11 note missing");
}

if (errors.length) {
  console.error("verify-cpf11-lertiva-integration: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-c6-lertiva-competitor.mjs", { stdio: "inherit", cwd: root });
console.log("verify-cpf11-lertiva-integration: ok");