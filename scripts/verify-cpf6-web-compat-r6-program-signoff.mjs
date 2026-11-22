#!/usr/bin/env node
/** CPF-6 program R6 — R0–R5 saha + CPF-6R-7 kapanış bundle. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];
const contract = "cpf6-web-compat-r6-program-v1";

const required = [
  "scripts/cpf6-web-compat-r6-program-mock-smoke.mjs",
  "scripts/mac-explorer-cpf6-web-compat-program-r6-signoff.sh",
  "crates/lertiva-shell/src/cpf6_web_compat_r6_program_signoff.rs",
  "testdata/shell/cpf6-web-compat-r6-program-fixture.json",
  "docs/CPF6_WEB_COMPAT_100.md",
  "scripts/verify-cpf6r7-program-signoff.mjs",
];

for (const rel of required) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const doc = fs.readFileSync(path.join(root, "docs/CPF6_WEB_COMPAT_100.md"), "utf8");
if (!doc.includes(contract) || !doc.includes("cpf6-web-compat-program-signoff-last.json")) {
  errors.push("CPF6_WEB_COMPAT_100.md: R6 program signoff doc incomplete");
}

const shellChrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
if (!shellChrome.includes("cpf6WebCompatProgramFieldLine")) {
  errors.push("shell-chrome.js: cpf6WebCompatProgramFieldLine missing");
}

if (errors.length) {
  console.error("verify-cpf6-web-compat-r6-program-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/cpf6-web-compat-r6-program-mock-smoke.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpf6_web_compat_r6_", {
  stdio: "inherit",
  cwd: root,
});

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf6-web-compat-r6-program-signoff: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf6-web-compat-r6-program-signoff.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

execSync("node scripts/verify-cpf6-intel-field-chain.mjs", {
  stdio: "inherit",
  cwd: root,
});

console.log("verify-cpf6-web-compat-r6-program-signoff: ok");