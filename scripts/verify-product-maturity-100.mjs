#!/usr/bin/env node
import { readFileSync, existsSync } from "node:fs";

const statusPath = "docs/PRODUCT_MATURITY_STATUS.md";
const planPath = "docs/CODE_GAPS_FAZ_PLAN.md";

if (!existsSync(statusPath) || !existsSync(planPath)) {
  console.error("verify-product-maturity-100: missing status or plan doc");
  process.exit(1);
}

const status = readFileSync(statusPath, "utf8");
const plan = readFileSync(planPath, "utf8");

for (let i = 1; i <= 13; i += 1) {
  const row = new RegExp(`\\| B${i} \\|`);
  if (!status.match(row)) {
    console.error(`verify-product-maturity-100: status table missing B${i} row`);
    process.exit(1);
  }
}

const complete = status
  .split("\n")
  .filter((l) => l.startsWith("| B") && l.includes("Ürün %100 ✓")).length;
const progress = status.match(/(\d+) \/ 13 ürün fazı kapandı/);
if (progress && Number(progress[1]) !== complete) {
  console.error(
    `verify-product-maturity-100: expected ${complete}/13 closed, doc says ${progress[1]}/13`
  );
  process.exit(1);
}

for (let i = 1; i <= 13; i += 1) {
  if (!plan.includes(`### B${i} `)) {
    console.error(`verify-product-maturity-100: plan missing ### B${i}`);
    process.exit(1);
  }
}

const requiredDocs = [
  "docs/EXTENSIONS_MVP100.md",
  "docs/OSR_HARDWARE_MATRIX.md",
];
for (const doc of requiredDocs) {
  if (!existsSync(doc)) {
    console.error(`verify-product-maturity-100: missing ${doc}`);
    process.exit(1);
  }
}

console.log(
  `verify-product-maturity-100: ok (B1–B13 tracked; product complete ${complete}/13 — target 13/13)`
);
