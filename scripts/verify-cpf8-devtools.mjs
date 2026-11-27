#!/usr/bin/env node
/** CPF-8 — DevTools opt-in + C11/B11 zinciri. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const mainJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/main.js"),
  "utf8",
);
const devtoolsRs = fs.readFileSync(
  path.join(root, "crates/lertiva-core/src/devtools.rs"),
  "utf8",
);

if (!lib.includes('SHELL_DEVTOOLS_CPF8_CONTRACT: &str = "cpf8-devtools-v1"')) {
  errors.push("lib.rs: SHELL_DEVTOOLS_CPF8_CONTRACT missing");
}
if (!lib.includes("shell_devtools_parity_status")) {
  errors.push("lib.rs: shell_devtools_parity_status command missing");
}

if (!mainJs.includes('CPF8_DEVTOOLS_CONTRACT = "cpf8-devtools-v1"')) {
  errors.push("main.js: CPF8_DEVTOOLS_CONTRACT missing");
}
if (!mainJs.includes("shell_devtools_parity_status")) {
  errors.push("main.js: bootstrap devtools parity missing");
}
for (const needle of ["initDevToolsSettings", "devtools_health_check", "set_devtools_user_enabled"]) {
  if (!mainJs.includes(needle)) {
    errors.push(`main.js: missing ${needle}`);
  }
}

for (const needle of [
  "cpf8_inspect_fixture",
  "cpf8_defaults_secure_when_off",
  "page_inspector_frontend_view",
]) {
  if (!devtoolsRs.includes(needle)) {
    errors.push(`devtools.rs: missing ${needle}`);
  }
}

const fixture = path.join(root, "testdata/devtools/cpf8-inspect-fixture.json");
if (!fs.existsSync(fixture)) {
  errors.push("testdata/devtools/cpf8-inspect-fixture.json missing");
}

const doc = path.join(root, "docs/DEVTOOLS_COMPETITOR_PARITY.md");
if (!fs.existsSync(doc)) {
  errors.push("DEVTOOLS_COMPETITOR_PARITY.md missing");
} else if (!fs.readFileSync(doc, "utf8").includes("CPF-8")) {
  errors.push("DEVTOOLS_COMPETITOR_PARITY.md: CPF-8 note missing");
}

if (errors.length) {
  console.error("verify-cpf8-devtools: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-cpf8-devtools-field-100-plan.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf8-devtools-r0-baseline.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf8-devtools-r1-macos-ui.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf8-devtools-dt2-b11-production-gate.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf8-devtools-r2-b11-field.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf8-devtools-dt3-e11-production-gate.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf8-devtools-r3-e11-field.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf8-devtools-dt4-c11-production-gate.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf8-devtools-r4-c11-field.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf8-devtools-dt5-production-gate.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf8-devtools-r5-production-gate-field.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf8-devtools-r6-program-signoff.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf8-devtools-dt6-field-100-signoff.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-c11-devtools-competitor.mjs", { stdio: "inherit", cwd: root });
execSync("node scripts/verify-cpf8-devtools-dt1-chain.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf8-dt7-p0-shell-page-labels.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf8-dt8-application-privacy-panels.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf8-dt9-pml-ceiling-100.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf8-dt10-lertiva-only-overlays.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf8-dt11-recorder-cdp.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf8-dt12-chrome-surpass-signoff.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf8-dt13-surpass-field-mac.mjs", {
  stdio: "inherit",
  cwd: root,
});
console.log("verify-cpf8-devtools: ok");