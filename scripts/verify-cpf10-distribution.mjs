#!/usr/bin/env node
/** CPF-10 — dağıtım / updater vitrin + C7/B7 zinciri. */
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
const distRs = fs.readFileSync(
  path.join(root, "crates/lertiva-core/src/distribution.rs"),
  "utf8",
);

if (!lib.includes('SHELL_DISTRIBUTION_CPF10_CONTRACT: &str = "cpf10-distribution-v1"')) {
  errors.push("lib.rs: SHELL_DISTRIBUTION_CPF10_CONTRACT missing");
}
if (!lib.includes("shell_distribution_parity_status")) {
  errors.push("lib.rs: shell_distribution_parity_status command missing");
}

if (!mainJs.includes('CPF10_DISTRIBUTION_CONTRACT = "cpf10-distribution-v1"')) {
  errors.push("main.js: CPF10_DISTRIBUTION_CONTRACT missing");
}
if (!mainJs.includes("shell_distribution_parity_status")) {
  errors.push("main.js: bootstrap distribution parity missing");
}
if (!mainJs.includes("updater_config") || !mainJs.includes("checkVitrinUpdate")) {
  errors.push("main.js: updater_config / checkVitrinUpdate missing");
}
if (!mainJs.includes("vitrin_latest_release_version")) {
  errors.push("main.js: vitrin_latest_release_version IPC (CORS bypass) missing");
}
if (!lib.includes("fn vitrin_latest_release_version")) {
  errors.push("lib.rs: vitrin_latest_release_version command missing");
}
if (!mainJs.includes("product_channel_label")) {
  errors.push("main.js: shell_build_identity product_channel_label ribbon missing");
}
if (!lib.includes("product_channel_label")) {
  errors.push("lib.rs: ShellBuildIdentityView product_channel_label missing");
}
if (!lib.includes("distribution_production_gate")) {
  errors.push("lib.rs: distribution_production_gate missing");
}

for (const needle of [
  "cpf10_updater_fixture",
  "cpf10_prod_origin_matches_vitrin",
  "cpf10_distribution_contract_ready",
  "evaluate_release_identity",
  "product_channel_label",
  "PRODUCT_CHANNEL_LABEL_UNSIGNED_BETA",
]) {
  if (!distRs.includes(needle)) {
    errors.push(`distribution.rs: missing ${needle}`);
  }
}

const fixture = path.join(root, "testdata/distribution/cpf10-updater-fixture.json");
if (!fs.existsSync(fixture)) {
  errors.push("testdata/distribution/cpf10-updater-fixture.json missing");
}

const doc = path.join(root, "docs/DISTRIBUTION_COMPETITOR_PARITY.md");
if (!fs.existsSync(doc)) {
  errors.push("DISTRIBUTION_COMPETITOR_PARITY.md missing");
} else if (!fs.readFileSync(doc, "utf8").includes("CPF-10")) {
  errors.push("DISTRIBUTION_COMPETITOR_PARITY.md: CPF-10 note missing");
}

if (errors.length) {
  console.error("verify-cpf10-distribution: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-c7-distribution-competitor.mjs", { stdio: "inherit", cwd: root });
console.log("verify-cpf10-distribution: ok");