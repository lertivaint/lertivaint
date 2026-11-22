#!/usr/bin/env node
/** CPF-6 program R4 — golden 50 Mac saha sözleşmesi. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];
const contract = "cpf6-web-compat-r4-golden-fifty-field-v1";

const required = [
  "scripts/mac-explorer-cpf6-golden-fifty-field-smoke.sh",
  "scripts/mac-explorer-cpf6-golden-fifty-field-probe.mjs",
  "scripts/cpf6-web-compat-r4-golden-fifty-field-mock-smoke.mjs",
  "crates/lertiva-shell/src/cpf6_web_compat_r4_golden_fifty_field.rs",
  "testdata/shell/cpf6-web-compat-r4-golden-fifty-field-fixture.json",
  "docs/CPF6_WEB_COMPAT_100.md",
  "testdata/web-compat/cpf6-golden-live-urls.json",
  "scripts/sync-cpf6-golden-live-50.mjs",
  "scripts/mac-explorer-golden-url-smoke.sh",
];

for (const rel of required) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const smoke = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-cpf6-golden-fifty-field-smoke.sh"),
  "utf8",
);
if (!smoke.includes(contract) || !smoke.includes("cpf6-golden-fifty-field-last.json")) {
  errors.push("golden-fifty-field-smoke.sh: contract or operator record missing");
}

const shellChrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
if (!shellChrome.includes("cpf6WebCompatGoldenFiftyFieldLine")) {
  errors.push("shell-chrome.js: cpf6WebCompatGoldenFiftyFieldLine missing");
}
if (!shellChrome.includes("dataset.cpf6GoldenFiftyFieldR4")) {
  errors.push("shell-chrome.js: cpf6GoldenFiftyFieldR4 dataset missing");
}

const doc = fs.readFileSync(path.join(root, "docs/CPF6_WEB_COMPAT_100.md"), "utf8");
if (!doc.includes("verify-cpf6-web-compat-r4-golden-fifty-field.mjs")) {
  errors.push("CPF6_WEB_COMPAT_100.md: R4 verify missing");
}

if (errors.length) {
  console.error("verify-cpf6-web-compat-r4-golden-fifty-field: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/cpf6-web-compat-r4-golden-fifty-field-mock-smoke.mjs", {
  stdio: "inherit",
  cwd: root,
});

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf6-web-compat-r4-golden-fifty-field: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf6-web-compat-r4-golden-fifty-field.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf6-web-compat-r4-golden-fifty-field: ok");