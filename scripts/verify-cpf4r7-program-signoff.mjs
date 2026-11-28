#!/usr/bin/env node
/** CPF-4R-7 — CPF-4R-0…6 + 4.3/4.4 + R5 program kapanış kapısı. */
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
const dailyRs = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/cpf4r0_daily.rs"),
  "utf8",
);
const signoffRs = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/cpf4r7_signoff.rs"),
  "utf8",
);

verifyExplorerShellFixWaveInLib(lib, errors);
if (!lib.includes('SHELL_CPF4R7_SIGNOFF_CONTRACT: &str = "cpf4r7-signoff-v1"')) {
  errors.push("lib.rs: SHELL_CPF4R7_SIGNOFF_CONTRACT missing");
}
if (!lib.includes("shell_cpf4r_program_parity_status")) {
  errors.push("lib.rs: shell_cpf4r_program_parity_status missing");
}
for (const field of [
  "cpf4_3_bookmark_dnd_ready",
  "cpf4_4_download_shelf_ready",
  "real_competitor_r5_ready",
]) {
  if (!lib.includes(field)) {
    errors.push(`lib.rs: ShellCpf4rProgramParityStatus missing ${field}`);
  }
}

if (!mainJs.includes('CPF4R7_SIGNOFF_CONTRACT = "cpf4r7-signoff-v1"')) {
  errors.push("main.js: CPF4R7_SIGNOFF_CONTRACT missing");
}
if (!mainJs.includes("shell_cpf4r_program_parity_status")) {
  errors.push("main.js: shell_cpf4r_program_parity_status bootstrap missing");
}
if (!mainJs.includes("dataset.cpf4rProgramReady")) {
  errors.push("main.js: cpf4rProgramReady marker missing");
}
for (const marker of [
  "dataset.cpf43BookmarkDndReady",
  "dataset.cpf44DownloadShelfReady",
  "dataset.realCompetitorR5Ready",
]) {
  if (!mainJs.includes(marker)) {
    errors.push(`main.js: missing ${marker}`);
  }
}

if (!dailyRs.includes('"multi_window"')) {
  errors.push("cpf4r0_daily.rs: multi_window golden flow missing");
}

if (!signoffRs.includes("cpf4r7_competitor_contract_ready")) {
  errors.push("cpf4r7_signoff.rs: cpf4r7_competitor_contract_ready missing");
}
if (!signoffRs.includes("cpf4_3_bookmark_dnd")) {
  errors.push("cpf4r7_signoff.rs: cpf4_3_bookmark_dnd gate missing");
}
if (!signoffRs.includes("cpf4_4_download_shelf")) {
  errors.push("cpf4r7_signoff.rs: cpf4_4_download_shelf gate missing");
}
if (!signoffRs.includes("real_competitor_r5_checklist")) {
  errors.push("cpf4r7_signoff.rs: real_competitor_r5_checklist gate missing");
}
if (!signoffRs.includes(PROGRAM_WAVE)) {
  errors.push(`cpf4r7_signoff.rs: CPF4R_PROGRAM_LAST_WAVE must be ${PROGRAM_WAVE}`);
}

const fixture = path.join(root, "testdata/shell/cpf4r7-signoff-fixture.json");
if (!fs.existsSync(fixture)) {
  errors.push("testdata/shell/cpf4r7-signoff-fixture.json missing");
} else {
  const fx = JSON.parse(fs.readFileSync(fixture, "utf8"));
  for (const key of [
    "cpf4_3_bookmark_dnd",
    "cpf4_4_download_shelf",
    "real_competitor_r5_checklist",
  ]) {
    if (!fx[key]) {
      errors.push(`cpf4r7-signoff-fixture.json: ${key} must be true`);
    }
  }
}

const e2e = path.join(root, "e2e/cpf4r7-program-signoff.spec.mjs");
if (!fs.existsSync(e2e)) {
  errors.push("e2e/cpf4r7-program-signoff.spec.mjs missing");
} else {
  const e2eSrc = fs.readFileSync(e2e, "utf8");
  for (const needle of [
    "cpf4_3_bookmark_dnd_ready",
    "cpf4_4_download_shelf_ready",
    "real_competitor_r5_ready",
    PROGRAM_WAVE,
    "data-cpf43-bookmark-dnd-ready",
  ]) {
    if (!e2eSrc.includes(needle)) {
      errors.push(`e2e/cpf4r7-program-signoff.spec.mjs: missing ${needle}`);
    }
  }
}

const shellDoc = path.join(root, "docs/SHELL_COMPETITOR_PARITY.md");
if (!fs.readFileSync(shellDoc, "utf8").includes("CPF-4R-7")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-4R-7 row missing");
}

for (const script of [
  "verify-cpf4r0-shell-mac-daily.mjs",
  "verify-cpf4r1-omnibox.mjs",
  "verify-cpf4r2-tabs.mjs",
  "verify-cpf4r3-session.mjs",
  "verify-cpf4r4-profiles.mjs",
  "verify-cpf4r5-ui.mjs",
  "verify-cpf4r6-windows.mjs",
  "verify-cpf4-bookmark-folder-dnd.mjs",
  "verify-cpf4-download-shelf.mjs",
  "verify-real-competitor-ux.mjs",
]) {
  const p = path.join(root, "scripts", script);
  if (!fs.existsSync(p)) {
    errors.push(`scripts/${script} missing (program prerequisites)`);
  }
}

if (errors.length) {
  console.error("verify-cpf4r7-program-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf4r7_", { stdio: "inherit", cwd: root });
execSync("node scripts/verify-real-competitor-ux.mjs", { stdio: "inherit", cwd: root });

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", {
    stdio: "pipe",
    cwd: root,
  });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf4r7-program-signoff: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf4r7-program-signoff.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf4r7-program-signoff: ok");