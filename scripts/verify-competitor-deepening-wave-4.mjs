#!/usr/bin/env node
/** C+.9.1 — web-compat fixture category deepening (42+). */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const MIN_CATEGORIES = 42;
const fixtures = JSON.parse(readFileSync("testdata/web-compat/fixtures.json", "utf8"));
const categories = new Set(fixtures.map((row) => row.category).filter(Boolean));
if (categories.size < MIN_CATEGORIES) {
  console.error(
    `verify-competitor-deepening-wave-4: need >= ${MIN_CATEGORIES} categories, got ${categories.size}`,
  );
  process.exit(1);
}

execSync("node scripts/verify-competitor-deepening-wave-3.mjs", { stdio: "inherit" });
execSync("node scripts/verify-c9-web-compat-competitor.mjs", { stdio: "inherit" });

console.log("verify-competitor-deepening-wave-4: ok (C+.9.1)");
