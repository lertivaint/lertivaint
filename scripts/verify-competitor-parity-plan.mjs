#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const plan = "docs/COMPETITOR_PARITY_100.md";
const status = "docs/COMPETITOR_PARITY_STATUS.md";

for (const p of [plan, status]) {
  if (!existsSync(p)) {
    console.error(`verify-competitor-parity-plan: missing ${p}`);
    process.exit(1);
  }
}

const body = readFileSync(plan, "utf8");
for (let i = 1; i <= 13; i += 1) {
  if (!body.includes(`## Kod Faz C${i} `)) {
    console.error(`verify-competitor-parity-plan: missing C${i} section`);
    process.exit(1);
  }
  const script = `verify-c${i}-`;
  if (!body.includes(script)) {
    console.error(`verify-competitor-parity-plan: missing ${script} in plan`);
    process.exit(1);
  }
}

console.log("verify-competitor-parity-plan: ok (C1–C13 documented)");
