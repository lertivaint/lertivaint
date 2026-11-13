#!/usr/bin/env node
/**
 * B9 — Web uyumluluk ürün: 50+ categorized fixtures, release gate, CEF regression doc.
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const MIN = 50;

for (const p of [
  "docs/WEB_COMPAT_PRODUCT_B9.md",
  "docs/CEF_FIXTURE_REGRESSION.md",
  "scripts/run-web-compat-product-smoke.sh",
  "testdata/web-compat/fixtures.json",
]) {
  if (!existsSync(p)) {
    console.error(`verify-b9-web-compat-product: missing ${p}`);
    process.exit(1);
  }
}

const fixtures = JSON.parse(readFileSync("testdata/web-compat/fixtures.json", "utf8"));
if (!Array.isArray(fixtures) || fixtures.length < MIN) {
  console.error(`verify-b9-web-compat-product: need >= ${MIN} fixtures`);
  process.exit(1);
}
for (const row of fixtures) {
  if (!row.category || String(row.category).trim() === "") {
    console.error(`verify-b9-web-compat-product: missing category on ${row.id}`);
    process.exit(1);
  }
}

const release = readFileSync(".github/workflows/release.yml", "utf8");
if (!release.includes("web-compat-release-gate") || !release.includes("verify-b9-web-compat-product")) {
  console.error("verify-b9-web-compat-product: release.yml must run B9 gate job");
  process.exit(1);
}

const core = readFileSync("crates/lertiva-core/src/web_compat.rs", "utf8");
if (!core.includes("FIXTURE_MIN_COUNT: usize = 50")) {
  console.error("verify-b9-web-compat-product: FIXTURE_MIN_COUNT must be 50");
  process.exit(1);
}

execSync("bash scripts/run-web-compat-product-smoke.sh", { stdio: "inherit" });
execSync("node scripts/verify-e9-web-compat.mjs", { stdio: "inherit" });

console.log("verify-b9-web-compat-product: ok");
