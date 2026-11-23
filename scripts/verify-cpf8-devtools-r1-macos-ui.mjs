#!/usr/bin/env node
/** CPF-8 program R1 — dürüst macOS DevTools Ayarlar metni. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const shellChrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
const mainJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/main.js"),
  "utf8",
);
const enFtl = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/locales/en.ftl"),
  "utf8",
);
const trFtl = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/locales/tr.ftl"),
  "utf8",
);

const fnNeedles = [
  "pushCpf8DevToolsSettingsLines",
  "cpf8-devtools-consumer-surface-v1",
  "cpf8DevToolsFieldTierLine",
  "cpf8DevToolsInspectLine",
  "cpf8DevToolsSecureLine",
  "cpf8DevToolsLocalhostLine",
  "cpf8DevToolsProductionGateLine",
  "cpf8DevToolsElementsDomLine",
  "cpf8DevToolsTechnicalLine",
  "dataset.cpf8FieldTier",
  "dataset.cpf8DevToolsFieldR1",
  "dataset.cpf8ElementsDomEd0",
];

for (const needle of fnNeedles) {
  if (!shellChrome.includes(needle)) {
    errors.push(`shell-chrome.js: missing ${needle}`);
  }
}

for (const needle of [
  "dataset.cpf8FieldTier",
  "dataset.cpf8FieldCompleteness",
  "dataset.cpf8DevToolsFieldR1",
]) {
  if (!mainJs.includes(needle)) {
    errors.push(`main.js: missing ${needle}`);
  }
}

const ftlKeys = [
  "shell-settings-devtools-field-summary",
  "shell-settings-devtools-tier-beta-daily",
  "shell-settings-devtools-inspect-ready",
  "shell-settings-devtools-secure-ready",
  "shell-settings-devtools-localhost-off",
  "shell-settings-devtools-production-off",
  "shell-settings-devtools-elements-remote-attach",
];

for (const key of ftlKeys) {
  if (!enFtl.includes(`${key} =`)) {
    errors.push(`en.ftl: missing ${key}`);
  }
  if (!trFtl.includes(`${key} =`)) {
    errors.push(`tr.ftl: missing ${key}`);
  }
}

const fixturePath = path.join(root, "testdata/shell/cpf8-devtools-r1-macos-ui-fixture.json");
if (fs.existsSync(fixturePath)) {
  const fixture = JSON.parse(fs.readFileSync(fixturePath, "utf8"));
  if (!fixture.settings_field_tier_honest_ui) {
    errors.push("cpf8 r1 fixture: settings_field_tier_honest_ui must be true");
  }
} else {
  errors.push("missing cpf8-devtools-r1-macos-ui-fixture.json");
}

const doc = path.join(root, "docs/CPF8_DEVTOOLS_100.md");
if (!fs.existsSync(doc) || !fs.readFileSync(doc, "utf8").includes("verify-cpf8-devtools-r1-macos-ui.mjs")) {
  errors.push("CPF8_DEVTOOLS_100.md: R1 verify missing");
}

if (errors.length) {
  console.error("verify-cpf8-devtools-r1-macos-ui: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf8-devtools-r1-macos-ui: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf8-devtools-r1-macos-ui.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

execSync("cargo test -p lertiva-shell cpf8_devtools_r1_ --quiet", {
  stdio: "inherit",
  cwd: root,
});

console.log("verify-cpf8-devtools-r1-macos-ui: ok");