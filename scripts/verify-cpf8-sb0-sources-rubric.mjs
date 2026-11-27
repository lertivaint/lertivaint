#!/usr/bin/env node
/** CPF-8 SB-0…SB-4 — page Sources/breakpoint rubric + panel=sources. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-page-sources-100-plan-v1";
const smokeContract = "cpf8-sb-sources-breakpoint-100-v1";
const errors = [];

for (const [file, needles] of [
  [
    path.join(root, "crates/lertiva-core/src/devtools.rs"),
    [
      "cpf8_page_sources_status",
      "CPF8_SOURCES_IN_APP_LEGACY_PERCENT",
      "panel=sources",
      "cpf8_page_sources_rubric",
    ],
  ],
  [
    path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
    ["shell_page_sources_frontend", "sources_competitor_ux_percent"],
  ],
  [
    path.join(root, "apps/explorer-desktop/ui/shell-page-devtools-shortcuts.js"),
    ["__lertivaTryPageSourcesShortcut"],
  ],
  [
    path.join(root, "apps/explorer-desktop/ui/shell-shortcut-dispatch.js"),
    ['lower === "s"', "__lertivaTryPageSourcesShortcut"],
  ],
  [path.join(root, "apps/explorer-desktop/ui/shell-devtools-dock.js"), ["devtools-dock-sources"]],
  [path.join(root, "docs/CPF8_PAGE_SOURCES_100_PLAN.md"), ["cpf8-page-sources-100-plan-v1"]],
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
if (fx.sources_smoke_contract !== smokeContract) {
  errors.push("inspect fixture sources_smoke_contract mismatch");
}
if (!fx.sources_breakpoint_marker) {
  errors.push("inspect fixture sources_breakpoint_marker missing");
}

if (errors.length) {
  console.error("verify-cpf8-sb0-sources-rubric: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-core cpf8_page_sources", { stdio: "inherit", cwd: root });

console.log(`verify-cpf8-sb0-sources-rubric: ok (${contract})`);

execSync("node scripts/verify-cpf8-nw0-network-rubric.mjs", { stdio: "inherit", cwd: root });