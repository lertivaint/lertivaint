#!/usr/bin/env node
/**
 * Chrome P4 S37 — bekleyen indirmeleri raftan temizle.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P4.md", "utf8");
if (!doc.includes("**S37**") || !doc.includes("persist v27")) {
  console.error("verify-shell-chrome-p4-s37: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
const persistVersion = versionMatch ? Number(versionMatch[1]) : 0;
if (persistVersion < 27) {
  console.error("verify-shell-chrome-p4-s37: expected persist >= v27");
  process.exit(1);
}
if (lib.includes("clear_pending_downloads_stub")) {
  console.error("verify-shell-chrome-p4-s37: clear_pending_downloads_stub forbidden");
  process.exit(1);
}
if (!lib.includes("clear_pending_downloads")) {
  console.error("verify-shell-chrome-p4-s37: clear_pending_downloads missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("shell_clear_pending_downloads")) {
  console.error("verify-shell-chrome-p4-s37: tauri clear pending missing");
  process.exit(1);
}

const ui = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
if (!ui.includes("download-clear-pending")) {
  console.error("verify-shell-chrome-p4-s37: clear pending UI missing");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s37_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p4-s37: ok");
