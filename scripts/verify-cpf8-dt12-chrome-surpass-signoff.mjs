#!/usr/bin/env node
/** CPF-8 DT-12 — DT-7…DT-11 repo zinciri + Playwright surpass signoff. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-dt12-chrome-surpass-signoff-v1";
const errors = [];

const roadmap = path.join(root, "docs/CPF8_DEVTOOLS_CHROME_SURPASS_ROADMAP.md");
const e2e = path.join(root, "e2e/cpf8-devtools-dt7-dt11-surpass.spec.mjs");
const chain = path.join(root, "scripts/mac-explorer-cpf8-dt7-dt11-surpass-chain.sh");

for (const [file, needles] of [
  [path.join(root, "crates/lertiva-core/src/devtools.rs"), [contract, "cpf8_dt12_chrome_surpass_signoff_ready"]],
  [e2e, [contract, "cpf8-dt10-lertiva-only-overlays-v1", "cpf8-dt11-recorder-cdp-v1"]],
  [roadmap, [contract]],
  [chain, [contract]],
]) {
  if (!fs.existsSync(file)) {
    errors.push(`${path.relative(root, file)} missing`);
    continue;
  }
  const text = fs.readFileSync(file, "utf8");
  for (const needle of needles) {
    if (!text.includes(needle)) errors.push(`${path.relative(root, file)}: missing ${needle}`);
  }
}

if (errors.length) {
  console.error("verify-cpf8-dt12-chrome-surpass-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

for (const script of [
  "verify-cpf8-dt7-p0-shell-page-labels.mjs",
  "verify-cpf8-dt8-application-privacy-panels.mjs",
  "verify-cpf8-dt9-pml-ceiling-100.mjs",
  "verify-cpf8-dt10-lertiva-only-overlays.mjs",
  "verify-cpf8-dt11-recorder-cdp.mjs",
]) {
  execSync(`node scripts/${script}`, { stdio: "inherit", cwd: root });
}

execSync("cargo test -p lertiva-core cpf8_dt12_chrome_surpass", {
  stdio: "inherit",
  cwd: root,
});

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf8-dt12-chrome-surpass-signoff: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  const uiPort = process.env.LERTIVAINT_UI_PORT || "4173";
  execSync(
    "npx playwright test e2e/cpf8-devtools-dt7-dt11-surpass.spec.mjs --config playwright.config.mjs",
    {
      stdio: "inherit",
      cwd: root,
      env: { ...process.env, CI: process.env.CI || "1", LERTIVAINT_UI_PORT: uiPort },
    },
  );
}

console.log(`verify-cpf8-dt12-chrome-surpass-signoff: ok (${contract})`);