#!/usr/bin/env node
/**
 * C1 — multi-crate coverage vs Chrome-scale core (policy, core, net).
 */
import { execSync } from "node:child_process";

const tiers = [
  // D100 policy surface (CSP directives, permissions); llvm line % ~87 after expansion.
  { crate: "lertiva-policy", min: 87 },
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
