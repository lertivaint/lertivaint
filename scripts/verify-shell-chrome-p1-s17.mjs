#!/usr/bin/env node
/**
 * Chrome P1 S17 — varsayılan indirme dizini.
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P1.md", "utf8");
if (!doc.includes("**S17**") || !doc.includes("persist v11")) {
  console.error("verify-shell-chrome-p1-s17: SHELL_CHROME_P1.md incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const persistMatch = lib.match(/PERSIST_VERSION: u32 = (\d+)/);
if (!persistMatch || Number(persistMatch[1]) < 11) {
  console.error("verify-shell-chrome-p1-s17: expected persist >= v11");
  process.exit(1);
}
if (!lib.includes("resolve_download_directory")) {
  console.error("verify-shell-chrome-p1-s17: missing resolve_download_directory");
  process.exit(1);
}
if (lib.includes("download_directory_stub")) {
  console.error("verify-shell-chrome-p1-s17: download_directory_stub forbidden");
  process.exit(1);
}

const settings = readFileSync("crates/lertiva-shell/src/shell_settings.rs", "utf8");
if (!settings.includes("download_directory")) {
  console.error("verify-shell-chrome-p1-s17: shell_settings missing field");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (
  !tauri.includes("resolve_download_directory") &&
  !tauri.includes("plan_download_path")
) {
  console.error(
    "verify-shell-chrome-p1-s17: Tauri must use resolve_download_directory or plan_download_path",
  );
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s17_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p1-s17: ok");
