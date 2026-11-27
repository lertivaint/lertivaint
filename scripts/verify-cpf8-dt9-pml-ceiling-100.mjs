#!/usr/bin/env node
/** DT-9 — PML/Lighthouse rubrik tavanı %100. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-dt9-pml-ceiling-100-v1";
const errors = [];

const rs = fs.readFileSync(path.join(root, "crates/lertiva-core/src/devtools.rs"), "utf8");
for (const needle of [
  contract,
  "CPF8_PML_IN_APP_COMPLETE_PERCENT: u8 = 100",
  "cpf8_dt9_pml_ceiling_100_ready",
  "full_parity_targeted: cpf8_pml_signoff_ready",
]) {
  if (!rs.includes(needle)) errors.push(`devtools.rs: missing ${needle}`);
}

const chrome = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"), "utf8");
if (!chrome.includes(">= 100")) {
  errors.push("shell-chrome.js: PML stamp should use >= 100");
}

if (!fs.readFileSync(path.join(root, "docs/CPF8_DEVTOOLS_CHROME_SURPASS_ROADMAP.md"), "utf8").includes(contract)) {
  errors.push("roadmap: missing DT-9 contract");
}

if (errors.length) {
  console.error("verify-cpf8-dt9-pml-ceiling-100: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-core cpf8_pml", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf8-dt9-pml-ceiling-100: ok (${contract})`);