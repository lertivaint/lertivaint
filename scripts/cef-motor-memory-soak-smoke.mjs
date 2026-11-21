#!/usr/bin/env node
/** CPF-1R-6 — helper bütçesi kontratı (CI / repo). */
import { execSync } from "node:child_process";
import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const fixture = JSON.parse(
  readFileSync(
    path.join(root, "testdata/cef/cpf1-motor-memory-soak-fixture.json"),
    "utf8",
  ),
);
if (fixture.contract !== "cpf1-motor-memory-soak-v1") {
  console.error("cef-motor-memory-soak-smoke: FAIL fixture contract");
  process.exit(1);
}
if (fixture.helper_max_delta !== 2) {
  console.error("cef-motor-memory-soak-smoke: FAIL helper_max_delta");
  process.exit(1);
}

try {
  execSync("node scripts/test-bundled-smoke-chain-nav.mjs", {
    cwd: root,
    stdio: "pipe",
  });
} catch (e) {
  console.error("cef-motor-memory-soak-smoke: FAIL — chain-nav tests");
  console.error(String(e.stderr || e.stdout || e));
  process.exit(1);
}

console.log("cef-motor-memory-soak-smoke: ok");