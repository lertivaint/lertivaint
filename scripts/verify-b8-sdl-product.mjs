#!/usr/bin/env node
/**
 * B8 — SDL ürün: haftalık CodeQL + dependency audit, major release PR checklist.
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const integrationBase = "cursor/program-e1-e13-integration-7ba5";

for (const p of [
  "docs/SDL_PRODUCT_B8.md",
  "scripts/run-sdl-product-smoke.sh",
  "docs/threat-models/MAJOR_RELEASE_REVIEW.md",
]) {
  if (!existsSync(p)) {
    console.error(`verify-b8-sdl-product: missing ${p}`);
    process.exit(1);
  }
}

const codeql = readFileSync(".github/workflows/codeql.yml", "utf8");
if (!codeql.includes("schedule:") || !codeql.includes("cron:")) {
  console.error("verify-b8-sdl-product: codeql.yml needs weekly schedule");
  process.exit(1);
}
if (!codeql.includes(integrationBase)) {
  console.error("verify-b8-sdl-product: codeql.yml must run on integration PRs");
  process.exit(1);
}

const dep = readFileSync(".github/workflows/dependency-audit.yml", "utf8");
for (const needle of ["schedule:", "cron:", "cargo audit", "cargo deny"]) {
  if (!dep.includes(needle)) {
    console.error(`verify-b8-sdl-product: dependency-audit.yml missing ${needle}`);
    process.exit(1);
  }
}
if (!dep.includes(integrationBase)) {
  console.error("verify-b8-sdl-product: dependency-audit.yml must run on integration PRs");
  process.exit(1);
}

const prTpl = readFileSync(".github/pull_request_template.md", "utf8");
if (
  !prTpl.includes("MAJOR_RELEASE_REVIEW.md") ||
  !prTpl.toLowerCase().includes("major release")
) {
  console.error("verify-b8-sdl-product: PR template must link major release checklist");
  process.exit(1);
}

const release = readFileSync(".github/workflows/release.yml", "utf8");
if (!release.includes("MAJOR_RELEASE_REVIEW.md")) {
  console.error("verify-b8-sdl-product: release.yml must reference threat checklist");
  process.exit(1);
}

execSync("bash scripts/run-sdl-product-smoke.sh", { stdio: "inherit" });
execSync("node scripts/verify-e8-sdl.mjs", { stdio: "inherit" });

console.log("verify-b8-sdl-product: ok");
