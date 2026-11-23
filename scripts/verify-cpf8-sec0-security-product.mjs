#!/usr/bin/env node
/** SEC-0 — kapalı varsayılan + localhost (%95→%100, Chrome’dan sıkı). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-sec-localhost-default-100-v1";
const errors = [];

for (const [file, needles] of [
  [
    path.join(root, "crates/lertiva-core/src/devtools.rs"),
    [
      "CPF8_DEVTOOLS_SECURITY_PLAN_CONTRACT",
      "cpf8_devtools_security_posture_ready",
      "sec_loopback_forced_on_opt_in_without_remote_policy",
      "CPF8_DEVTOOLS_SECURITY_LEGACY_PERCENT",
    ],
  ],
  [
    path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
    ["devtools_security_product_percent", "CPF-8 DevTools security"],
  ],
  [
    path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
    ["cpf8DevToolsSecurityProductLine", "sec0=1"],
  ],
  [path.join(root, "docs/DEVTOOLS.md"), ["LERTIVAINT_DEVTOOLS_POLICY_REMOTE"]],
]) {
  const text = fs.readFileSync(file, "utf8");
  for (const needle of needles) {
    if (!text.includes(needle)) errors.push(`${path.basename(file)}: missing ${needle}`);
  }
}

const fx = fs.readFileSync(
  path.join(root, "testdata/devtools/cpf8-inspect-fixture.json"),
  "utf8",
);
if (!fx.includes(contract)) {
  errors.push(`cpf8-inspect-fixture.json: missing ${contract}`);
}

if (!fs.existsSync(path.join(root, "docs/CPF8_DEVTOOLS_SECURITY_PRODUCT_100_PLAN.md"))) {
  errors.push("CPF8_DEVTOOLS_SECURITY_PRODUCT_100_PLAN.md missing");
}

if (errors.length) {
  console.error("verify-cpf8-sec0-security-product: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-core cpf8_devtools_security", { stdio: "inherit", cwd: root });
execSync("cargo test -p lertiva-core sec_loopback", { stdio: "inherit", cwd: root });

console.log(`verify-cpf8-sec0-security-product: ok (${contract})`);

execSync("node scripts/verify-cpf8-sc0-shell-dev-console.mjs", {
  stdio: "inherit",
  cwd: root,
});