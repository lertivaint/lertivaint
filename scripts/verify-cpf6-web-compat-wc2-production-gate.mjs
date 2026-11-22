#!/usr/bin/env node
/** CPF-6 WC-2 — web uyumluluk üretim kapısı (ayar + strict sync). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf6-web-compat-wc2-production-v1";
const errors = [];

const required = [
  "testdata/shell/cpf6-web-compat-wc2-production-fixture.json",
  "crates/lertiva-shell/src/cpf6_web_compat_wc2_production.rs",
  "docs/CPF6_WEB_COMPAT_FIELD_100_PLAN.md",
];

for (const rel of required) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const plan = fs.readFileSync(
  path.join(root, "docs/CPF6_WEB_COMPAT_FIELD_100_PLAN.md"),
  "utf8",
);
if (!plan.includes(contract)) {
  errors.push(`CPF6_WEB_COMPAT_FIELD_100_PLAN.md: missing ${contract}`);
}

for (const ftl of ["en.ftl", "tr.ftl"]) {
  const text = fs.readFileSync(
    path.join(root, "apps/explorer-desktop/ui/locales", ftl),
    "utf8",
  );
  if (!text.includes("shell-settings-production-web-compat")) {
    errors.push(`${ftl}: shell-settings-production-web-compat missing`);
  }
}

if (errors.length) {
  console.error("verify-cpf6-web-compat-wc2-production-gate: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf6_web_compat_wc2_", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-core wc2_production_web_compat --quiet", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf6-web-compat-wc2-production-gate: ok (${contract})`);