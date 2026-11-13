#!/usr/bin/env node
/**
 * Chrome P5 S43 — Ctrl+Shift+J aktif indirme kısayolu ayarı.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P5.md", "utf8");
if (!doc.includes("**S43**") || !doc.includes("persist v32")) {
  console.error("verify-shell-chrome-p5-s43: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
const persistVersion = versionMatch ? Number(versionMatch[1]) : 0;
if (persistVersion < 32) {
  console.error("verify-shell-chrome-p5-s43: expected persist >= v32");
  process.exit(1);
}
if (lib.includes("active_download_keyboard_shortcut_stub")) {
  console.error("verify-shell-chrome-p5-s43: active_download_keyboard_shortcut_stub forbidden");
  process.exit(1);
}

const settings = readFileSync("crates/lertiva-shell/src/shell_settings.rs", "utf8");
if (!settings.includes("active_download_keyboard_shortcut")) {
  console.error("verify-shell-chrome-p5-s43: missing active_download_keyboard_shortcut");
  process.exit(1);
}

const main = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
if (
  !main.includes("chromeActiveDownloadKeyboardShortcutEnabled") ||
  !main.includes('shift && ev.key.toLowerCase() === "j"')
) {
  console.error("verify-shell-chrome-p5-s43: Ctrl+Shift+J gate missing");
  process.exit(1);
}

const ui = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
if (!ui.includes("settings-active-download-shortcut")) {
  console.error("verify-shell-chrome-p5-s43: settings UI missing");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s43_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p5-s43: ok");
