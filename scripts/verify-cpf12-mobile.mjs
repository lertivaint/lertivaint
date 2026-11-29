#!/usr/bin/env node
/** CPF-12 — mobil ship gate + C12/B12 zinciri. */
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
const mobileRs = fs.readFileSync(
  path.join(root, "crates/lertiva-mobile/src/lib.rs"),
  "utf8",
);

const waveMatch =
  lib.match(/EXPLORER_SHELL_FIX_WAVE:\s*&str\s*=\s*\n\s*"([^"]+)"/) ||
  lib.match(/EXPLORER_SHELL_FIX_WAVE:\s*&str\s*=\s*"([^"]+)"/);
const uiMatch =
  lib.match(/SHELL_UI_MAIN_CACHE_QUERY:\s*&str\s*=\s*\n\s*"([^"]+)"/) ||
  lib.match(/SHELL_UI_MAIN_CACHE_QUERY:\s*&str\s*=\s*"([^"]+)"/);
if (!waveMatch) {
  errors.push("lib.rs: EXPLORER_SHELL_FIX_WAVE missing");
} else if (!uiMatch) {
  errors.push("lib.rs: SHELL_UI_MAIN_CACHE_QUERY missing");
} else if (waveMatch[1] !== uiMatch[1]) {
  errors.push(
    `lib.rs: EXPLORER_SHELL_FIX_WAVE must match SHELL_UI_MAIN_CACHE_QUERY (got wave=${waveMatch[1]} ui=${uiMatch[1]})`,
  );
}
if (!lib.includes('SHELL_MOBILE_CPF12_CONTRACT: &str = "cpf12-mobile-v1"')) {
  errors.push("lib.rs: SHELL_MOBILE_CPF12_CONTRACT missing");
}
if (!lib.includes("shell_mobile_parity_status")) {
  errors.push("lib.rs: shell_mobile_parity_status command missing");
}

if (!mainJs.includes('CPF12_MOBILE_CONTRACT = "cpf12-mobile-v1"')) {
  errors.push("main.js: CPF12_MOBILE_CONTRACT missing");
}
if (!mainJs.includes("shell_mobile_parity_status")) {
  errors.push("main.js: bootstrap mobile parity missing");
}
for (const needle of ["initMobileV2Panel", "mobile_parity_table", "mobile_production_gate"]) {
  if (!mainJs.includes(needle)) {
    errors.push(`main.js: missing ${needle}`);
  }
}

for (const needle of [
  "cpf12_ship_fixture",
  "cpf12_competitor_contract_ready",
  "cpf12_shared_sync_documented",
]) {
  if (!mobileRs.includes(needle)) {
    errors.push(`lertiva-mobile: missing ${needle}`);
  }
}

const fixture = path.join(root, "testdata/mobile/cpf12-ship-fixture.json");
if (!fs.existsSync(fixture)) {
  errors.push("testdata/mobile/cpf12-ship-fixture.json missing");
}

const doc = path.join(root, "docs/MOBILE_COMPETITOR_PARITY.md");
if (!fs.existsSync(doc)) {
  errors.push("MOBILE_COMPETITOR_PARITY.md missing");
} else if (!fs.readFileSync(doc, "utf8").includes("CPF-12")) {
  errors.push("MOBILE_COMPETITOR_PARITY.md: CPF-12 note missing");
}

if (errors.length) {
  console.error("verify-cpf12-mobile: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-c12-mobile-competitor.mjs", { stdio: "inherit", cwd: root });
console.log("verify-cpf12-mobile: ok");