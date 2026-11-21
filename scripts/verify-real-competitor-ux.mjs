#!/usr/bin/env node
/**
 * Gerçek rakip UX kapısı — REAL_COMPETITOR_MASTER_WAVES.md
 * R1–R2: entegrasyon çekmecesi + yeni sekme dashboard
 * R5: günlük sürücü polish (omnibox, sekme grupları, indirme rafı)
 */
import { readFileSync, existsSync } from "node:fs";
import { execSync } from "node:child_process";
import path from "node:path";

const root = process.cwd();
const errors = [];

function read(rel) {
  return readFileSync(path.join(root, rel), "utf8");
}

function requireFile(rel) {
  if (!existsSync(path.join(root, rel))) {
    errors.push(`missing file ${rel}`);
    return "";
  }
  return read(rel);
}

// --- R1 ---
const index = requireFile("apps/explorer-desktop/ui/index.html");
if (index) {
  if (!index.includes('id="integrations-drawer"')) {
    errors.push("R1: integrations-drawer missing");
  }
  if (index.includes('extensions-panel" class="devtools-panel extensions-panel" open')) {
    errors.push("R1: extensions-panel should not default open");
  }
  if (!index.includes('id="engine-gate-banner"')) {
    errors.push("R1: engine-gate-banner missing");
  }
}

// --- R2 ---
const start = requireFile("apps/explorer-desktop/ui/start.html");
if (start) {
  for (const id of ["start-search", "world-clocks", "pomo-display", "task-input"]) {
    if (!start.includes(`id="${id}"`)) errors.push(`R2: start.html missing ${id}`);
  }
}

const cargo = requireFile("apps/explorer-desktop/src-tauri/Cargo.toml");
if (cargo) {
  const ver = cargo.match(/^version\s*=\s*"(\d+)\.(\d+)\.(\d+)"/m);
  if (!ver) {
    errors.push("R1–R2: explorer-desktop Cargo.toml semver version missing");
  } else {
    const major = Number(ver[1]);
    const minor = Number(ver[2]);
    const patch = Number(ver[3]);
    if (major < 0 || minor < 0 || patch < 9) {
      errors.push("R1–R2: explorer version must be >= 0.0.9 (R1–R2 vitrin dalgası)");
    }
  }
}

requireFile("docs/REAL_COMPETITOR_MASTER_WAVES.md");
const plan = requireFile("docs/COMPETITOR_UX_100_PHASED_PLAN.md");
if (plan && !plan.includes("verify-real-competitor-ux.mjs")) {
  errors.push("COMPETITOR_UX_100_PHASED_PLAN must reference verify-real-competitor-ux.mjs");
}

// --- R5 (kabuk günlük sürücü) ---
if (index) {
  for (const id of ["download-shelf", "omnibox-suggestions", "tab-group-dialog", "download-shelf-toolbar"]) {
    if (!index.includes(`id="${id}"`)) {
      errors.push(`R5: index.html missing ${id}`);
    }
  }
}

const shellChrome = requireFile("apps/explorer-desktop/ui/shell-chrome.js");
if (shellChrome) {
  for (const needle of [
    "renderDownloadShelf",
    "tab-group-color-dot",
    "omniboxChipModeFromInput",
    "omnibox-suggestion",
  ]) {
    if (!shellChrome.includes(needle)) {
      errors.push(`R5: shell-chrome.js missing ${needle}`);
    }
  }
}

const mainJs = requireFile("apps/explorer-desktop/ui/main.js");
if (mainJs) {
  for (const needle of [
    "CPF4R1_OMNIBOX_CONTRACT",
    "CPF4R2_TABS_CONTRACT",
    "shell_omnibox_suggestions",
    "__lertivaShellRemoveDownload",
  ]) {
    if (!mainJs.includes(needle)) {
      errors.push(`R5: main.js missing ${needle}`);
    }
  }
}

