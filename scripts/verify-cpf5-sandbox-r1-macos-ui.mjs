#!/usr/bin/env node
/** CPF-5R-1 — dürüst macOS sandbox / seatbelt Ayarlar metni. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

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
  "pushCpf5SandboxSettingsLines",
  "cpf5-sandbox-consumer-surface-v1",
  "cpf5SandboxTierLine",
  "cpf5SandboxEnforceLine",
  "cpf5SandboxSeatbeltLine",
  "cpf5SandboxHelperLine",
  "cpf5SandboxTechnicalLine",
  "dataset.cpf5FieldTier",
  "dataset.cpf5FieldCompleteness",
  "dataset.cpf5SandboxEnforceEffective",
  "dataset.cpf5MacosSeatbeltEffective",
];

for (const needle of fnNeedles) {
  if (!shellChrome.includes(needle)) {
    errors.push(`shell-chrome.js: missing ${needle}`);
  }
}

for (const needle of [
  "dataset.cpf5FieldTier",
  "dataset.cpf5FieldCompleteness",
  "dataset.cpf5SandboxEnforceEffective",
  "dataset.cpf5MacosSeatbeltEffective",
]) {
  if (!mainJs.includes(needle)) {
    errors.push(`main.js: missing ${needle}`);
  }
}

const ftlKeys = [
  "shell-settings-sandbox-field-summary",
  "shell-settings-sandbox-tier-beta-daily",
  "shell-settings-sandbox-enforce-beta-off",
  "shell-settings-sandbox-seatbelt-beta-off",
  "shell-settings-sandbox-helper-ready-path",
];

for (const key of ftlKeys) {
  if (!enFtl.includes(`${key} =`)) {
    errors.push(`en.ftl: missing ${key}`);
  }
  if (!trFtl.includes(`${key} =`)) {
    errors.push(`tr.ftl: missing ${key}`);
  }
}

const fixturePath = path.join(root, "testdata/shell/cpf5r1-macos-sandbox-fixture.json");
if (fs.existsSync(fixturePath)) {
  const fixture = JSON.parse(fs.readFileSync(fixturePath, "utf8"));
  if (!fixture.settings_field_tier_honest_ui) {
    errors.push("cpf5r1 fixture: settings_field_tier_honest_ui must be true");
  }
}

if (errors.length) {
  console.error("verify-cpf5-sandbox-r1-macos-ui: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log("verify-cpf5-sandbox-r1-macos-ui: ok");