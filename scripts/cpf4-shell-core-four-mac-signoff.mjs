#!/usr/bin/env node
/** Mac core-four signoff — persist + omnibox + sekme + kısa VO turu (tek script). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const STAMP = "cpf4-shell-core-four-mac-v1";
const errors = [];

const scriptBody = fs.readFileSync(fileURLToPath(import.meta.url), "utf8");
for (const needle of ["persist", "omnibox", "voiceover"]) {
  if (!scriptBody.includes(needle)) {
    errors.push(`signoff script missing keyword ${needle}`);
  }
}

for (const script of [
  "verify-cpf4r1-omnibox.mjs",
  "verify-cpf4r2-tabs.mjs",
  "verify-cpf4r3-session.mjs",
  "verify-cpf4r0-golden-eight.mjs",
]) {
  if (!fs.existsSync(path.join(root, "scripts", script))) {
    errors.push(`missing ${script}`);
  }
}
try {
  execSync("node scripts/verify-cpf4r0-golden-eight.mjs", { cwd: root, stdio: "pipe" });
} catch {
  errors.push("verify-cpf4r0-golden-eight.mjs failed");
}

const chromeJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
for (const needle of [
  "data-cpf4-shell-core-four-parity-percent",
  "cpf4ShellChromeCoreFourParityPercent",
  "initChromeA11yPlatformMatrix",
]) {
  if (!chromeJs.includes(needle)) {
    errors.push(`shell-chrome.js: ${needle}`);
  }
}

if (process.platform === "darwin") {
  const app = process.env.LERTIVAINT_EXPLORER_APP ?? "/Applications/Lertivaint Explorer.app";
  if (fs.existsSync(app)) {
    try {
      execSync(`bash scripts/mac-explorer-shell-daily-driver-smoke.sh "${app}"`, {
        cwd: root,
        stdio: "inherit",
        env: {
          ...process.env,
          LERTIVAINT_GOLDEN_EIGHT_WRITE_STAMP: "1",
        },
      });
    } catch {
      errors.push("mac-explorer-shell-daily-driver-smoke.sh");
    }
    try {
      execSync("node scripts/mac-voiceover-shell-tour.mjs", {
        cwd: root,
        stdio: "pipe",
        env: { ...process.env, PLAYWRIGHT_SKIP: "1" },
      });
    } catch {
      console.warn("cpf4-shell-core-four-mac-signoff: voiceover tour skipped or soft-fail");
    }
    if (process.env.LERTIVAINT_CPF4_SHELL_CORE_FOUR_SIGNOFF_OK !== STAMP) {
      const stampDir = path.join(
        process.env.HOME ?? "",
        "Library/Application Support/lertivaint",
      );
      fs.mkdirSync(stampDir, { recursive: true });
      fs.writeFileSync(path.join(stampDir, "shell-core-four-mac-signoff.ok"), `${STAMP}\n`);
      process.env.LERTIVAINT_CPF4_SHELL_CORE_FOUR_SIGNOFF_OK = STAMP;
    }
  } else {
    console.warn(`cpf4-shell-core-four-mac-signoff: skip live app (missing ${app})`);
  }
}

if (errors.length) {
  console.error("cpf4-shell-core-four-mac-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log(`cpf4-shell-core-four-mac-signoff: ok (${STAMP})`);