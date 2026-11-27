#!/usr/bin/env node
/** DT-7 P0 — kabuk vs sayfa DevTools etiketleri + port kapalı yönlendirme. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-dt7-p0-shell-page-labels-v1";
const errors = [];

const ui = path.join(root, "apps/explorer-desktop/ui");
const checks = [
  [path.join(ui, "shell-devtools-entry-hints.js"), [contract, "__lertivaNotifyPageDevToolsDisabled"]],
  [path.join(ui, "main.js"), ["initDevToolsEntryHints", "shell-devtools-entry-hints.js"]],
  [path.join(ui, "shell-page-devtools-shortcuts.js"), ["notifyPageDevToolsDisabledIfNeeded"]],
  [path.join(ui, "index.html"), ["devtools-surface-badge-page", "shell-fluidity-diag-shell-inspector"]],
  [path.join(ui, "locales/tr.ftl"), ["devtools-open-page-disabled-settings"]],
  [path.join(ui, "locales/en.ftl"), ["devtools-open-page-disabled-settings"]],
  [
    path.join(root, "crates/lertiva-core/src/devtools.rs"),
    ["CPF8_DT7_P0_SHELL_PAGE_LABELS_CONTRACT", "cpf8_shell_webview_inspector_labeled_ready"],
  ],
  [path.join(root, "docs/CPF8_DEVTOOLS_CHROME_SURPASS_ROADMAP.md"), ["cpf8-dt7-p0-shell-page-labels-v1"]],
];

for (const [file, needles] of checks) {
  const text = fs.readFileSync(file, "utf8");
  for (const needle of needles) {
    if (!text.includes(needle)) errors.push(`${path.relative(root, file)}: missing ${needle}`);
  }
}

if (errors.length) {
  console.error("verify-cpf8-dt7-p0-shell-page-labels: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-core cpf8_shell_webview_inspector_labeled", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf8-dt7-p0-shell-page-labels: ok (${contract})`);