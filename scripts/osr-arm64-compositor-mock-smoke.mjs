#!/usr/bin/env node
/** CPF-2R-5 — arm64 compositor gate (mock / repo). */
import { readFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const fixture = JSON.parse(
  readFileSync(join(root, "testdata/osr/cpf2-osr-arm64-compositor-fixture.json"), "utf8"),
);
if (fixture.contract !== "cpf2-osr-arm64-compositor-v1") {
  console.error("osr-arm64-compositor-mock-smoke: FAIL contract");
  process.exit(1);
}

const matrixSh = readFileSync(join(root, "scripts/mac-explorer-osr-parity-matrix.sh"), "utf8");
if (!matrixSh.includes(fixture.matrix_profile)) {
  console.error("osr-arm64-compositor-mock-smoke: FAIL matrix profile");
  process.exit(1);
}
if (!matrixSh.includes("LERTIVAINT_SMOKE_ASSERT_COMPOSITOR_CAPABLE")) {
  console.error("osr-arm64-compositor-mock-smoke: FAIL compositor assert");
  process.exit(1);
}

execFileSync("node", [join(root, "scripts/verify-explorer-osr-compositor-gate.mjs")], {
  stdio: "inherit",
  cwd: root,
});

console.log(`osr-arm64-compositor-mock-smoke: contract=${fixture.contract}`);
console.log(`matrix_profile=${fixture.matrix_profile}`);
console.log("osr-arm64-compositor-mock-smoke: ok");