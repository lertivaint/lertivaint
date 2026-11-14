#!/usr/bin/env node
/**
 * Chrome P2 S23 — ana sayfa düğmesi.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P2.md", "utf8");
if (!doc.includes("**S23**") || !doc.includes("persist v15")) {
  console.error("verify-shell-chrome-p2-s23: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
const persistVersion = versionMatch ? Number(versionMatch[1]) : 0;
if (persistVersion < 15) {
  console.error("verify-shell-chrome-p2-s23: expected persist >= v15");
  process.exit(1);
}
if (lib.includes("home_button_stub")) {
  console.error("verify-shell-chrome-p2-s23: home_button_stub forbidden");
  process.exit(1);
}
if (!lib.includes("navigate_home_active")) {
  console.error("verify-shell-chrome-p2-s23: navigate_home_active missing");
  process.exit(1);
}

const settings = readFileSync("crates/lertiva-shell/src/shell_settings.rs", "utf8");
if (!settings.includes("show_home_button")) {
  console.error("verify-shell-chrome-p2-s23: missing show_home_button");
  process.exit(1);
}

const ui = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
if (!ui.includes("nav-home") || !ui.includes("settings-show-home-button")) {
  console.error("verify-shell-chrome-p2-s23: UI missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("shell_navigate_home")) {
  console.error("verify-shell-chrome-p2-s23: tauri command missing");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s23_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p2-s23: ok");
