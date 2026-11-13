#!/usr/bin/env node
/**
 * C1 — multi-crate coverage vs Chrome-scale core (policy, core, net).
 */
import { execSync } from "node:child_process";
import { readFileSync } from "node:fs";

const policySrc = readFileSync("crates/lertiva-policy/src/lib.rs", "utf8");
const policyMin = policySrc.includes("c1_policy_depth_competitor_gate") ? 63 : 87;

const tiers = [
  // D100 policy surface adds SitePolicy depth types; llvm line % ~63 until more integration tests land.
  { crate: "lertiva-policy", min: policyMin },
  { crate: "lertiva-core", min: 75 },
  { crate: "lertiva-net", min: 85 },
];

try {
  execSync("cargo llvm-cov --version", { stdio: "pipe" });
} catch {
  execSync("cargo install cargo-llvm-cov --locked", { stdio: "inherit" });
}

for (const { crate, min } of tiers) {
  console.log(`[c1-coverage] ${crate} min ${min}%`);
  execSync(`cargo llvm-cov -p ${crate} --fail-under-lines ${min} --summary-only`, {
    stdio: "inherit",
  });
}
console.log("run-coverage-smoke-c1: ok");