const lib = requireFile("apps/explorer-desktop/src-tauri/src/lib.rs");
if (lib) {
  for (const needle of [
    "shell_omnibox_suggestions",
    "shell_omnibox_parity_status",
    "shell_tab_group_parity_status",
    "shell_download_active_tab",
    "shell_cancel_download",
    "shell_remove_download",
  ]) {
    if (!lib.includes(needle)) {
      errors.push(`R5: lib.rs missing ${needle}`);
    }
  }
}

for (const fixture of [
  "testdata/shell/cpf4r1-omnibox-fixture.json",
  "testdata/shell/cpf4r2-tabs-fixture.json",
  "testdata/shell/cpf4r0-daily-driver-fixture.json",
]) {
  requireFile(fixture);
}

const parity = requireFile("docs/SHELL_COMPETITOR_PARITY.md");
if (parity && !parity.includes("CPF-4R-1 omnibox")) {
  errors.push("R5: SHELL_COMPETITOR_PARITY.md missing CPF-4R-1 row");
}

// --- R7 program master (CPF-PROGRAM-R-7) ---
if (mainJs) {
  for (const needle of [
    "CPFPROGRAMR7_SIGNOFF_CONTRACT",
    "shell_cpf_program_r7_parity_status",
    "dataset.cpfProgramR7Ready",
  ]) {
    if (!mainJs.includes(needle)) {
      errors.push(`R7 program master: main.js missing ${needle}`);
    }
  }
}
if (lib) {
  for (const needle of ["shell_cpf_program_r7_parity_status", "SHELL_CPFPROGRAMR7_SIGNOFF_CONTRACT"]) {
    if (!lib.includes(needle)) {
      errors.push(`R7 program master: lib.rs missing ${needle}`);
    }
  }
}
if (parity && !parity.includes("CPF-PROGRAM-R-7")) {
  errors.push("R7 program master: SHELL_COMPETITOR_PARITY missing CPF-PROGRAM-R-7");
}

// --- R7 shell program stack (program-complete + real competitor program) ---
if (mainJs) {
  for (const needle of [
    "CPFSHELLCHROMEPROGRAMCOMPLETE_SIGNOFF_CONTRACT",
    "shell_cpf_shell_chrome_program_complete_parity_status",
    "CPFSHELLREALCOMPETITORPROGRAM_SIGNOFF_CONTRACT",
    "shell_cpf_shell_real_competitor_program_parity_status",
    "dataset.cpfShellRealCompetitorProgramReady",
  ]) {
    if (!mainJs.includes(needle)) {
      errors.push(`R7 shell program stack: main.js missing ${needle}`);
    }
  }
}
if (lib) {
  for (const needle of [
    "shell_cpf_shell_chrome_program_complete_parity_status",
    "SHELL_CPFSHELLCHROMEPROGRAMCOMPLETE_SIGNOFF_CONTRACT",
    "shell_cpf_shell_real_competitor_program_parity_status",
    "SHELL_CPFSHELLREALCOMPETITORPROGRAM_SIGNOFF_CONTRACT",
  ]) {
    if (!lib.includes(needle)) {
      errors.push(`R7 shell program stack: lib.rs missing ${needle}`);
    }
  }
}
if (parity && !parity.includes("CPF-SHELL-CHROME-PROGRAM-COMPLETE")) {
  errors.push("R7 shell program stack: parity missing CPF-SHELL-CHROME-PROGRAM-COMPLETE");
}
if (parity && !parity.includes("CPF-SHELL-REAL-COMPETITOR-PROGRAM")) {
  errors.push("R7 shell program stack: parity missing CPF-SHELL-REAL-COMPETITOR-PROGRAM");
}

