#!/usr/bin/env node
/**
 * Chrome P2 S25 — indirmede kayıt yeri sor.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P2.md", "utf8");
if (!doc.includes("**S25**") || !doc.includes("persist v17")) {
  console.error("verify-shell-chrome-p2-s25: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
const persistVersion = versionMatch ? Number(versionMatch[1]) : 0;
if (persistVersion < 17) {
  console.error("verify-shell-chrome-p2-s25: expected persist >= v17");
  process.exit(1);
}
if (lib.includes("ask_where_stub")) {
  console.error("verify-shell-chrome-p2-s25: ask_where_stub forbidden");
  process.exit(1);
}
if (!lib.includes("plan_download_path") || !lib.includes("DownloadDestinationRequired")) {
  console.error("verify-shell-chrome-p2-s25: download path planning missing");
  process.exit(1);
}

const settings = readFileSync("crates/lertiva-shell/src/shell_settings.rs", "utf8");
if (!settings.includes("ask_where_to_save_each_time")) {
  console.error("verify-shell-chrome-p2-s25: missing ask_where_to_save_each_time");
  process.exit(1);
}

const ui = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
if (!ui.includes("settings-ask-where-save")) {
  console.error("verify-shell-chrome-p2-s25: settings UI missing");
  process.exit(1);
}

const tauri = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!tauri.includes("destination_path")) {
  console.error("verify-shell-chrome-p2-s25: tauri destination_path missing");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s25_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p2-s25: ok");
