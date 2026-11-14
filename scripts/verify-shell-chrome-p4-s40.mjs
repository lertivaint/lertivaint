#!/usr/bin/env node
/**
 * Chrome P4 S40 — Ctrl+, kabuk ayarları kısayolu.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P4.md", "utf8");
if (!doc.includes("**S40**") || !doc.includes("persist v30")) {
  console.error("verify-shell-chrome-p4-s40: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
const persistVersion = versionMatch ? Number(versionMatch[1]) : 0;
if (persistVersion < 30) {
  console.error("verify-shell-chrome-p4-s40: expected persist >= v30");
  process.exit(1);
}
if (lib.includes("shell_settings_keyboard_shortcut_stub")) {
  console.error("verify-shell-chrome-p4-s40: shell_settings_keyboard_shortcut_stub forbidden");
  process.exit(1);
}

const settings = readFileSync("crates/lertiva-shell/src/shell_settings.rs", "utf8");
if (!settings.includes("shell_settings_keyboard_shortcut")) {
  console.error("verify-shell-chrome-p4-s40: missing shell_settings_keyboard_shortcut");
  process.exit(1);
}

const main = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
if (
  !main.includes("chromeShellSettingsKeyboardShortcutEnabled") ||
  !main.includes('ev.key === ","')
) {
  console.error("verify-shell-chrome-p4-s40: Ctrl+, wiring missing");
  process.exit(1);
}

const ui = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
if (!ui.includes("settings-shell-settings-keyboard-shortcut")) {
  console.error("verify-shell-chrome-p4-s40: settings UI missing");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s40_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p4-s40: ok");
