#!/usr/bin/env node
/** CPF-6R-2 — web compat kırılma raporu (issue şablonu + shell yüzeyi). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];
const wave = "0.0.125-cpfshellchromeprogramcomplete-program-signoff";

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const mainJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/main.js"),
  "utf8",
);
const shellChrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
const templatePath = path.join(root, ".github/ISSUE_TEMPLATE/web-compat-regression.yml");

if (!lib.includes(`EXPLORER_SHELL_FIX_WAVE: &str = "${wave}"`)) {
  errors.push(`lib.rs: wave must be ${wave}`);
}
if (!lib.includes('SHELL_CPF6R2_BREAKAGE_REPORT_CONTRACT: &str = "cpf6r2-breakage-v1"')) {
  errors.push("lib.rs: SHELL_CPF6R2_BREAKAGE_REPORT_CONTRACT missing");
}
for (const needle of [
  "cpf6r2_breakage_report_contract",
  "breakage_report_url",
  "settings_breakage_report_surface_ready",
]) {
  if (!lib.includes(needle)) {
    errors.push(`lib.rs missing ${needle}`);
  }
}

if (!mainJs.includes('CPF6R2_BREAKAGE_REPORT_CONTRACT = "cpf6r2-breakage-v1"')) {
  errors.push("main.js: CPF6R2 contract missing");
}
if (!mainJs.includes("dataset.cpf6BreakageReportReady")) {
  errors.push("main.js: breakage report bootstrap markers missing");
}

if (!shellChrome.includes("cpf6r2SettingsSurface")) {
  errors.push("shell-chrome.js: cpf6r2 settings surface missing");
}
if (!shellChrome.includes("report=1")) {
  errors.push("shell-chrome.js: report bit missing");
}

if (!fs.existsSync(templatePath)) {
  errors.push("web-compat-regression.yml missing");
} else {
  const tpl = fs.readFileSync(templatePath, "utf8");
  for (const id of ["regression_url", "fixture_id", "shell_fix_wave"]) {
    if (!tpl.includes(id)) {
      errors.push(`issue template missing field ${id}`);
    }
  }
}

const breakageDoc = path.join(root, "docs/WEB_COMPAT_BREAKAGE_REPORT.md");
if (!fs.existsSync(breakageDoc)) {
  errors.push("WEB_COMPAT_BREAKAGE_REPORT.md missing");
}

if (!fs.existsSync(path.join(root, "e2e/cpf6r2-breakage-report.spec.mjs"))) {
  errors.push("cpf6r2 e2e missing");
}
if (!fs.readFileSync(path.join(root, "docs/SHELL_COMPETITOR_PARITY.md"), "utf8").includes("CPF-6R-2")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-6R-2 row missing");
}

if (errors.length) {
  console.error("verify-cpf6r2-breakage-report: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf6r2_", { stdio: "inherit", cwd: root });

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf6r2-breakage-report: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync("npx playwright test e2e/cpf6r2-breakage-report.spec.mjs --config playwright.config.mjs", {
    stdio: "inherit",
    cwd: root,
    env: { ...process.env, CI: process.env.CI || "1" },
  });
}

console.log("verify-cpf6r2-breakage-report: ok");