#!/usr/bin/env node
/**
 * Chrome P2 S21 — varsayılan zoom.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P2.md", "utf8");
if (!doc.includes("**S21**") || !doc.includes("persist v13")) {
  console.error("verify-shell-chrome-p2-s21: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const persistMatch = lib.match(/PERSIST_VERSION: u32 = (\d+)/);
if (!persistMatch || Number(persistMatch[1]) < 13) {
  console.error("verify-shell-chrome-p2-s21: expected persist >= v13");
  process.exit(1);
}
if (lib.includes("default_zoom_stub")) {
  console.error("verify-shell-chrome-p2-s21: default_zoom_stub forbidden");
  process.exit(1);
}

const settings = readFileSync("crates/lertiva-shell/src/shell_settings.rs", "utf8");
if (!settings.includes("default_zoom_factor")) {
  console.error("verify-shell-chrome-p2-s21: missing default_zoom_factor");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s21_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p2-s21: ok");
