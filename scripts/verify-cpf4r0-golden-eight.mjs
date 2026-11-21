#!/usr/bin/env node
/** CPF-4R-0 golden 8 — kontrat + otomasyon yüzdesi (Mac full stamp = 8/8). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const STAMP = "cpf4r0-golden-eight-v1";
const MULTI_STAMP = "cpf4r6-resmoke-v1";
const errors = [];

const fixturePath = path.join(root, "testdata/shell/cpf4r0-golden-eight-fixture.json");
const fixture = JSON.parse(fs.readFileSync(fixturePath, "utf8"));
if (fixture.contract !== STAMP) {
  errors.push("golden-eight fixture contract");
}

const goldenRs = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/cpf4_core_felt_w22.rs"),
  "utf8",
);
if (!goldenRs.includes(STAMP)) {
  errors.push("cpf4_core_felt_w22.rs: golden eight stamp");
}

const checklist = fs.readFileSync(path.join(root, "docs/SHELL_DAILY_DRIVER_CHECKLIST.md"), "utf8");
if (!checklist.includes("verify-cpf4r0-golden-eight.mjs")) {
  errors.push("SHELL_DAILY_DRIVER_CHECKLIST: golden eight script");
}
const mainJs = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/main.js"), "utf8");
if (!mainJs.includes("cpf4r0GoldenEightPercent")) {
  errors.push("main.js: cpf4r0GoldenEightPercent dataset");
}
const chromeJs = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"), "utf8");
if (!chromeJs.includes("cpf4R0GoldenEightPercent")) {
  errors.push("shell-chrome.js: cpf4R0GoldenEightPercent");
}

for (const script of [
  "verify-cpf4r1-omnibox.mjs",
  "verify-cpf4r2-tabs.mjs",
  "verify-cpf4-download-shelf.mjs",
  "verify-cpf4r6-windows.mjs",
]) {
  if (!fs.existsSync(path.join(root, "scripts", script))) {
    errors.push(`missing ${script}`);
  }
}

function multiWindowGoldenReady() {
  if (process.env.LERTIVAINT_SHELL_MULTI_WINDOW_SMOKE_OK === MULTI_STAMP) {
    return true;
  }
  const stampPath = path.join(
    process.env.HOME ?? "",
    "Library/Application Support/lertivaint/shell-multi-window-golden.ok",
  );
  if (fs.existsSync(stampPath) && fs.readFileSync(stampPath, "utf8").trim() === MULTI_STAMP) {
    return true;
  }
  return false;
}

const fullEight = multiWindowGoldenReady();

if (process.env.LERTIVAINT_CPF4R0_GOLDEN_EIGHT_OK === STAMP) {
  console.log("verify-cpf4r0-golden-eight: stamp env ok");
} else if (
  process.platform === "darwin" &&
  process.env.LERTIVAINT_GOLDEN_EIGHT_WRITE_STAMP === "1" &&
  fullEight
) {
  const stampDir = path.join(process.env.HOME ?? "", "Library/Application Support/lertivaint");
  fs.mkdirSync(stampDir, { recursive: true });
  fs.writeFileSync(path.join(stampDir, "shell-golden-eight.ok"), `${STAMP}\n`);
  process.env.LERTIVAINT_CPF4R0_GOLDEN_EIGHT_OK = STAMP;
}

try {
  execSync("cargo test -p lertiva-shell cpf4r0_golden_eight_fixture_parses --quiet", {
    cwd: root,
    stdio: "pipe",
  });
} catch {
  errors.push("cargo cpf4r0_golden_eight_fixture_parses");
}

if (errors.length) {
  console.error("verify-cpf4r0-golden-eight: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

const pct = fullEight || process.env.LERTIVAINT_CPF4R0_GOLDEN_EIGHT_OK === STAMP ? 100 : fixture.golden_eight_automation_percent;
console.log(`verify-cpf4r0-golden-eight: ok (${pct}% flows; full_eight=${fullEight})`);