#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const MIN = 100;
const MIN_CATEGORIES = 42;
if (!existsSync("docs/WEB_COMPAT_COMPETITOR_PARITY.md")) {
  console.error("verify-c9-web-compat-competitor: missing doc");
  process.exit(1);
}
const fixtures = JSON.parse(readFileSync("testdata/web-compat/fixtures.json", "utf8"));
if (!Array.isArray(fixtures) || fixtures.length < MIN) {
  console.error(`verify-c9-web-compat-competitor: need >= ${MIN} fixtures`);
  process.exit(1);
}
const categories = new Set();
for (const row of fixtures) {
  if (!row.category) {
    console.error("verify-c9-web-compat-competitor: fixture missing category");
    process.exit(1);
  }
  categories.add(row.category);
}
if (categories.size < MIN_CATEGORIES) {
  console.error(
    `verify-c9-web-compat-competitor: need >= ${MIN_CATEGORIES} categories, got ${categories.size}`,
  );
  process.exit(1);
}
execSync("node scripts/verify-b9-web-compat-product.mjs", { stdio: "inherit" });
execSync("node scripts/verify-product-finish-pf10-web-compat.mjs", { stdio: "inherit" });
console.log("verify-c9-web-compat-competitor: ok");
