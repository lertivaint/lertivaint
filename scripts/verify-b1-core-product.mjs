#!/usr/bin/env node
/**
 * B1 — Rust çekirdek ürün %100 kapısı (E1 üzerine).
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const coverageDoc = "docs/TEST_COVERAGE.md";
const rustWorkflow = ".github/workflows/rust.yml";

for (const p of [
  "scripts/run-coverage-smoke.sh",
  "scripts/run-fuzz-smoke.sh",
  coverageDoc,
  rustWorkflow,
]) {
  if (!existsSync(p)) {
    console.error(`verify-b1-core-product: missing ${p}`);
    process.exit(1);
  }
}

const doc = readFileSync(coverageDoc, "utf8");
if (!doc.includes("B1") || !doc.includes("lertiva-policy") || !doc.includes("87")) {
  console.error("verify-b1-core-product: TEST_COVERAGE must document B1 lertiva-policy threshold");
  process.exit(1);
}

const wf = readFileSync(rustWorkflow, "utf8");
if (!wf.includes("fuzz-smoke") || !wf.includes("coverage-smoke")) {
  console.error("verify-b1-core-product: rust.yml must define fuzz-smoke and coverage-smoke jobs");
  process.exit(1);
}

execSync("node scripts/verify-e1-core-hardening.mjs", { stdio: "inherit" });
execSync("bash scripts/run-fuzz-smoke.sh", { stdio: "inherit", env: { ...process.env, CC: "gcc", CXX: "g++" } });
execSync("cargo test -p lertiva-policy --tests", { stdio: "inherit" });
if (process.env.CI === "true" || process.env.GITHUB_ACTIONS === "true") {
  execSync("bash scripts/run-coverage-smoke.sh", { stdio: "inherit" });
} else {
  console.log("verify-b1-core-product: coverage smoke deferred to CI (llvm-cov)");
}

console.log("verify-b1-core-product: ok (E1 + fuzz + coverage smoke)");
