#!/usr/bin/env node
/** CPF-3R-10 — OSR akıcılık %100 program kapanış (R-0…R-7 + B5). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const plan = fs.readFileSync(path.join(root, "docs/CPF3_FLUIDITY_100.md"), "utf8");
if (!plan.includes("verify-cpf3-fluidity-100-program-complete.mjs")) {
  errors.push("CPF3_FLUIDITY_100.md: program-complete verify");
}
for (const marker of [
  "data-cpf3-fluidity-intel-hz-percent",
  "data-cpf3-fluidity-scroll-jank-percent",
  "data-cpf3-fluidity-arm64-present-percent",
  "data-cpf3-fluidity-program-ready",
  "cpf3-fluidity-chrome-premium-v1",
  "data-cpf3-fluidity-chrome-premium-contract",
]) {
  if (!plan.includes(marker)) {
    errors.push(`CPF3_FLUIDITY_100.md: ${marker}`);
  }
}

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const mainJs = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/main.js"), "utf8");
const signoffRs = fs.readFileSync(
  path.join(root, "crates/lertiva-bridge/src/cpf3_fluidity_signoff.rs"),
  "utf8",
);

if (
  !lib.includes('SHELL_CPF3_FLUIDITY_PROGRAM_CONTRACT: &str = "cpf3-fluidity-program-complete-v1"')
) {
  errors.push("lib.rs: SHELL_CPF3_FLUIDITY_PROGRAM_CONTRACT");
}
if (!lib.includes("shell_cpf3_fluidity_program_parity_status")) {
  errors.push("lib.rs: shell_cpf3_fluidity_program_parity_status");
}
if (!lib.includes('CPF3_FLUIDITY_CHROME_PREMIUM_CONTRACT: &str = "cpf3-fluidity-chrome-premium-v1"')) {
  errors.push("lib.rs: CPF3_FLUIDITY_CHROME_PREMIUM_CONTRACT");
}
if (!lib.includes("cpf3_fluidity_chrome_premium_contract")) {
  errors.push("lib.rs: shell_cpf3_fluidity_program_parity_status chrome premium field");
}

if (
  !mainJs.includes('CPF3_FLUIDITY_PROGRAM_COMPLETE_CONTRACT = "cpf3-fluidity-program-complete-v1"')
) {
  errors.push("main.js: CPF3_FLUIDITY_PROGRAM_COMPLETE_CONTRACT");
}
if (!mainJs.includes("shell_cpf3_fluidity_program_parity_status")) {
  errors.push("main.js: cpf3 fluidity bootstrap");
}
for (const marker of [
  "dataset.cpf3FluidityIntelHzPercent",
  "dataset.cpf3FluidityScrollJankPercent",
  "dataset.cpf3FluidityArm64PresentPercent",
  "dataset.cpf3FluidityProgramReady",
  "dataset.cpf3FluidityChromePremiumContract",
]) {
  if (!mainJs.includes(marker)) {
    errors.push(`main.js: missing ${marker}`);
  }
}

if (!signoffRs.includes("fluidity_competitor_gate")) {
  errors.push("cpf3_fluidity_signoff.rs: fluidity_competitor_gate");
}

const fixture = path.join(root, "testdata/osr/cpf3-fluidity-program-complete-fixture.json");
if (!fs.existsSync(fixture)) {
  errors.push("cpf3-fluidity-program-complete-fixture.json missing");
} else {
  const fx = JSON.parse(fs.readFileSync(fixture, "utf8"));
  for (const key of [
    "aggregates_r0_through_r3",
    "aggregates_r0_through_r7",
    "program_complete_gate",
    "b5_osr_competitor",
  ]) {
    if (!fx[key]) errors.push(`fixture: ${key}`);
  }
}

const e2e = path.join(root, "e2e/cpf3-fluidity-program-complete.spec.mjs");
if (!fs.existsSync(e2e)) {
  errors.push("e2e/cpf3-fluidity-program-complete.spec.mjs missing");
}

if (errors.length) {
  console.error("verify-cpf3-fluidity-100-program-complete: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

try {
  execSync("node scripts/verify-cpf3-fluidity-100-r7.mjs", { cwd: root, stdio: "inherit" });
} catch (e) {
  console.error("verify-cpf3-fluidity-100-program-complete: FAIL — verify-cpf3-fluidity-100-r7.mjs");
  process.exit(1);
}

try {
  execSync("node scripts/verify-shell-fluidity-diag-surface.mjs", { cwd: root, stdio: "inherit" });
} catch (e) {
  console.error(
    "verify-cpf3-fluidity-100-program-complete: FAIL — verify-shell-fluidity-diag-surface.mjs",
  );
  process.exit(1);
}

try {
  execSync("cargo test -p lertiva-bridge fluidity_competitor_gate --quiet", {
    cwd: root,
    stdio: "pipe",
  });
} catch (e) {
  console.error("verify-cpf3-fluidity-100-program-complete: FAIL — fluidity_competitor_gate");
  console.error(String(e.stderr || e.stdout || e));
  process.exit(1);
}

execSync("node scripts/verify-b5-osr-product.mjs", { cwd: root, stdio: "inherit" });
console.log("verify-cpf3-fluidity-100-program-complete: ok");