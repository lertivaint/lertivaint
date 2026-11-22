#!/usr/bin/env node
/** CPF-6 program R5 — kırılma raporu Mac saha sözleşmesi. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];
const contract = "cpf6-web-compat-r5-breakage-field-v1";

const required = [
  "scripts/mac-explorer-cpf6-breakage-field-smoke.sh",
  "scripts/mac-explorer-cpf6-breakage-field-probe.mjs",
  "scripts/cpf6-web-compat-r5-breakage-field-mock-smoke.mjs",
  "crates/lertiva-shell/src/cpf6_web_compat_r5_breakage_field.rs",
  "testdata/shell/cpf6-web-compat-r5-breakage-field-fixture.json",
  "docs/CPF6_WEB_COMPAT_100.md",
  "docs/WEB_COMPAT_BREAKAGE_REPORT.md",
  ".github/ISSUE_TEMPLATE/web-compat-regression.yml",
];

for (const rel of required) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const smoke = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-cpf6-breakage-field-smoke.sh"),
  "utf8",
);
if (!smoke.includes(contract) || !smoke.includes("cpf6-breakage-field-last.json")) {
  errors.push("breakage-field-smoke.sh: contract or operator record missing");
}

const shellChrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
if (!shellChrome.includes("cpf6WebCompatBreakageFieldLine")) {
  errors.push("shell-chrome.js: cpf6WebCompatBreakageFieldLine missing");
}
if (!shellChrome.includes("dataset.cpf6BreakageFieldR5")) {
  errors.push("shell-chrome.js: cpf6BreakageFieldR5 dataset missing");
}

const doc = fs.readFileSync(path.join(root, "docs/CPF6_WEB_COMPAT_100.md"), "utf8");
if (!doc.includes("verify-cpf6-web-compat-r5-breakage-field.mjs")) {
  errors.push("CPF6_WEB_COMPAT_100.md: R5 verify missing");
}

if (errors.length) {
  console.error("verify-cpf6-web-compat-r5-breakage-field: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/cpf6-web-compat-r5-breakage-field-mock-smoke.mjs", {
  stdio: "inherit",
  cwd: root,
});

execSync("bash scripts/mac-explorer-cpf6-breakage-field-smoke.sh", {
  stdio: "inherit",
  cwd: root,
});

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf6-web-compat-r5-breakage-field: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf6-web-compat-r5-breakage-field.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf6-web-compat-r5-breakage-field: ok");