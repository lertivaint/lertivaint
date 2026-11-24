#!/usr/bin/env node
/** CPF-4 settings tree S2 — privacy depth (cookies, tracking, clear data). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const stamp = "cpf4-settings-tree-v2-s2-privacy";
const errors = [];
const html = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/index.html"), "utf8");
const js = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"), "utf8");
const mainJs = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/main.js"), "utf8");
const rs = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/shell_settings.rs"),
  "utf8",
);

if (!html.includes(`data-cpf4-settings-tree-v2-s2="${stamp}"`)) {
  errors.push("index.html: data-cpf4-settings-tree-v2-s2 marker missing");
}
for (const id of [
  "settings-third-party-cookies-policy",
  "settings-send-do-not-track",
  "settings-clear-cookies-on-exit",
  "shell-settings-clear-browsing-data",
]) {
  if (!html.includes(`id="${id}"`)) {
    errors.push(`index.html: missing #${id}`);
  }
}
const privacyBlock = html.match(/id="shell-settings-privacy-group"[\s\S]*?<\/fieldset>/)?.[0];
if (!privacyBlock?.includes("data-chrome-settings-card=\"privacy-cookies\"")) {
  errors.push("index.html: privacy-cookies card missing");
}
if (!privacyBlock?.includes("data-chrome-settings-card=\"privacy-tracking\"")) {
  errors.push("index.html: privacy-tracking card missing");
}
if (!privacyBlock?.includes("data-chrome-settings-card=\"privacy-clear-data\"")) {
  errors.push("index.html: privacy-clear-data card missing");
}
if (!js.includes("initChromeSettingsPrivacyDepth") || !js.includes("CHROME_SETTINGS_PRIVACY_DEPTH_STAMP")) {
  errors.push("shell-chrome.js: privacy depth init missing");
}
if (!mainJs.includes("third_party_cookies_policy") || !mainJs.includes("send_do_not_track")) {
  errors.push("main.js: privacy settings not wired to shell_update_settings");
}
if (!rs.includes("ThirdPartyCookiesPolicy") || !rs.includes("sync_privacy_prefs_process_env")) {
  errors.push("shell_settings.rs: privacy S2 fields or env sync missing");
}

if (errors.length) {
  console.error("verify-cpf4-settings-tree-v2-s2-privacy: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log(`verify-cpf4-settings-tree-v2-s2-privacy: ok (${stamp})`);