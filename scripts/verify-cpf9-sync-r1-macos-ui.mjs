#!/usr/bin/env node
/** CPF-9 program R1 — dürüst macOS Sync/PWA Ayarlar metni. */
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
  "pushCpf9SyncSettingsLines",
  "cpf9-sync-consumer-surface-v1",
  "cpf9SyncFieldTierLine",
  "cpf9SyncLocalFirstLine",
  "cpf9SyncPwaLine",
  "cpf9SyncRoundtripLine",
  "cpf9SyncProductionGateLine",
  "cpf9SyncTechnicalLine",
  "dataset.cpf9FieldTier",
  "dataset.cpf9SyncFieldR1",
];

for (const needle of fnNeedles) {
  if (!shellChrome.includes(needle)) {
    errors.push(`shell-chrome.js: missing ${needle}`);
  }
}

for (const needle of [
  "dataset.cpf9FieldTier",
  "dataset.cpf9FieldCompleteness",
  "dataset.cpf9SyncFieldR1",
  "cpf9-shell-boot-parity-v1",
  "cpf9ShellBootParityReady",
]) {
  if (!mainJs.includes(needle)) {
    errors.push(`main.js: missing ${needle}`);
  }
}

const ftlKeys = [
  "shell-settings-sync-field-summary",
  "shell-settings-sync-tier-beta-daily",
  "shell-settings-sync-local-first-on",
  "shell-settings-sync-pwa-ready",
  "shell-settings-sync-production-off",
];

for (const key of ftlKeys) {
  if (!enFtl.includes(`${key} =`)) {
    errors.push(`en.ftl: missing ${key}`);
  }
  if (!trFtl.includes(`${key} =`)) {
    errors.push(`tr.ftl: missing ${key}`);
  }
}

const fixturePath = path.join(root, "testdata/shell/cpf9-sync-r1-macos-ui-fixture.json");
if (fs.existsSync(fixturePath)) {
  const fixture = JSON.parse(fs.readFileSync(fixturePath, "utf8"));
  if (!fixture.settings_field_tier_honest_ui) {
    errors.push("cpf9 r1 fixture: settings_field_tier_honest_ui must be true");
  }
} else {
  errors.push("missing cpf9-sync-r1-macos-ui-fixture.json");
}

const doc = path.join(root, "docs/CPF9_SYNC_100.md");
if (!fs.existsSync(doc) || !fs.readFileSync(doc, "utf8").includes("verify-cpf9-sync-r1-macos-ui.mjs")) {
  errors.push("CPF9_SYNC_100.md: R1 verify missing");
}

if (errors.length) {
  console.error("verify-cpf9-sync-r1-macos-ui: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf9-sync-r1-macos-ui: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf9-sync-r1-macos-ui.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

execSync("cargo test -p lertiva-shell cpf9_sync_r1_ --quiet", {
  stdio: "inherit",
  cwd: root,
});

console.log("verify-cpf9-sync-r1-macos-ui: ok");