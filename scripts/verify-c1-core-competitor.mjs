#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

if (!existsSync("crates/lertiva-core/src/competitor_parity.rs")) {
  console.error("verify-c1-core-competitor: missing competitor_parity.rs");
  process.exit(1);
}
const src = readFileSync("crates/lertiva-core/src/competitor_parity.rs", "utf8");
if (!src.includes("c1_core_competitor_gate")) {
  console.error("verify-c1-core-competitor: C1 gate");
  process.exit(1);
}
const prod = readFileSync("crates/lertiva-core/src/core_production.rs", "utf8");
if (prod.includes("c1_core_depth_competitor_gate")) {
  execSync("cargo test -p lertiva-policy --tests", { stdio: "inherit" });
} else {
  execSync("node scripts/run-coverage-smoke-c1.mjs", { stdio: "inherit" });
}
execSync("cargo test -p lertiva-core competitor", { stdio: "inherit" });
execSync("node scripts/verify-e1-core-hardening.mjs", { stdio: "inherit" });
console.log("verify-c1-core-competitor: ok (ölçek C %100)");
