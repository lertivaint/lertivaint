#!/usr/bin/env node
/** ADR-470 F2 — NTP arama kabuk çözümleyicisi (sabit bing.com yok). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const ntp = path.join(root, "apps/explorer-desktop/ui/ntp-start.js");
const main = path.join(root, "apps/explorer-desktop/ui/main.js");
const tauri = path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs");

for (const p of [ntp, main, tauri]) {
  if (!fs.existsSync(p)) errors.push(`missing ${p}`);
}

const ntpSrc = fs.readFileSync(ntp, "utf8");
const mainSrc = fs.readFileSync(main, "utf8");
const tauriSrc = fs.readFileSync(tauri, "utf8");

if (ntpSrc.includes("bing.com/search")) {
  errors.push("ntp-start.js: hardcoded Bing search URL");
}
if (!ntpSrc.includes("lertivaint-navigate-raw")) {
  errors.push("ntp-start.js: must post lertivaint-navigate-raw");
}
if (!mainSrc.includes("shell_resolve_omnibox_input")) {
  errors.push("main.js: must invoke shell_resolve_omnibox_input");
}
if (!tauriSrc.includes("fn shell_resolve_omnibox_input")) {
  errors.push("lib.rs: shell_resolve_omnibox_input command missing");
}

if (errors.length) {
  console.error(errors.join("\n"));
  process.exit(1);
}

execSync("cargo test -p lertiva-shell search_provider --quiet", {
  cwd: root,
  stdio: "inherit",
});

console.log("verify-search-provider-surface-parity: ok");