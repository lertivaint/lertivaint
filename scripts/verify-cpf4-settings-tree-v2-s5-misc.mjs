#!/usr/bin/env node
/** CPF-4 settings tree S5 — performans, varsayılan tarayıcı, sıfırla, hakkında. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const stamp = "cpf4-settings-tree-v2-s5-misc";
const wave = "0.0.136-cpf4-settings-tree-v2-s5-misc-7ba5";
const errors = [];
const html = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/index.html"), "utf8");
const js = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"), "utf8");
const mainJs = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/main.js"), "utf8");
const rs = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/shell_settings.rs"),
  "utf8",
);
const tauriRs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);

if (!html.includes(`data-cpf4-settings-tree-v2-s5="${stamp}"`)) {
  errors.push("index.html: data-cpf4-settings-tree-v2-s5 marker missing");
}
if (!html.includes(wave)) {
  errors.push(`index.html: shell UI ship wave must be ${wave}`);
}
for (const id of [
  "shell-settings-open-default-browser",
  "settings-memory-saver",
  "settings-preload-pages",
  "shell-settings-reset-to-defaults",
  "settings-about-version",
  "shell-settings-about-check-updates",
]) {
  if (!html.includes(`id="${id}"`)) {
    errors.push(`index.html: missing #${id}`);
  }
}
if (html.includes("shell-settings-tree-v2-placeholder-body") && html.includes('data-cpf4-settings-tree-v2-s5="cpf4-settings-tree-v2-s5-misc"')) {
  const perf = html.match(/shell-settings-performance-group[\s\S]{0,1200}/);
  if (perf && perf[0].includes("shell-settings-tree-v2-placeholder-body")) {
    errors.push("index.html: performance still uses S0 placeholder");
  }
}
if (!js.includes("initChromeSettingsTreeS5Misc")) {
  errors.push("shell-chrome.js: S5 misc init missing");
}
if (!js.includes("refreshSettingsAboutSurfaces")) {
  errors.push("shell-chrome.js: about refresh missing");
}
if (!mainJs.includes("memory_saver_enabled") || !mainJs.includes("preload_pages_enabled")) {
  errors.push("main.js: performance settings not wired to shell_update_settings");
}
if (!rs.includes("sync_performance_prefs_process_env")) {
  errors.push("shell_settings.rs: performance env sync missing");
}
if (!tauriRs.includes("shell_open_default_browser_settings") || !tauriRs.includes("shell_reset_shell_settings")) {
  errors.push("lib.rs: S5 IPC commands missing");
}

if (errors.length) {
  console.error("verify-cpf4-settings-tree-v2-s5-misc: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log(`verify-cpf4-settings-tree-v2-s5-misc: ok (${stamp})`);