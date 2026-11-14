#!/usr/bin/env node
/**
 * Chrome P5 S49 — Ctrl++/−/0 yakınlaştırma kısayolu ayarı.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P5.md", "utf8");
if (!doc.includes("**S49**") || !doc.includes("persist v38")) {
  console.error("verify-shell-chrome-p5-s49: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
const persistVersion = versionMatch ? Number(versionMatch[1]) : 0;
if (persistVersion < 38) {
  console.error("verify-shell-chrome-p5-s49: expected persist >= v38");
  process.exit(1);
}
if (lib.includes("zoom_keyboard_shortcut_stub")) {
  console.error("verify-shell-chrome-p5-s49: zoom_keyboard_shortcut_stub forbidden");
  process.exit(1);
}

const settings = readFileSync("crates/lertiva-shell/src/shell_settings.rs", "utf8");
if (!settings.includes("zoom_keyboard_shortcut")) {
  console.error("verify-shell-chrome-p5-s49: missing zoom_keyboard_shortcut");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (
  !chrome.includes("zoom_keyboard_shortcut") ||
  !chrome.includes('ev.key === "="') ||
  !chrome.includes('ev.key === "-"') ||
  !chrome.includes('ev.key === "0"')
) {
  console.error("verify-shell-chrome-p5-s49: zoom shortcut gate missing");
  process.exit(1);
}

const ui = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
if (!ui.includes("settings-zoom-shortcut")) {
  console.error("verify-shell-chrome-p5-s49: settings UI missing");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s49_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p5-s49: ok");
