#!/usr/bin/env node
/** CPF-8 DT-13 — surpass → Mac saha %100 operatör zinciri (repo). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-dt13-surpass-field-mac-v1";
const errors = [];

const checks = [
  [
    path.join(root, "scripts/mac-explorer-cpf8-dt7-dt11-surpass-chain.sh"),
    [contract, "--field-signoff", "mac-explorer-cpf8-devtools-field-100-signoff.sh"],
  ],
  [
    path.join(root, "crates/lertiva-core/src/devtools.rs"),
    ["CPF8_DT13_SURPASS_FIELD_MAC_CONTRACT", "cpf8_dt13_surpass_field_mac_signoff_ready"],
  ],
  [path.join(root, "docs/CPF8_DEVTOOLS_CHROME_SURPASS_ROADMAP.md"), [contract, "DT-13"]],
];

for (const [file, needles] of checks) {
  const text = fs.readFileSync(file, "utf8");
  for (const needle of needles) {
    if (!text.includes(needle)) errors.push(`${path.relative(root, file)}: missing ${needle}`);
  }
}

if (errors.length) {
  console.error("verify-cpf8-dt13-surpass-field-mac: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

const uiPort = process.env.LERTIVAINT_UI_PORT || "4173";
execSync("node scripts/verify-cpf8-dt12-chrome-surpass-signoff.mjs", {
  stdio: "inherit",
  cwd: root,
  env: { ...process.env, LERTIVAINT_UI_PORT: uiPort, CI: process.env.CI || "1" },
});
execSync("cargo test -p lertiva-core cpf8_dt13_surpass", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf8-dt13-surpass-field-mac: ok (${contract})`);