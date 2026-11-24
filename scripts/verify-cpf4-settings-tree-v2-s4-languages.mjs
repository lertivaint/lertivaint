#!/usr/bin/env node
/** CPF-4 settings tree S4 — languages (locale + spellcheck). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const stamp = "cpf4-settings-tree-v2-s4-languages";
const wave = "0.0.138-cpf4-settings-tree-v2-s4-languages-7ba5";
const errors = [];
const html = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/index.html"), "utf8");
const js = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"), "utf8");
const mainJs = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/main.js"), "utf8");
const rs = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/shell_settings.rs"),
  "utf8",
);

if (!html.includes(`data-cpf4-settings-tree-v2-s4="${stamp}"`)) {
  errors.push("index.html: data-cpf4-settings-tree-v2-s4 marker missing");
}
if (!html.includes(wave)) {
  errors.push(`index.html: shell UI ship wave must be ${wave}`);
}
if (
  !html.includes("settings-ui-language") ||
  !html.match(/id="settings-ui-language"[\s\S]{0,180}chrome-settings-select/)
) {
  errors.push("index.html: languages chrome select missing");
}
for (const id of ["settings-ui-language", "settings-spellcheck"]) {
  if (!html.includes(`id="${id}"`)) {
    errors.push(`index.html: missing #${id}`);
  }
}
if (!js.includes("initChromeSettingsLanguagesDepth")) {
  errors.push("shell-chrome.js: languages init missing");
}
if (!mainJs.includes("ui_locale_preference") || !mainJs.includes("spellcheck_enabled")) {
  errors.push("main.js: language settings not wired to shell_update_settings");
}
if (!rs.includes("sync_language_prefs_process_env") || !rs.includes("UiLocalePreference")) {
  errors.push("shell_settings.rs: language prefs missing");
}

if (errors.length) {
  console.error("verify-cpf4-settings-tree-v2-s4-languages: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log(`verify-cpf4-settings-tree-v2-s4-languages: ok (${stamp})`);