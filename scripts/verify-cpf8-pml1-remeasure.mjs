#!/usr/bin/env node
/** PML yeniden ölçüm — ~45–60 remote kısmi vs PML-5 tavan 72% (tam parity yok). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-pml-remeasure-v1";
const errors = [];

const rs = fs.readFileSync(
  path.join(root, "crates/lertiva-core/src/devtools.rs"),
  "utf8",
);
for (const needle of [
  "CPF8_PML_REMEASURE_CONTRACT",
  "CPF8_PML_SAHA_LEGACY_BAND_LOW",
  "CPF8_PML_SAHA_LEGACY_BAND_HIGH",
  "cpf8_pml_remeasure_legacy_band",
]) {
  if (!rs.includes(needle)) errors.push(`devtools.rs: missing ${needle}`);
}

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
for (const needle of ["pml_remeasure_contract", "pml_saha_legacy_band_low"]) {
  if (!lib.includes(needle)) errors.push(`lib.rs: missing ${needle}`);
}

const plan = fs.readFileSync(
  path.join(root, "docs/CPF8_PML_PARTIAL_PLAN.md"),
  "utf8",
);
if (!plan.includes("Yeniden ölçüm")) {
  errors.push("CPF8_PML_PARTIAL_PLAN.md: missing Yeniden ölçüm section");
}

if (errors.length) {
  console.error("verify-cpf8-pml1-remeasure: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-core cpf8_pml", { stdio: "inherit", cwd: root });

console.log(`verify-cpf8-pml1-remeasure: ok (${contract})`);
console.log(
  "PML re-measure · legacy remote partial band 45–60 · DT-9 in-app/UX cap 100% · full_parity_targeted when signoff",
);

execSync("node scripts/verify-cpf8-ud0-unified-dock-entry.mjs", {
  stdio: "inherit",
  cwd: root,
});