// --- R7 shell C2 program kapanış ---
if (mainJs) {
  for (const needle of [
    "CPFSHELLC2PROGRAMKAPANIS_SIGNOFF_CONTRACT",
    "shell_cpf_shell_c2_program_kapanis_parity_status",
    "dataset.cpfShellC2ProgramKapanisReady",
  ]) {
    if (!mainJs.includes(needle)) {
      errors.push(`R7 shell C2 program kapanış: main.js missing ${needle}`);
    }
  }
}
if (lib) {
  for (const needle of [
    "shell_cpf_shell_c2_program_kapanis_parity_status",
    "SHELL_CPFSHELLC2PROGRAMKAPANIS_SIGNOFF_CONTRACT",
  ]) {
    if (!lib.includes(needle)) {
      errors.push(`R7 shell C2 program kapanış: lib.rs missing ${needle}`);
    }
  }
}
if (parity && !parity.includes("CPF-SHELL-C2-PROGRAM-KAPANIS")) {
  errors.push("R7 shell C2 program kapanış: parity missing CPF-SHELL-C2-PROGRAM-KAPANIS");
}

// --- R7 shell B2 program kapanış ---
if (mainJs) {
  for (const needle of [
    "CPFSHELLB2PROGRAMKAPANIS_SIGNOFF_CONTRACT",
    "shell_cpf_shell_b2_program_kapanis_parity_status",
    "dataset.cpfShellB2ProgramKapanisReady",
  ]) {
    if (!mainJs.includes(needle)) {
      errors.push(`R7 shell B2 program kapanış: main.js missing ${needle}`);
    }
  }
}
if (lib) {
  for (const needle of [
    "shell_cpf_shell_b2_program_kapanis_parity_status",
    "SHELL_CPFSHELLB2PROGRAMKAPANIS_SIGNOFF_CONTRACT",
  ]) {
    if (!lib.includes(needle)) {
      errors.push(`R7 shell B2 program kapanış: lib.rs missing ${needle}`);
    }
  }
}
if (parity && !parity.includes("CPF-SHELL-B2-PROGRAM-KAPANIS")) {
  errors.push("R7 shell B2 program kapanış: parity missing CPF-SHELL-B2-PROGRAM-KAPANIS");
}

// --- R7 shell program stack kapanış ---
if (mainJs) {
  for (const needle of [
    "CPFSHELLPROGRAMSTACKKAPANIS_SIGNOFF_CONTRACT",
    "shell_cpf_shell_program_stack_kapanis_parity_status",
    "dataset.cpfShellProgramStackKapanisReady",
  ]) {
    if (!mainJs.includes(needle)) {
      errors.push(`R7 shell program stack kapanış: main.js missing ${needle}`);
    }
  }
}
if (lib) {
  for (const needle of [
    "shell_cpf_shell_program_stack_kapanis_parity_status",
    "SHELL_CPFSHELLPROGRAMSTACKKAPANIS_SIGNOFF_CONTRACT",
  ]) {
    if (!lib.includes(needle)) {
      errors.push(`R7 shell program stack kapanış: lib.rs missing ${needle}`);
    }
  }
}
if (parity && !parity.includes("CPF-SHELL-PROGRAM-STACK-KAPANIS")) {
  errors.push("R7 shell program stack kapanış: parity missing CPF-SHELL-PROGRAM-STACK-KAPANIS");
}

if (errors.length) {
  console.error("verify-real-competitor-ux: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf4r1_competitor_gate --quiet", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpf4r2_competitor_gate --quiet", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpf4r0_competitor_contract_gate --quiet", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpfprogramr7_program_gate --quiet", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpfshellchromeprogramcomplete_program_gate --quiet", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpfshellrealcompetitorprogram_program_gate --quiet", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpfshellc2programkapanis_program_gate --quiet", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpfshellb2programkapanis_program_gate --quiet", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpfshellprogramstackkapanis_program_gate --quiet", {
  stdio: "inherit",
  cwd: root,
});

console.log(
  "verify-real-competitor-ux: ok (R1–R2 + R5 daily-driver shell checklist + R7 program master + R7 shell program stack + R7 shell C2 program kapanış + R7 shell B2 program kapanış + R7 shell program stack kapanış)",
);