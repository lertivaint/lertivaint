#!/usr/bin/env node
/** CPF-8 NW-0…NW-4 — page Network rubric + panel=network. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-page-network-100-plan-v1";
const smokeContract = "cpf8-nw-page-network-100-v1";
const errors = [];

for (const [file, needles] of [
  [
    path.join(root, "crates/lertiva-core/src/devtools.rs"),
    [
      "cpf8_page_network_status",
      "CPF8_NETWORK_IN_APP_LEGACY_PERCENT",
      "panel=network",
      "cpf8_page_network_rubric",
    ],
  ],
  [
    path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
    ["shell_page_network_frontend", "network_competitor_ux_percent"],
  ],
  [
    path.join(root, "apps/explorer-desktop/ui/shell-page-devtools-shortcuts.js"),
    ["__lertivaTryPageNetworkShortcut"],
  ],
  [
    path.join(root, "apps/explorer-desktop/ui/shell-shortcut-dispatch.js"),
    ['lower === "n"', "__lertivaTryPageNetworkShortcut"],
  ],
  [path.join(root, "apps/explorer-desktop/ui/shell-devtools-dock.js"), ["devtools-dock-network"]],
  [path.join(root, "docs/CPF8_PAGE_NETWORK_100_PLAN.md"), ["cpf8-page-network-100-plan-v1"]],
]) {
  const text = fs.readFileSync(file, "utf8");
  for (const needle of needles) {
    if (!text.includes(needle)) {
      errors.push(`${path.basename(file)}: missing ${needle}`);
    }
  }
}

const fx = JSON.parse(
  fs.readFileSync(path.join(root, "testdata/devtools/cpf8-inspect-fixture.json"), "utf8"),
);
if (fx.network_smoke_contract !== smokeContract) {
  errors.push("inspect fixture network_smoke_contract mismatch");
}
if (!fx.network_fetch_marker) {
  errors.push("inspect fixture network_fetch_marker missing");
}

if (errors.length) {
  console.error("verify-cpf8-nw0-network-rubric: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-core cpf8_page_network", { stdio: "inherit", cwd: root });

console.log(`verify-cpf8-nw0-network-rubric: ok (${contract})`);

execSync("node scripts/verify-cpf8-pml0-partial-rubric.mjs", { stdio: "inherit", cwd: root });