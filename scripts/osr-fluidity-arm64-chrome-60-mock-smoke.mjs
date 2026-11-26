#!/usr/bin/env node
/** CPF-3R-6 mock — arm64 Chrome 60 Hz + Intel waiver unit gates. */
import { readFileSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";
import { runExplorerDesktopTestOrSkip } from "./lib/explorer-desktop-cargo-probe.mjs";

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

runExplorerDesktopTestOrSkip(
  "osr-fluidity-arm64-chrome-60-mock-smoke",
  "cpf3_arm64_compositor",
  root,
  { testThreads: 1 },
);
runExplorerDesktopTestOrSkip(
  "osr-fluidity-arm64-chrome-60-mock-smoke",
  "cpf3_intel_arm64_present_field_waiver",
  root,
);

console.log(`osr-fluidity-arm64-chrome-60-mock-smoke: contract=${fixture.contract}`);
console.log(`chrome_target_hz=${fixture.arm64_chrome_target_hz}`);
console.log("osr-fluidity-arm64-chrome-60-mock-smoke: ok");