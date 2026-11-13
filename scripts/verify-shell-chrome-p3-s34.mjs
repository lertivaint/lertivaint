#!/usr/bin/env node
/**
 * Chrome P3 S34 — başarısız indirmeleri raftan temizle.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P3.md", "utf8");
if (!doc.includes("**S34**") || !doc.includes("persist v25")) {
  console.error("verify-shell-chrome-p3-s34: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
const persistVersion = versionMatch ? Number(versionMatch[1]) : 0;
if (persistVersion < 25) {
  console.error("verify-shell-chrome-p3-s34: expected persist >= v25");
  process.exit(1);
}
if (lib.includes("clear_failed_downloads_stub")) {
  console.error("verify-shell-chrome-p3-s34: clear_failed_downloads_stub forbidden");
  process.exit(1);
}
if (!lib.includes("clear_failed_downloads")) {
  console.error("verify-shell-chrome-p3-s34: clear_failed_downloads missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("shell_clear_failed_downloads")) {
  console.error("verify-shell-chrome-p3-s34: tauri clear failed missing");
  process.exit(1);
}

const ui = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
if (!ui.includes("download-clear-failed")) {
  console.error("verify-shell-chrome-p3-s34: clear failed UI missing");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s34_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p3-s34: ok");
