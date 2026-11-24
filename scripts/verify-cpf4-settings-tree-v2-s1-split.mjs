#!/usr/bin/env node
/** CPF-4 settings tree S1 — split search, startup, privacy production, premium cards. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const stamp = "cpf4-settings-tree-v2-s1";
const errors = [];
const html = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/index.html"), "utf8");

if (!html.includes(`data-cpf4-settings-tree-v2-s1="${stamp}"`) && !html.includes("data-cpf4-settings-tree-v2-s1")) {
  errors.push("index.html: data-cpf4-settings-tree-v2-s1 markers missing");
}
if (html.includes("shell-settings-tree-v2-jump-search-interim")) {
  errors.push("index.html: search-engine still uses S0 interim jump");
}
if (html.includes('data-chrome-settings-card="startup"') && html.includes("shell-settings-profile-group")) {
  const profileBlock = html.match(
    /id="shell-settings-profile-group"[\s\S]*?<\/fieldset>/,
  )?.[0];
  if (profileBlock?.includes("settings-startup-mode")) {
    errors.push("index.html: startup controls still inside profile group");
  }
}
const appearanceBlock = html.match(
  /id="shell-settings-appearance-group"[\s\S]*?<\/fieldset>/,
)?.[0];
if (appearanceBlock?.includes("settings-search-engine")) {
  errors.push("index.html: search engine still inside appearance group");
}
const engineBlock = html.match(/id="shell-settings-engine-group"[\s\S]*?<\/fieldset>/)?.[0];
if (engineBlock?.includes("settings-production-sandbox")) {
  errors.push("index.html: production sandbox toggle still in engine group");
}
const privacyBlock = html.match(/id="shell-settings-privacy-group"[\s\S]*?<\/fieldset>/)?.[0];
if (!privacyBlock?.includes("settings-production-sandbox")) {
  errors.push("index.html: production sandbox toggle must be in privacy group");
}
for (const id of ["settings-search-engine", "settings-startup-mode", "settings-production-sandbox"]) {
  if (!html.includes(id)) {
    errors.push(`index.html: missing ${id}`);
  }
}

if (errors.length) {
  console.error("verify-cpf4-settings-tree-v2-s1-split: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log(`verify-cpf4-settings-tree-v2-s1-split: ok (${stamp})`);