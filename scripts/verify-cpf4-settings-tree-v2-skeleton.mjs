#!/usr/bin/env node
/** CPF-4 — Chrome settings tree v2 skeleton (nav + placeholder fieldsets). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const stamp = "shell-settings-tree-v2-skeleton-v1";
const errors = [];

const html = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/index.html"), "utf8");
const js = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"), "utf8");

if (!html.includes(`data-cpf4-settings-tree-v2-skeleton="${stamp}"`)) {
  errors.push("index.html: data-cpf4-settings-tree-v2-skeleton marker missing");
}
for (const id of [
  "shell-settings-search-engine-group",
  "shell-settings-startup-group",
  "shell-settings-default-browser-group",
  "shell-settings-performance-group",
  "shell-settings-accessibility-group",
  "shell-settings-account-group",
  "shell-settings-autofill-group",
  "shell-settings-reset-group",
  "shell-settings-about-group",
]) {
  if (!html.includes(id)) {
    errors.push(`index.html: missing ${id}`);
  }
}

if (!js.includes("shell-settings-tree-manifest-v2")) {
  errors.push("shell-chrome.js: CHROME_SETTINGS_TREE_MANIFEST_STAMP v2 missing");
}
if (!js.includes("CHROME_SETTINGS_TREE_V2_SKELETON_STAMP")) {
  errors.push("shell-chrome.js: CHROME_SETTINGS_TREE_V2_SKELETON_STAMP missing");
}
const idsMatch = js.match(/export const CHROME_SETTINGS_TREE_IDS = \[([\s\S]*?)\];/);
const idCount = idsMatch ? (idsMatch[1].match(/"/g)?.length ?? 0) / 2 : 0;
if (idCount < 19) {
  errors.push(`shell-chrome.js: CHROME_SETTINGS_TREE_IDS expected >=19 ids, got ${idCount}`);
}

const navCount = (html.match(/shell-settings-category-btn/g) ?? []).length;
if (navCount < 19) {
  errors.push(`index.html: expected >=19 category nav buttons, got ${navCount}`);
}

if (errors.length) {
  console.error("verify-cpf4-settings-tree-v2-skeleton: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf4_shell_chrome_100_w19_gate --quiet", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf4-settings-tree-v2-skeleton: ok (${stamp})`);