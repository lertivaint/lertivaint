#!/usr/bin/env node
/** SC-0 — kabuk WebView inspector ≠ sayfa DevTools (%35–45 → %100). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-sc-shell-dev-console-100-v1";
const errors = [];

for (const [file, needles] of [
  [
    path.join(root, "crates/lertiva-core/src/devtools.rs"),
    [
      "CPF8_SHELL_DEV_CONSOLE_PLAN_CONTRACT",
      "cpf8_shell_dev_console_in_app_percent",
      "CPF8_SHELL_DEV_CONSOLE_LEGACY_PERCENT",
    ],
  ],
  [
    path.join(root, "apps/explorer-desktop/ui/shell-dev-console-routing.js"),
    [contract, "__lertivaOpenFluidityPageDevTools", "shell-fluidity-diag-page-devtools"],
  ],
  [path.join(root, "apps/explorer-desktop/ui/index.html"), ["shell-fluidity-diag-shell-inspector", "shell-fluidity-diag-page-devtools"]],
  [path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"), ["CPF-8 Shell dev console"]],
  [path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"), ["cpf8DevToolsShellDevConsoleLine", "sc0=1"]],
]) {
  const text = fs.readFileSync(file, "utf8");
  for (const needle of needles) {
    if (!text.includes(needle)) errors.push(`${path.basename(file)}: missing ${needle}`);
  }
}

const fx = fs.readFileSync(
  path.join(root, "testdata/devtools/cpf8-inspect-fixture.json"),
  "utf8",
);
if (!fx.includes(contract)) {
  errors.push(`cpf8-inspect-fixture.json: missing ${contract}`);
}

if (!fs.existsSync(path.join(root, "docs/CPF8_SHELL_DEV_CONSOLE_100_PLAN.md"))) {
  errors.push("CPF8_SHELL_DEV_CONSOLE_100_PLAN.md missing");
}

if (errors.length) {
  console.error("verify-cpf8-sc0-shell-dev-console: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-core cpf8_shell_dev_console", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf8-sc0-shell-dev-console: ok (${contract})`);