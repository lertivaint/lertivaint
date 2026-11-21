#!/usr/bin/env node
/** CPF-3R-3 mock smoke — compositor present Hz IPC + Rust unit gate. */
import { readFileSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const fixture = JSON.parse(
  readFileSync(join(root, "testdata/osr/cpf3-fluidity-arm64-present-fixture.json"), "utf8"),
);

execFileSync("node", [join(root, "scripts/verify-cpf3-fluidity-arm64-present.mjs")], {
  cwd: root,
  stdio: "inherit",
});

const testOut = execFileSync(
  "cargo",
  ["test", "-p", "explorer-desktop", "cpf3_arm64_compositor", "--quiet"],
  { cwd: root, encoding: "utf8" },
);
if (!testOut.includes("test result: ok")) {
  console.error("osr-fluidity-arm64-present-mock-smoke: FAIL rust test");
  process.exit(1);
}

console.log(`osr-fluidity-arm64-present-mock-smoke: contract=${fixture.contract}`);
console.log(`arm64_min_hz=${fixture.arm64_min_hz}`);
console.log("osr-fluidity-arm64-present-mock-smoke: ok");