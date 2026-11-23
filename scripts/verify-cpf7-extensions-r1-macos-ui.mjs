#!/usr/bin/env node
/** CPF-7 program R1 — dürüst macOS uzantı Ayarlar metni. */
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
  "pushCpf7ExtensionsSettingsLines",
  "cpf7-extensions-consumer-surface-v1",
  "cpf7ExtensionsFieldTierLine",
  "cpf7ExtensionsGoldenLine",
  "cpf7ExtensionsMvpLine",
  "cpf7ExtensionsRuntimeHostLine",
  "cpf7ExtensionsSideloadLine",
  "cpf7ExtensionsGoldenGreenLine",
  "cpf7ExtensionsProductionGateLine",
  "cpf7ExtensionsTechnicalLine",
  "dataset.cpf7FieldTier",
  "dataset.cpf7ExtensionsFieldR1",
];

for (const needle of fnNeedles) {
  if (!shellChrome.includes(needle)) {
    errors.push(`shell-chrome.js: missing ${needle}`);
  }
}

for (const needle of [
  "dataset.cpf7FieldTier",
  "dataset.cpf7FieldCompleteness",
  "dataset.cpf7ExtensionsFieldR1",
]) {
  if (!mainJs.includes(needle)) {
    errors.push(`main.js: missing ${needle}`);
  }
}

const ftlKeys = [
  "shell-settings-extensions-field-summary",
  "shell-settings-extensions-tier-beta-daily",
  "shell-settings-extensions-golden-ready",
  "shell-settings-extensions-mvp-ready",
  "shell-settings-extensions-host-ready",
  "shell-settings-extensions-production-off",
];

for (const key of ftlKeys) {
  if (!enFtl.includes(`${key} =`)) {
    errors.push(`en.ftl: missing ${key}`);
  }
  if (!trFtl.includes(`${key} =`)) {
    errors.push(`tr.ftl: missing ${key}`);
  }
}

const fixturePath = path.join(root, "testdata/shell/cpf7-extensions-r1-macos-ui-fixture.json");
if (fs.existsSync(fixturePath)) {
  const fixture = JSON.parse(fs.readFileSync(fixturePath, "utf8"));
  if (!fixture.settings_field_tier_honest_ui) {
    errors.push("cpf7 r1 fixture: settings_field_tier_honest_ui must be true");
  }
} else {
  errors.push("missing cpf7-extensions-r1-macos-ui-fixture.json");
}

const doc = path.join(root, "docs/CPF7_EXTENSIONS_100.md");
if (!fs.existsSync(doc) || !fs.readFileSync(doc, "utf8").includes("verify-cpf7-extensions-r1-macos-ui.mjs")) {
  errors.push("CPF7_EXTENSIONS_100.md: R1 verify missing");
}

if (errors.length) {
  console.error("verify-cpf7-extensions-r1-macos-ui: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf7-extensions-r1-macos-ui: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf7-extensions-r1-macos-ui.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

execSync("cargo test -p lertiva-shell cpf7_extensions_r1_ --quiet", {
  stdio: "inherit",
  cwd: root,
});

console.log("verify-cpf7-extensions-r1-macos-ui: ok");