#!/usr/bin/env node
/**
 * Chrome P1 S18 — startup (oturum vs ana sayfa).
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P1.md", "utf8");
if (!doc.includes("**S18**") || !doc.includes("persist v12")) {
  console.error("verify-shell-chrome-p1-s18: SHELL_CHROME_P1.md incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const persistMatch = lib.match(/PERSIST_VERSION: u32 = (\d+)/);
if (!persistMatch || Number(persistMatch[1]) < 12) {
  console.error("verify-shell-chrome-p1-s18: expected persist >= v12");
  process.exit(1);
}
if (!lib.includes("apply_startup_policy")) {
  console.error("verify-shell-chrome-p1-s18: missing apply_startup_policy");
  process.exit(1);
}
if (lib.includes("startup_mode_stub")) {
  console.error("verify-shell-chrome-p1-s18: startup_mode_stub forbidden");
  process.exit(1);
}

const settings = readFileSync("crates/lertiva-shell/src/shell_settings.rs", "utf8");
if (!settings.includes("ShellStartupMode")) {
  console.error("verify-shell-chrome-p1-s18: missing ShellStartupMode");
  process.exit(1);
}

const ui = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
if (!ui.includes("settings-startup-mode")) {
  console.error("verify-shell-chrome-p1-s18: startup UI missing");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s18_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p1-s18: ok");
