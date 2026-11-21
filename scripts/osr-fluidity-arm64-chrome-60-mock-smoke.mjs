#!/usr/bin/env node
/** CPF-3R-6 mock — arm64 Chrome 60 Hz + Intel waiver unit gates. */
import { readFileSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const fixture = JSON.parse(
  readFileSync(join(root, "testdata/osr/cpf3-fluidity-arm64-chrome-60-fixture.json"), "utf8"),
);

execFileSync("node", [join(root, "scripts/verify-cpf3-fluidity-arm64-chrome-60.mjs")], {
  cwd: root,
  stdio: "inherit",
});
execFileSync("node", [join(root, "scripts/verify-cpf3-fluidity-intel-arm64-waiver.mjs")], {
  cwd: root,
  stdio: "inherit",
});

const testOut = execFileSync(
  "cargo",
  ["test", "-p", "explorer-desktop", "cpf3_arm64_compositor", "--quiet"],
  { cwd: root, encoding: "utf8" },
);
if (!testOut.includes("test result: ok")) {
  console.error("osr-fluidity-arm64-chrome-60-mock-smoke: FAIL rust test");
  process.exit(1);
}

const waiverOut = execFileSync(
  "cargo",
  [
    "test",
    "-p",
    "explorer-desktop",
    "cpf3_intel_arm64_present_field_waiver",
    "--quiet",
  ],
  { cwd: root, encoding: "utf8" },
);
if (!waiverOut.includes("test result: ok")) {
  console.error("osr-fluidity-arm64-chrome-60-mock-smoke: FAIL waiver test");
  process.exit(1);
}

console.log(`osr-fluidity-arm64-chrome-60-mock-smoke: contract=${fixture.contract}`);
console.log(`chrome_target_hz=${fixture.arm64_chrome_target_hz}`);
console.log("osr-fluidity-arm64-chrome-60-mock-smoke: ok");