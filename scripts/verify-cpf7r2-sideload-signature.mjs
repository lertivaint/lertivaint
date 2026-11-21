#!/usr/bin/env node
/** CPF-7R-2 — sideload UX + rules digest + issue şablonu. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];
const wave = "0.0.126-cpfshellrealcompetitorprogram-program-signoff";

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
const templatePath = path.join(root, ".github/ISSUE_TEMPLATE/extensions-sideload-regression.yml");

if (!lib.includes(`EXPLORER_SHELL_FIX_WAVE: &str = "${wave}"`)) {
  errors.push(`lib.rs: wave must be ${wave}`);
}
if (!lib.includes('SHELL_CPF7R2_SIDELOAD_CONTRACT: &str = "cpf7r2-sideload-v1"')) {
  errors.push("lib.rs: SHELL_CPF7R2_SIDELOAD_CONTRACT missing");
}
for (const needle of [
  "cpf7r2_sideload_contract",
  "rules_digest_gate_ready",
  "sideload_report_url",
  "settings_sideload_surface_ready",
]) {
  if (!lib.includes(needle)) {
    errors.push(`lib.rs missing ${needle}`);
  }
}

if (!mainJs.includes('CPF7R2_SIDELOAD_CONTRACT = "cpf7r2-sideload-v1"')) {
  errors.push("main.js: CPF7R2 contract missing");
}
if (!mainJs.includes("dataset.cpf7SideloadReportReady")) {
  errors.push("main.js: sideload report bootstrap markers missing");
}

if (!shellChrome.includes("cpf7r2SettingsSurface")) {
  errors.push("shell-chrome.js: cpf7r2 settings surface missing");
}
if (!shellChrome.includes("sideload=1")) {
  errors.push("shell-chrome.js: sideload bit missing");
}

if (!fs.existsSync(templatePath)) {
  errors.push("extensions-sideload-regression.yml missing");
} else {
  const tpl = fs.readFileSync(templatePath, "utf8");
  for (const id of ["extension_id", "rules_sha256_hex", "shell_fix_wave"]) {
    if (!tpl.includes(id)) {
      errors.push(`issue template missing field ${id}`);
    }
  }
}

const sideloadDoc = path.join(root, "docs/EXTENSIONS_SIDELOAD_SIGNATURE.md");
if (!fs.existsSync(sideloadDoc)) {
  errors.push("EXTENSIONS_SIDELOAD_SIGNATURE.md missing");
}

if (!fs.existsSync(path.join(root, "e2e/cpf7r2-sideload-signature.spec.mjs"))) {
  errors.push("cpf7r2 e2e missing");
}
if (
  !fs.readFileSync(path.join(root, "docs/SHELL_COMPETITOR_PARITY.md"), "utf8").includes("CPF-7R-2")
) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-7R-2 row missing");
}
if (
  !fs
    .readFileSync(path.join(root, "docs/EXTENSIONS_COMPETITOR_PARITY.md"), "utf8")
    .includes("CPF-7R-2")
) {
  errors.push("EXTENSIONS_COMPETITOR_PARITY.md: CPF-7R-2 note missing");
}

if (errors.length) {
  console.error("verify-cpf7r2-sideload-signature: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf7r2_", { stdio: "inherit", cwd: root });
execSync(
  "cargo test -p lertiva-extensions b10_rejects_corrupt_rules_signature --quiet",
  { stdio: "inherit", cwd: root },
);

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf7r2-sideload-signature: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf7r2-sideload-signature.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf7r2-sideload-signature: ok");