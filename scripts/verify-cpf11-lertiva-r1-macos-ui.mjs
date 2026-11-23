#!/usr/bin/env node
/** CPF-11 program R1 — dürüst macOS Lertiva Ayarlar metni. */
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
  "pushCpf11LertivaSettingsLines",
  "cpf11-lertiva-consumer-surface-v1",
  "cpf11LertivaFieldTierLine",
  "cpf11LertivaProductsLine",
  "cpf11LertivaPresignLine",
  "cpf11LertivaProductionGateLine",
  "cpf11LertivaTechnicalLine",
  "dataset.cpf11FieldTier",
  "dataset.cpf11LertivaFieldR1",
];

for (const needle of fnNeedles) {
  if (!shellChrome.includes(needle)) {
    errors.push(`shell-chrome.js: missing ${needle}`);
  }
}

for (const needle of [
  "dataset.cpf11FieldTier",
  "dataset.cpf11FieldCompleteness",
  "dataset.cpf11LertivaFieldR1",
  "cpf11-shell-boot-parity-v1",
  "cpf11ShellBootParityReady",
  "cpf11LertivaFieldTier",
  "cpf11LertivaCompletenessPct",
]) {
  if (!mainJs.includes(needle)) {
    errors.push(`main.js: missing ${needle}`);
  }
}

const ftlKeys = [
  "shell-settings-lertiva-field-summary",
  "shell-settings-lertiva-tier-beta-daily",
  "shell-settings-lertiva-products-ready",
  "shell-settings-lertiva-production-off",
];

for (const key of ftlKeys) {
  if (!enFtl.includes(`${key} =`)) {
    errors.push(`en.ftl: missing ${key}`);
  }
  if (!trFtl.includes(`${key} =`)) {
    errors.push(`tr.ftl: missing ${key}`);
  }
}

const fixturePath = path.join(root, "testdata/shell/cpf11-lertiva-r1-macos-ui-fixture.json");
if (fs.existsSync(fixturePath)) {
  const fixture = JSON.parse(fs.readFileSync(fixturePath, "utf8"));
  if (!fixture.settings_field_tier_honest_ui) {
    errors.push("cpf11 r1 fixture: settings_field_tier_honest_ui must be true");
  }
} else {
  errors.push("missing cpf11-lertiva-r1-macos-ui-fixture.json");
}

const doc = path.join(root, "docs/LERTIVA_COMPETITOR_PARITY.md");
if (
  !fs.existsSync(doc) ||
  !fs.readFileSync(doc, "utf8").includes("verify-cpf11-lertiva-r1-macos-ui.mjs")
) {
  errors.push("LERTIVA_COMPETITOR_PARITY.md: R1 verify missing");
}

if (errors.length) {
  console.error("verify-cpf11-lertiva-r1-macos-ui: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf11-lertiva-r1-macos-ui: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf11-lertiva-r1-macos-ui.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

execSync("cargo test -p lertiva-shell cpf11_lertiva_r1_ --quiet", {
  stdio: "inherit",
  cwd: root,
});

console.log("verify-cpf11-lertiva-r1-macos-ui: ok");