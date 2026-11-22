#!/usr/bin/env node
/** CPF-6 program R3 — WPT alt küme Mac saha sözleşmesi. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];
const contract = "cpf6-web-compat-r3-wpt-field-v1";

const required = [
  "scripts/mac-explorer-cpf6-wpt-field-smoke.sh",
  "scripts/mac-explorer-cpf6-wpt-field-probe.mjs",
  "scripts/cpf6-web-compat-r3-wpt-field-mock-smoke.mjs",
  "crates/lertiva-shell/src/cpf6_web_compat_r3_wpt_field.rs",
  "testdata/shell/cpf6-web-compat-r3-wpt-field-fixture.json",
  "docs/CPF6_WEB_COMPAT_100.md",
  "testdata/web-compat/cpf6-wpt-subset.json",
];

for (const rel of required) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const smoke = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-cpf6-wpt-field-smoke.sh"),
  "utf8",
);
if (!smoke.includes(contract) || !smoke.includes("cpf6-wpt-field-last.json")) {
  errors.push("wpt-field-smoke.sh: contract or operator record missing");
}

const shellChrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
if (!shellChrome.includes("cpf6WebCompatWptFieldLine")) {
  errors.push("shell-chrome.js: cpf6WebCompatWptFieldLine missing");
}
if (!shellChrome.includes("dataset.cpf6WptFieldR3")) {
  errors.push("shell-chrome.js: cpf6WptFieldR3 dataset missing");
}

const doc = fs.readFileSync(path.join(root, "docs/CPF6_WEB_COMPAT_100.md"), "utf8");
if (!doc.includes("verify-cpf6-web-compat-r3-wpt-field.mjs")) {
  errors.push("CPF6_WEB_COMPAT_100.md: R3 verify missing");
}

if (errors.length) {
  console.error("verify-cpf6-web-compat-r3-wpt-field: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/cpf6-web-compat-r3-wpt-field-mock-smoke.mjs", {
  stdio: "inherit",
  cwd: root,
});

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf6-web-compat-r3-wpt-field: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf6-web-compat-r3-wpt-field.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf6-web-compat-r3-wpt-field: ok");