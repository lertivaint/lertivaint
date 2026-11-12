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

if (!plan.includes("stretch Faz 414+") || !plan.includes("donduruldu")) {
  console.error("verify-code-gaps-faz-plan: plan must document stretch pause");
  process.exit(1);
}

for (let i = 0; i <= 13; i += 1) {
  const heading = `## Kod Faz ${i} `;
  if (!plan.includes(heading)) {
    console.error(`verify-code-gaps-faz-plan: missing section "${heading.trim()}"`);
    process.exit(1);
  }
}

if (!stretch.includes("DURDURULDU")) {
  console.error("verify-code-gaps-faz-plan: STRETCH_STATUS must say DURDURULDU");
  process.exit(1);
}

console.log("verify-code-gaps-faz-plan: ok (Kod Faz 0–13 + stretch paused)");
