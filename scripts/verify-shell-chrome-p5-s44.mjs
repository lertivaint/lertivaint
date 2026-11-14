#!/usr/bin/env node
/**
 * Chrome P5 S44 — Ctrl+F sayfada bul kısayolu ayarı.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P5.md", "utf8");
if (!doc.includes("**S44**") || !doc.includes("persist v33")) {
  console.error("verify-shell-chrome-p5-s44: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
const persistVersion = versionMatch ? Number(versionMatch[1]) : 0;
if (persistVersion < 33) {
  console.error("verify-shell-chrome-p5-s44: expected persist >= v33");
  process.exit(1);
}
if (lib.includes("find_in_page_keyboard_shortcut_stub")) {
  console.error("verify-shell-chrome-p5-s44: find_in_page_keyboard_shortcut_stub forbidden");
  process.exit(1);
}

const settings = readFileSync("crates/lertiva-shell/src/shell_settings.rs", "utf8");
if (!settings.includes("find_in_page_keyboard_shortcut")) {
  console.error("verify-shell-chrome-p5-s44: missing find_in_page_keyboard_shortcut");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (
  !chrome.includes("find_in_page_keyboard_shortcut") ||
  !chrome.includes('ev.key.toLowerCase() === "f"')
) {
  console.error("verify-shell-chrome-p5-s44: Ctrl+F gate missing");
  process.exit(1);
}

const ui = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
if (!ui.includes("settings-find-in-page-shortcut")) {
  console.error("verify-shell-chrome-p5-s44: settings UI missing");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s44_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p5-s44: ok");
