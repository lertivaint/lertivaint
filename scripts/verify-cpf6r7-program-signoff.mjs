#!/usr/bin/env node
/** CPF-6R-7 — CPF-6R-0…4 + CPF-6/C9 web compat program kapanış kapısı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";
import { verifyExplorerShellFixWaveInLib } from "./lib/explorer-shell-fix-wave.mjs";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];
const PROGRAM_WAVE = "0.0.128-cpfshellb2programkapanis-program-signoff";

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const mainJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/main.js"),
  "utf8",
);
const signoffRs = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/cpf6r7_signoff.rs"),
  "utf8",
);

verifyExplorerShellFixWaveInLib(lib, errors);
if (!lib.includes('SHELL_CPF6R7_SIGNOFF_CONTRACT: &str = "cpf6r7-signoff-v1"')) {
  errors.push("lib.rs: SHELL_CPF6R7_SIGNOFF_CONTRACT missing");
}
if (!lib.includes("shell_cpf6r_program_parity_status")) {
  errors.push("lib.rs: shell_cpf6r_program_parity_status missing");
}
for (const field of ["cpf6_web_compat_ready", "c9_web_compat_competitor_ready"]) {
  if (!lib.includes(field)) {
    errors.push(`lib.rs: ShellCpf6rProgramParityStatus missing ${field}`);
  }
}

if (!mainJs.includes('CPF6R7_SIGNOFF_CONTRACT = "cpf6r7-signoff-v1"')) {
  errors.push("main.js: CPF6R7_SIGNOFF_CONTRACT missing");
}
if (!mainJs.includes("shell_cpf6r_program_parity_status")) {
  errors.push("main.js: cpf6r program bootstrap missing");
}
if (!mainJs.includes("dataset.cpf6rProgramReady")) {
  errors.push("main.js: cpf6rProgramReady marker missing");
}
for (const marker of ["dataset.cpf6WebCompatReady", "dataset.c9WebCompatCompetitorReady"]) {
  if (!mainJs.includes(marker)) {
    errors.push(`main.js: missing ${marker}`);
  }
}

if (!signoffRs.includes("cpf6r7_competitor_contract_ready")) {
  errors.push("cpf6r7_signoff.rs: gate missing");
}
if (!signoffRs.includes("CPF6R_PROGRAM_PHASES")) {
  errors.push("cpf6r7_signoff.rs: CPF6R_PROGRAM_PHASES missing");
}
if (!signoffRs.includes("cpf6_web_compat")) {
  errors.push("cpf6r7_signoff.rs: cpf6_web_compat gate missing");
}
if (!signoffRs.includes("c9_web_compat_competitor")) {
  errors.push("cpf6r7_signoff.rs: c9_web_compat_competitor gate missing");
}
if (!signoffRs.includes(PROGRAM_WAVE)) {
  errors.push(`cpf6r7_signoff.rs: CPF6R_PROGRAM_LAST_WAVE must be ${PROGRAM_WAVE}`);
}

const fixture = path.join(root, "testdata/shell/cpf6r7-signoff-fixture.json");
if (!fs.existsSync(fixture)) {
  errors.push("cpf6r7 fixture missing");
} else {
  const fx = JSON.parse(fs.readFileSync(fixture, "utf8"));
  for (const key of ["cpf6_web_compat", "c9_web_compat_competitor"]) {
    if (!fx[key]) errors.push(`cpf6r7-signoff-fixture.json: ${key} must be true`);
  }
}

const e2e = path.join(root, "e2e/cpf6r7-program-signoff.spec.mjs");
if (!fs.existsSync(e2e)) {
  errors.push("cpf6r7 e2e missing");
} else {
  const e2eSrc = fs.readFileSync(e2e, "utf8");
  for (const needle of [
    "cpf6_web_compat_ready",
    "c9_web_compat_competitor_ready",
    PROGRAM_WAVE,
    "data-cpf6-web-compat-ready",
  ]) {
    if (!e2eSrc.includes(needle)) {
      errors.push(`e2e/cpf6r7-program-signoff.spec.mjs: missing ${needle}`);
    }
  }
}

if (!fs.readFileSync(path.join(root, "docs/SHELL_COMPETITOR_PARITY.md"), "utf8").includes("CPF-6R-7")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-6R-7 row missing");
}

for (const script of [
  "verify-cpf6-web-compat.mjs",
  "verify-c9-web-compat-competitor.mjs",
  "verify-cpf6r0-web-compat-catalog.mjs",
  "verify-cpf6r1-golden-smoke.mjs",
  "verify-cpf6r2-breakage-report.mjs",
  "verify-cpf6r3-wpt-subset.mjs",
  "verify-cpf6r4-golden-fifty.mjs",
]) {
  if (!fs.existsSync(path.join(root, `scripts/${script}`))) {
    errors.push(`missing ${script}`);
  }
}

if (errors.length) {
  console.error("verify-cpf6r7-program-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf6r7_", { stdio: "inherit", cwd: root });
execSync("node scripts/verify-cpf6-web-compat.mjs", { stdio: "inherit", cwd: root });

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf6r7-program-signoff: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf6r7-program-signoff.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf6r7-program-signoff: ok");