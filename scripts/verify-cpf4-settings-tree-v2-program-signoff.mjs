#!/usr/bin/env node
/** CPF-4 Chrome settings tree v2 program kapanışı (skeleton + S1…S6). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf4-settings-tree-v2-program-v1";
const wave = "0.0.139-cpf4-settings-tree-v2-program-signoff-7ba5";
const errors = [];

const chain = [
  "verify-cpf4-settings-tree-v2-skeleton.mjs",
  "verify-cpf4-settings-tree-v2-s1-split.mjs",
  "verify-cpf4-settings-tree-v2-s2-privacy.mjs",
  "verify-cpf4-settings-tree-v2-s3-account-autofill.mjs",
  "verify-cpf4-settings-tree-v2-s4-languages.mjs",
  "verify-cpf4-settings-tree-v2-s5-misc.mjs",
  "verify-cpf4-settings-tree-v2-s6-accessibility.mjs",
];

for (const rel of chain) {
  const script = path.join(root, "scripts", rel);
  if (!fs.existsSync(script)) {
    errors.push(`missing scripts/${rel}`);
    continue;
  }
  try {
    execSync(`node ${JSON.stringify(script)}`, { cwd: root, stdio: "pipe" });
  } catch (e) {
    errors.push(`${rel}: ${String(e.stderr ?? e.stdout ?? e.message).trim()}`);
  }
}

const html = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/index.html"), "utf8");
const js = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"), "utf8");
const mainJs = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/main.js"), "utf8");
const libRs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const signoffRs = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/cpf4_settings_tree_v2_signoff.rs"),
  "utf8",
);

if (!html.includes(wave)) {
  errors.push(`index.html: shell UI ship wave must be ${wave}`);
}
const uiQuery = libRs.match(/SHELL_UI_MAIN_CACHE_QUERY:\s*&str\s*=\s*"([^"]+)"/s)?.[1];
if (uiQuery !== wave) {
  errors.push(`lib.rs: SHELL_UI_MAIN_CACHE_QUERY must be ${wave}`);
}
if (!signoffRs.includes(wave)) {
  errors.push("cpf4_settings_tree_v2_signoff.rs: LAST_WAVE out of sync");
}
if (html.includes("shell-settings-tree-v2-placeholder-body")) {
  errors.push("index.html: tree placeholder body must not appear in DOM");
}
if (!js.includes("initChromeSettingsTreeV2ProgramSignoff")) {
  errors.push("shell-chrome.js: program signoff init missing");
}
if (!js.includes(contract)) {
  errors.push("shell-chrome.js: CHROME_SETTINGS_TREE_V2_PROGRAM_STAMP missing");
}
if (
  !mainJs.includes("CHROME_SETTINGS_TREE_V2_PROGRAM_CONTRACT") ||
  !mainJs.includes("shell_cpf4_settings_tree_v2_program_status")
) {
  errors.push("main.js: settings tree v2 program bootstrap missing");
}
if (!libRs.includes("shell_cpf4_settings_tree_v2_program_status")) {
  errors.push("lib.rs: shell_cpf4_settings_tree_v2_program_status command missing");
}

if (errors.length) {
  console.error("verify-cpf4-settings-tree-v2-program-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log(`verify-cpf4-settings-tree-v2-program-signoff: ok (${contract})`);