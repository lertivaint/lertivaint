#!/usr/bin/env node
import { readFileSync } from "node:fs";

const wf = readFileSync(".github/workflows/rust-matrix.yml", "utf8");
if (!wf.includes("Fuzz smoke (PF06)") || !wf.includes("run-fuzz-smoke.sh")) {
  console.error("verify-product-finish-pf06-fuzz-matrix: rust-matrix must run fuzz-smoke");
  process.exit(1);
}
console.log("verify-product-finish-pf06-fuzz-matrix: ok");
