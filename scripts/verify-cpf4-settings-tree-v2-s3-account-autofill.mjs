#!/usr/bin/env node
/** CPF-4 settings tree S3 — account + autofill surfaces. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const stamp = "cpf4-settings-tree-v2-s3-account-autofill";
const errors = [];
const html = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/index.html"), "utf8");
const js = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"), "utf8");
const mainJs = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/main.js"), "utf8");
const rs = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/shell_settings.rs"),
  "utf8",
);

if (!html.includes(`data-cpf4-settings-tree-v2-s3="${stamp}"`)) {
  errors.push("index.html: data-cpf4-settings-tree-v2-s3 marker missing");
}
if (html.includes("shell-settings-tree-v2-jump-sync-interim")) {
  errors.push("index.html: account still uses S0 sync interim jump");
}
if (html.includes("shell-settings-tree-v2-jump-autofill-interim")) {
  errors.push("index.html: autofill still uses S0 interim jump");
}
for (const id of [
  "settings-account-active-profile",
  "shell-settings-open-vitrin",
  "settings-autofill-enabled",
  "settings-offer-save-passwords",
  "settings-autofill-addresses",
  "settings-autofill-payment-methods",
]) {
  if (!html.includes(`id="${id}"`)) {
    errors.push(`index.html: missing #${id}`);
  }
}
if (!js.includes("initChromeSettingsAccountAutofillDepth")) {
  errors.push("shell-chrome.js: account/autofill init missing");
}
if (!mainJs.includes("autofill_enabled") || !mainJs.includes("offer_to_save_passwords")) {
  errors.push("main.js: autofill settings not wired to shell_update_settings");
}
if (!rs.includes("sync_autofill_prefs_process_env")) {
  errors.push("shell_settings.rs: autofill env sync missing");
}

if (errors.length) {
  console.error("verify-cpf4-settings-tree-v2-s3-account-autofill: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log(`verify-cpf4-settings-tree-v2-s3-account-autofill: ok (${stamp})`);