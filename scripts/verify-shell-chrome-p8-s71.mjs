#!/usr/bin/env node
/**
 * Chrome P8 S71 — Alt+Home onay kutusunu kısayol grubuna taşıma.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P8.md", "utf8");
if (!doc.includes("**S71**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p8-s71: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
if (!versionMatch || Number(versionMatch[1]) !== 39) {
  console.error("verify-shell-chrome-p8-s71: expected persist v39");
  process.exit(1);
}
if (lib.includes("home_shortcut_in_group_stub")) {
  console.error("verify-shell-chrome-p8-s71: home_shortcut_in_group_stub forbidden");
  process.exit(1);
}

const html = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
const groupStart = html.indexOf('id="shell-settings-shortcuts-group"');
const homePos = html.indexOf('id="settings-home-keyboard-shortcut"');
const groupEnd = html.indexOf("</fieldset>", groupStart);
if (groupStart < 0 || homePos < 0 || groupEnd < 0) {
  console.error("verify-shell-chrome-p8-s71: layout markers missing");
  process.exit(1);
}
if (homePos < groupStart || homePos > groupEnd) {
  console.error("verify-shell-chrome-p8-s71: home shortcut must live inside shortcuts fieldset");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P8 S71") || !spec.includes("settings-home-keyboard-shortcut")) {
  console.error("verify-shell-chrome-p8-s71: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s71_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p8-s71: ok");
