#!/usr/bin/env node
/**
 * Chrome P1 S16 — kabuk ayarları kapısı.
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const paths = [
  "docs/SHELL_CHROME_P1.md",
  "crates/lertiva-shell/src/shell_settings.rs",
  "scripts/verify-shell-chrome-p1-s16.mjs",
];

for (const path of paths) {
  if (!existsSync(path)) {
    console.error(`verify-shell-chrome-p1-s16: missing ${path}`);
    process.exit(1);
  }
}

const doc = readFileSync("docs/SHELL_CHROME_P1.md", "utf8");
if (!doc.includes("**S16**") || !doc.includes("persist v10")) {
  console.error("verify-shell-chrome-p1-s16: SHELL_CHROME_P1.md incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const persistMatch = lib.match(/PERSIST_VERSION: u32 = (\d+)/);
if (!persistMatch || Number(persistMatch[1]) < 10) {
  console.error("verify-shell-chrome-p1-s16: expected persist >= v10");
  process.exit(1);
}
if (lib.includes("shell_settings_stub")) {
  console.error("verify-shell-chrome-p1-s16: shell_settings_stub forbidden");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("shell_update_settings")) {
  console.error("verify-shell-chrome-p1-s16: missing shell_update_settings");
  process.exit(1);
}

const ui = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
if (!ui.includes("shell-settings-panel") || !ui.includes("shell-settings-toggle")) {
  console.error("verify-shell-chrome-p1-s16: settings panel UI missing");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s16_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p1-s16: ok");
