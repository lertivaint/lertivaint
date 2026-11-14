#!/usr/bin/env node
/**
 * Chrome P5 S45 — Ctrl+L omnibox kısayolu ayarı.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P5.md", "utf8");
if (!doc.includes("**S45**") || !doc.includes("persist v34")) {
  console.error("verify-shell-chrome-p5-s45: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
const persistVersion = versionMatch ? Number(versionMatch[1]) : 0;
if (persistVersion < 34) {
  console.error("verify-shell-chrome-p5-s45: expected persist >= v34");
  process.exit(1);
}
if (lib.includes("omnibox_keyboard_shortcut_stub")) {
  console.error("verify-shell-chrome-p5-s45: omnibox_keyboard_shortcut_stub forbidden");
  process.exit(1);
}

const settings = readFileSync("crates/lertiva-shell/src/shell_settings.rs", "utf8");
if (!settings.includes("omnibox_keyboard_shortcut")) {
  console.error("verify-shell-chrome-p5-s45: missing omnibox_keyboard_shortcut");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (
  !chrome.includes("omnibox_keyboard_shortcut") ||
  !chrome.includes('ev.key.toLowerCase() === "l"')
) {
  console.error("verify-shell-chrome-p5-s45: Ctrl+L gate missing");
  process.exit(1);
}

const ui = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
if (!ui.includes("settings-omnibox-shortcut")) {
  console.error("verify-shell-chrome-p5-s45: settings UI missing");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s45_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p5-s45: ok");
