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
const cpf4r1 = path.join(root, "crates/lertiva-shell/src/cpf4r1_omnibox.rs");
const settingsRs = path.join(root, "crates/lertiva-shell/src/shell_settings.rs");

for (const p of [ntp, main, tauri, cpf4r1, settingsRs]) {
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
const cpf4r1Src = fs.readFileSync(cpf4r1, "utf8");
const settingsSrc = fs.readFileSync(settingsRs, "utf8");
if (!cpf4r1Src.includes("resolve_omnibox_suggestion_url")) {
  errors.push("cpf4r1_omnibox.rs: must use resolve_omnibox_suggestion_url");
}
if (!settingsSrc.includes("default_search_engine_for_release_channel")) {
  errors.push("shell_settings.rs: channel default search engine missing");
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