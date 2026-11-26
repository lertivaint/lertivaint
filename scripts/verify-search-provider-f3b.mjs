#!/usr/bin/env node
/** ADR-470 F3b — partner prep package stamps. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const required = [
  "docs/partner/README.md",
  "docs/partner/bing-product-one-pager.md",
  "docs/partner/bing-technical-exhibit-v1.md",
  "docs/partner/bing-application-checklist.md",
  "docs/partner/bing-application-checklist.csv",
  "docs/partner/bing-application-runbook.md",
  "docs/partner/bing-staging-pc-request.md",
];

for (const rel of required) {
  if (!fs.existsSync(path.join(root, rel))) errors.push(`missing ${rel}`);
}

const exhibit = fs.readFileSync(
  path.join(root, "docs/partner/bing-technical-exhibit-v1.md"),
  "utf8",
);
const provider = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/search_provider.rs"),
  "utf8",
);

if (!exhibit.includes("search-provider-bing-pipeline-v1")) {
  errors.push("exhibit: contract stamp missing");
}
if (!exhibit.includes("FORM=LERTIVAINT_NTP")) {
  errors.push("exhibit: NTP FORM missing");
}
if (!exhibit.includes("LERTIVAINT_BING_PC")) {
  errors.push("exhibit: PC env missing");
}
if (!provider.includes("LERTIVAINT_NTP")) {
  errors.push("search_provider.rs: NTP form out of sync with exhibit");
}

const csv = fs.readFileSync(
  path.join(root, "docs/partner/bing-application-checklist.csv"),
  "utf8",
);
for (const row of ["B1,technical", "D1,operations", "E1,operations"]) {
  if (!csv.includes(row)) errors.push(`checklist.csv: row prefix ${row} missing`);
}

const phases = fs.readFileSync(
  path.join(root, "docs/plan/search-provider-bing-implementation-phases.md"),
  "utf8",
);
if (!phases.includes("docs/partner/")) {
  errors.push("implementation-phases: docs/partner link missing");
}

if (errors.length) {
  console.error(errors.join("\n"));
  process.exit(1);
}

for (const script of [
  "verify-search-provider-bing-pipeline.mjs",
  "verify-search-provider-surface-parity.mjs",
  "verify-search-provider-no-fake-pc.mjs",
]) {
  execSync(`node scripts/${script}`, { cwd: root, stdio: "inherit" });
}

console.log("verify-search-provider-f3b: ok");