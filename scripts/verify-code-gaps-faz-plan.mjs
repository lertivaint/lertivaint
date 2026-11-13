#!/usr/bin/env node
import { readFileSync, existsSync } from "node:fs";

const planPath = "docs/CODE_GAPS_FAZ_PLAN.md";
const stretchPath = "docs/STRETCH_STATUS.md";

if (!existsSync(planPath) || !existsSync(stretchPath)) {
  console.error("verify-code-gaps-faz-plan: missing plan or STRETCH_STATUS");
  process.exit(1);
}

const plan = readFileSync(planPath, "utf8");
const stretch = readFileSync(stretchPath, "utf8");

if (!plan.includes("Faz 414+") || !plan.includes("donduruldu")) {
  console.error("verify-code-gaps-faz-plan: plan must document stretch pause");
  process.exit(1);
}

if (!plan.includes("## Ürün %100 matrisi")) {
  console.error("verify-code-gaps-faz-plan: missing product matrix section");
  process.exit(1);
}

if (!plan.includes("## Kod Faz A0")) {
  console.error("verify-code-gaps-faz-plan: missing Kod Faz A0");
  process.exit(1);
}

if (!existsSync("docs/PRODUCT_FINISH_100.md")) {
  console.error("verify-code-gaps-faz-plan: missing PRODUCT_FINISH_100.md");
  process.exit(1);
}

if (!existsSync("docs/COMPETITOR_PARITY_100.md")) {
  console.error("verify-code-gaps-faz-plan: missing COMPETITOR_PARITY_100.md");
  process.exit(1);
}

for (let i = 1; i <= 13; i += 1) {
  const bHeading = `### B${i} `;
  if (!plan.includes(bHeading)) {
    console.error(`verify-code-gaps-faz-plan: missing ${bHeading.trim()}`);
    process.exit(1);
  }
}

if (!stretch.includes("DURDURULDU")) {
  console.error("verify-code-gaps-faz-plan: STRETCH_STATUS must say DURDURULDU");
  process.exit(1);
}

console.log("verify-code-gaps-faz-plan: ok (Kod Faz 0–13 + stretch paused)");
