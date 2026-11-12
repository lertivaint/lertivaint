#!/usr/bin/env node
import { execSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import path from "node:path";

const root = process.cwd();

for (const p of [
  "docs/PROGRAM_DESKTOP_V1_SCOPE.md",
  "docs/LERTIVA_INTEGRATION_PRODUCTION.md",
  "crates/lertiva-bridge/src/lertiva_integration_production.rs",
]) {
  if (!existsSync(path.join(root, p))) {
    console.error(`verify-e6-lertiva-integration: missing ${p}`);
    process.exit(1);
  }
}

const scope = readFileSync(
  path.join(root, "docs/PROGRAM_DESKTOP_V1_SCOPE.md"),
  "utf8"
);
if (!scope.includes("E10") || !scope.includes("E12") || !scope.includes("v2")) {
  console.error("verify-e6-lertiva-integration: desktop v1 scope must mark E10/E12 v2");
  process.exit(1);
}

const maturity = readFileSync(
  path.join(root, "docs/MATURITY_PROGRAM_100.md"),
  "utf8"
);
if (!maturity.includes("v2") || !maturity.includes("E10")) {
  console.error("verify-e6-lertiva-integration: MATURITY must document E10/E12 v2");
  process.exit(1);
}

execSync("cargo test -p lertiva-integration-bootstrap all_products_dispatch -q", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-integration-http guard -q", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-bridge gate_requires -q", {
  stdio: "inherit",
  cwd: root,
});

console.log("verify-e6-lertiva-integration: ok");
