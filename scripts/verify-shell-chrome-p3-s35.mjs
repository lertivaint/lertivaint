#!/usr/bin/env node
/**
 * Chrome P3 S35 — Ctrl+Shift+E site izinleri kısayolu.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P3.md", "utf8");
if (!doc.includes("**S35**") || !doc.includes("persist v26")) {
  console.error("verify-shell-chrome-p3-s35: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
const persistVersion = versionMatch ? Number(versionMatch[1]) : 0;
if (persistVersion < 26) {
  console.error("verify-shell-chrome-p3-s35: expected persist >= v26");
  process.exit(1);
}
if (lib.includes("site_permissions_keyboard_shortcut_stub")) {
  console.error("verify-shell-chrome-p3-s35: site_permissions_keyboard_shortcut_stub forbidden");
  process.exit(1);
}

const settings = readFileSync("crates/lertiva-shell/src/shell_settings.rs", "utf8");
if (!settings.includes("site_permissions_keyboard_shortcut")) {
  console.error("verify-shell-chrome-p3-s35: missing site_permissions_keyboard_shortcut");
  process.exit(1);
}

const main = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
if (
  !main.includes("chromeSitePermissionsKeyboardShortcutEnabled") ||
  !main.includes('shift && ev.key.toLowerCase() === "e"')
) {
  console.error("verify-shell-chrome-p3-s35: Ctrl+Shift+E wiring missing");
  process.exit(1);
}

const ui = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
if (!ui.includes("settings-site-permissions-keyboard-shortcut")) {
  console.error("verify-shell-chrome-p3-s35: settings UI missing");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s35_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p3-s35: ok");
